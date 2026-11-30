//! `story:topology-runtime-edges`: `topology/` declares cortex's runtime coupling to EKR, Connectors
//! and ESS as a TopoSpec `topospec/0.1` ecosystem, and this module holds it to the tree.
//!
//! - Every contract and edge the story names is declared, and every edge resolves to a declared
//!   system, contract or capability (TopoSpec's TS002, checked here because the gate has no
//!   `topospec`).
//! - The EKR version of `b10x:ekr/cli` equals the version at each of the 7 EKR pin sites.
//! - The ESS version of `b10x:ess/generate` equals `requires:` in `spec/ess-inputs.yaml`.
//!
//! The checks run over a reader of repository files, so each case below changes one file in
//! memory and reads the rest from the tree.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use regex::Regex;
use serde_yaml_ng::Value;

const ECOSYSTEM: &str = "topology/ecosystem.yaml";

const CONTRACTS: [&str; 8] = [
    "b10x:ekr/cli",
    "b10x:ekr/extraction-document",
    "b10x:ekr/session",
    "b10x:connectors/cli",
    "b10x:ess/generate",
    "b10x:cortex/cli",
    "b10x:cortex/instance-spec",
    "b10x:cortex/ask",
];

const EDGES: [&str; 8] = [
    "b10x:cortex-calls-ekr",
    "b10x:cortex-calls-connectors",
    "b10x:cortex-uses-ekr-cli",
    "b10x:cortex-uses-ekr-extraction-document",
    "b10x:cortex-uses-ekr-session",
    "b10x:cortex-uses-connectors-cli",
    "b10x:cortex-uses-ess-generate",
    "b10x:cortex-generated-from-ess",
];

/// The contract whose reference carries the EKR pin, and the one that carries the ESS pin.
const EKR_CLI: &str = "b10x:ekr/cli";
const ESS_GENERATE: &str = "b10x:ess/generate";

/// The 7 EKR pin sites: a file and the patterns that find the version in it, each with one
/// capture group. Every pattern must match at least once; every match must equal the pin.
const EKR_SITES: [(&str, &[&str]); 7] = [
    (
        "src/main.rs",
        &[r#"default_value = "([^"]+)"\)\]\s*ekr_version: String"#],
    ),
    (
        ".github/workflows/check.yml",
        &[r#"EKR_VERSION: "([^"]+)""#],
    ),
    (
        "tests/common/mod.rs",
        &[r"\.cache/cortex/bin/([^/]+)/bin/ekr", r"needs ekr (\S+) at"],
    ),
    ("tests/common/mod.rs", &[r#"ekr: \{\{version: "([^"]+)""#]),
    (
        "AGENTS.md",
        &[
            r"default the (\S+) binary",
            r"\.cache/cortex/bin/([^/]+)/bin/ekr",
            r"--tag (\S+) --bin ekr",
            r"target/ekr-([^/]+)/bin/ekr",
        ],
    ),
    (
        "website/docs/commands.md",
        &[r"install `ekr` at the version \(default ([^)]+)\)"],
    ),
    (
        "website/docs/quickstart.md",
        &[r"installs the pinned `ekr` \((\S+) unless"],
    ),
];

const ESS_SITE: (&str, &str) = ("spec/ess-inputs.yaml", r"(?m)^requires: ess (\S+)$");

fn read_tree(path: &str) -> String {
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// The tree with `path` replaced by `text`.
fn with(path: &str, text: String) -> impl Fn(&str) -> String {
    let path = path.to_string();
    move |p: &str| {
        if p == path {
            text.clone()
        } else {
            read_tree(p)
        }
    }
}

struct Declaration {
    systems: BTreeSet<String>,
    capabilities: BTreeSet<String>,
    /// Contract id → its `reference`.
    contracts: BTreeMap<String, String>,
    /// Edge id → (target kind, target id).
    edges: BTreeMap<String, (String, String)>,
}

fn yaml(read: &dyn Fn(&str) -> String, path: &str) -> Result<Value, String> {
    serde_yaml_ng::from_str(&read(path)).map_err(|e| format!("{path}: {e}"))
}

fn text(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn declaration(read: &dyn Fn(&str) -> String) -> Result<Declaration, String> {
    let eco = yaml(read, ECOSYSTEM)?;
    let mut d = Declaration {
        systems: BTreeSet::new(),
        capabilities: BTreeSet::new(),
        contracts: BTreeMap::new(),
        edges: BTreeMap::new(),
    };
    let files = eco
        .get("system_files")
        .and_then(Value::as_sequence)
        .ok_or(format!("{ECOSYSTEM}: no system_files"))?;
    for file in files {
        let path = format!("topology/{}", file.as_str().unwrap_or_default());
        let doc = yaml(read, &path)?;
        for system in doc
            .get("systems")
            .and_then(Value::as_sequence)
            .into_iter()
            .flatten()
        {
            d.systems.insert(text(system, "id"));
            for capability in system
                .get("capabilities")
                .and_then(Value::as_sequence)
                .into_iter()
                .flatten()
            {
                d.capabilities.insert(text(capability, "id"));
            }
            for contract in system
                .get("contracts")
                .and_then(Value::as_sequence)
                .into_iter()
                .flatten()
            {
                d.contracts
                    .insert(text(contract, "id"), text(contract, "reference"));
            }
        }
    }
    for edge in eco
        .get("relationships")
        .and_then(Value::as_sequence)
        .into_iter()
        .flatten()
    {
        let target = edge.get("target").cloned().unwrap_or(Value::Null);
        d.edges.insert(
            text(edge, "id"),
            (text(&target, "kind"), text(&target, "id")),
        );
    }
    Ok(d)
}

/// The version after `@` in a contract's reference.
fn pinned(d: &Declaration, contract: &str) -> Option<String> {
    d.contracts
        .get(contract)
        .and_then(|r| r.split_once('@'))
        .map(|(_, v)| v.to_string())
}

fn line_of(text: &str, offset: usize) -> usize {
    text[..offset].matches('\n').count() + 1
}

/// Each place in `path` where a pattern finds a version other than `want`, and each pattern that
/// finds nothing.
fn site_problems(
    read: &dyn Fn(&str) -> String,
    path: &str,
    patterns: &[&str],
    want: &str,
    pin: &str,
) -> Vec<String> {
    let body = read(path);
    let mut problems = Vec::new();
    for pattern in patterns {
        let re = Regex::new(pattern).expect("pattern");
        let mut found = false;
        for c in re.captures_iter(&body) {
            found = true;
            let got = c.get(1).expect("one capture group");
            if got.as_str() != want {
                problems.push(format!(
                    "{path}:{}: the {pin} is {} here, {want} in topology/",
                    line_of(&body, got.start()),
                    got.as_str()
                ));
            }
        }
        if !found {
            problems.push(format!(
                "{path}: no {pin} found by `{pattern}`; the site moved or changed its wording"
            ));
        }
    }
    problems
}

/// Every way the declaration and the tree disagree; empty when they agree.
fn check(read: &dyn Fn(&str) -> String) -> Vec<String> {
    let d = match declaration(read) {
        Ok(d) => d,
        Err(e) => return vec![e],
    };
    let mut problems = Vec::new();
    for id in CONTRACTS {
        if !d.contracts.contains_key(id) {
            problems.push(format!("topology/: contract {id} is not declared"));
        }
    }
    for id in EDGES {
        if !d.edges.contains_key(id) {
            problems.push(format!("{ECOSYSTEM}: edge {id} is not declared"));
        }
    }
    for (id, (kind, target)) in &d.edges {
        let resolves = match kind.as_str() {
            "system" => d.systems.contains(target),
            "contract" => d.contracts.contains_key(target),
            "capability" => d.capabilities.contains(target),
            _ => false,
        };
        if !resolves {
            problems.push(format!(
                "{ECOSYSTEM}: edge {id} targets {kind} {target}, which is not declared"
            ));
        }
    }
    match pinned(&d, EKR_CLI) {
        Some(want) => {
            for (path, patterns) in EKR_SITES {
                problems.extend(site_problems(read, path, patterns, &want, "EKR pin"));
            }
        }
        None => problems.push(format!("topology/: {EKR_CLI} names no version after `@`")),
    }
    match pinned(&d, ESS_GENERATE) {
        Some(want) => problems.extend(site_problems(
            read,
            ESS_SITE.0,
            &[ESS_SITE.1],
            &want,
            "ESS pin",
        )),
        None => problems.push(format!(
            "topology/: {ESS_GENERATE} names no version after `@`"
        )),
    }
    problems
}

fn tree_version(contract: &str) -> String {
    pinned(
        &declaration(&read_tree).expect("the tree's declaration"),
        contract,
    )
    .expect("a version in the tree's declaration")
}

#[test]
fn the_declaration_holds_its_contracts_edges_and_pins() {
    let problems = check(&read_tree);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn a_missing_contract_is_named() {
    for id in CONTRACTS {
        let file = match id.split(['/', ':']).nth(1) {
            Some(system) => format!("topology/systems/{system}.yaml"),
            None => unreachable!(),
        };
        let path = file.as_str();
        let declared = format!("{{id: {id},");
        let body = read_tree(path);
        assert!(body.contains(&declared), "{path} declares {id}");
        let problems = check(&with(path, body.replace(&declared, "{id: b10x:gone,")));
        assert!(
            problems
                .iter()
                .any(|p| p.contains(&format!("contract {id} is not declared"))),
            "{id}: {problems:?}"
        );
    }
}

#[test]
fn a_missing_edge_is_named() {
    let body = read_tree(ECOSYSTEM);
    for id in EDGES {
        let declared = format!("- id: {id}\n");
        assert!(body.contains(&declared), "{ECOSYSTEM} declares {id}");
        let renamed = body.replace(&declared, &format!("- id: {id}-gone\n"));
        let problems = check(&with(ECOSYSTEM, renamed));
        assert!(
            problems
                .iter()
                .any(|p| p.contains(&format!("edge {id} is not declared"))),
            "{id}: {problems:?}"
        );
    }
}

#[test]
fn an_edge_to_an_undeclared_contract_is_named() {
    let body = read_tree(ECOSYSTEM).replace("id: b10x:ekr/session}", "id: b10x:ekr/stage}");
    let problems = check(&with(ECOSYSTEM, body));
    assert!(
        problems
            .iter()
            .any(|p| p.contains("b10x:cortex-uses-ekr-session targets contract b10x:ekr/stage")),
        "{problems:?}"
    );
}

#[test]
fn a_changed_ekr_version_in_the_declaration_names_every_site() {
    let pin = tree_version(EKR_CLI);
    let path = "topology/systems/ekr.yaml";
    let body = read_tree(path).replace(&format!("ekr@{pin}"), "ekr@9.9.9");
    let problems = check(&with(path, body));
    for (site, _) in EKR_SITES {
        assert!(
            problems
                .iter()
                .any(|p| p.starts_with(&format!("{site}:")) && p.contains(&pin)),
            "{site}: {problems:?}"
        );
    }
}

#[test]
fn a_changed_ekr_pin_site_is_named() {
    let pin = tree_version(EKR_CLI);
    let paths: BTreeSet<&str> = EKR_SITES.iter().map(|(p, _)| *p).collect();
    for path in paths {
        let body = read_tree(path).replace(&pin, "9.9.9");
        let problems = check(&with(path, body));
        assert!(!problems.is_empty(), "{path}: a changed pin passed");
        assert!(
            problems.iter().all(|p| p.starts_with(&format!("{path}:"))),
            "{path}: {problems:?}"
        );
        assert!(
            problems.iter().any(|p| p.contains("9.9.9")),
            "{path}: {problems:?}"
        );
    }
}

#[test]
fn a_changed_ess_version_is_named() {
    let pin = tree_version(ESS_GENERATE);
    let path = "topology/systems/ess.yaml";
    let body = read_tree(path).replace(&format!("ess@{pin}"), "ess@9.9.9");
    let problems = check(&with(path, body));
    assert!(
        problems
            .iter()
            .any(|p| p.starts_with("spec/ess-inputs.yaml:") && p.contains(&pin)),
        "{problems:?}"
    );

    let site = ESS_SITE.0;
    let body = read_tree(site).replace(&format!("requires: ess {pin}"), "requires: ess 9.9.9");
    let problems = check(&with(site, body));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].starts_with(&format!("{site}:")), "{problems:?}");
}

#[test]
fn a_site_that_no_longer_matches_is_named() {
    let path = ".github/workflows/check.yml";
    let body = read_tree(path).replace("EKR_VERSION:", "EKR_RELEASE:");
    let problems = check(&with(path, body));
    assert!(
        problems
            .iter()
            .any(|p| p.starts_with(path) && p.contains("no EKR pin found")),
        "{problems:?}"
    );
}
