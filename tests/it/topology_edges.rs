//! `story:topology-runtime-edges`: `topology/` declares cortex's runtime coupling to EKR, Connectors
//! and ESS as a TopoSpec `topospec/0.1` ecosystem, and this module holds it to the tree.
//!
//! - Every contract and edge the story names is declared, and every edge resolves to a declared
//!   system, contract or capability (TopoSpec's TS002, checked here because the gate has no
//!   `topospec`).
//! - Each edge targets what the story names; no id is declared twice (TopoSpec's TS001).
//! - The EKR version of `b10x:ekr/cli` equals the version at each of the 7 EKR pin sites, and
//!   every other versioned `b10x:ekr/*` contract names the same version.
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

/// Each edge the story names: (id, target kind, target id).
const EDGES: [(&str, &str, &str); 8] = [
    ("b10x:cortex-calls-ekr", "system", "b10x:ekr"),
    ("b10x:cortex-calls-connectors", "system", "b10x:connectors"),
    ("b10x:cortex-uses-ekr-cli", "contract", "b10x:ekr/cli"),
    (
        "b10x:cortex-uses-ekr-extraction-document",
        "contract",
        "b10x:ekr/extraction-document",
    ),
    (
        "b10x:cortex-uses-ekr-session",
        "contract",
        "b10x:ekr/session",
    ),
    (
        "b10x:cortex-uses-connectors-cli",
        "contract",
        "b10x:connectors/cli",
    ),
    (
        "b10x:cortex-uses-ess-generate",
        "contract",
        "b10x:ess/generate",
    ),
    ("b10x:cortex-generated-from-ess", "system", "b10x:ess"),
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
        "website/docs/spec-file.md",
        &[r#"ekr: \{version: "([^"]+)"\}"#],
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
    /// Each system, capability, contract or edge id declared more than once.
    duplicates: Vec<String>,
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
        duplicates: Vec::new(),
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
            if !d.systems.insert(text(system, "id")) {
                d.duplicates.push(format!("system {}", text(system, "id")));
            }
            for capability in system
                .get("capabilities")
                .and_then(Value::as_sequence)
                .into_iter()
                .flatten()
            {
                if !d.capabilities.insert(text(capability, "id")) {
                    d.duplicates
                        .push(format!("capability {}", text(capability, "id")));
                }
            }
            for contract in system
                .get("contracts")
                .and_then(Value::as_sequence)
                .into_iter()
                .flatten()
            {
                if d.contracts
                    .insert(text(contract, "id"), text(contract, "reference"))
                    .is_some()
                {
                    d.duplicates
                        .push(format!("contract {}", text(contract, "id")));
                }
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
        if d.edges
            .insert(
                text(edge, "id"),
                (text(&target, "kind"), text(&target, "id")),
            )
            .is_some()
        {
            d.duplicates.push(format!("edge {}", text(edge, "id")));
        }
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
    for dup in &d.duplicates {
        problems.push(format!("topology/: {dup} is declared more than once"));
    }
    for (id, kind, target) in EDGES {
        match d.edges.get(id) {
            None => problems.push(format!("{ECOSYSTEM}: edge {id} is not declared")),
            Some((k, t)) if (k.as_str(), t.as_str()) != (kind, target) => problems.push(format!(
                "{ECOSYSTEM}: edge {id} targets {k} {t}, not {kind} {target}"
            )),
            Some(_) => {}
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
            for (id, reference) in &d.contracts {
                let versioned = reference.split_once('@').map(|(_, v)| v);
                if id.starts_with("b10x:ekr/") && versioned.is_some_and(|v| v != want) {
                    problems.push(format!(
                        "topology/: {id} names {reference}, the EKR pin is {want}"
                    ));
                }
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
    for (id, _, _) in EDGES {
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

/// Adversary: the story's Work gives `b10x:ekr/session` the reference `ekr-session@<EKR pin>`;
/// a session version that drifts from the pin must be named like the `b10x:ekr/cli` one.
#[test]
fn adv_a_changed_ekr_session_version_is_named() {
    let pin = tree_version(EKR_CLI);
    let path = "topology/systems/ekr.yaml";
    let body = read_tree(path);
    let declared = format!("reference: ekr-session@{pin}}}");
    assert!(body.contains(&declared), "{path} declares {declared}");
    let problems = check(&with(
        path,
        body.replace(&declared, "reference: ekr-session@0.0.1}"),
    ));
    assert!(
        problems.iter().any(|p| p.contains("b10x:ekr/session")),
        "ekr-session@0.0.1 against the pin {pin} passed: {problems:?}"
    );
}

/// Adversary: a contract id declared twice is refused by `topospec validate --strict` (TS001,
/// exit 2); the check keeps the last of the two in a map and reads only its version.
#[test]
fn adv_a_contract_declared_twice_is_named() {
    let pin = tree_version(EKR_CLI);
    let path = "topology/systems/ekr.yaml";
    let body = read_tree(path);
    let declared = format!(
        "      - {{id: b10x:ekr/cli, kind: cli, stability: unstable, reference: ekr@{pin}}}\n"
    );
    assert!(body.contains(&declared), "{path} declares b10x:ekr/cli");
    let stale =
        "      - {id: b10x:ekr/cli, kind: cli, stability: unstable, reference: ekr@0.0.1}\n";
    let problems = check(&with(
        path,
        body.replace(&declared, &format!("{stale}{declared}")),
    ));
    assert!(
        problems.iter().any(|p| p.contains("b10x:ekr/cli")),
        "b10x:ekr/cli declared twice (ekr@0.0.1 and ekr@{pin}) passed: {problems:?}"
    );
}

/// Adversary: an edge id declared twice is refused by `topospec validate --strict` (TS001,
/// exit 2); the check keeps the last of the two in a map.
#[test]
fn adv_an_edge_declared_twice_is_named() {
    let body = read_tree(ECOSYSTEM)
        + "  - id: b10x:cortex-uses-ekr-cli\n    type: uses_contract\n    \
           source: {kind: system, id: b10x:cortex}\n    \
           target: {kind: contract, id: b10x:ekr/session}\n";
    let problems = check(&with(ECOSYSTEM, body));
    assert!(
        problems
            .iter()
            .any(|p| p.contains("b10x:cortex-uses-ekr-cli")),
        "b10x:cortex-uses-ekr-cli declared twice passed: {problems:?}"
    );
}

/// Adversary: the story names one `uses_contract` edge per upstream contract. With
/// `b10x:cortex-uses-ekr-cli` pointed at `b10x:ekr/session`, no edge uses `b10x:ekr/cli`, and
/// every id still resolves.
#[test]
fn adv_an_edge_pointed_at_another_contract_is_named() {
    let from = "target: {kind: contract, id: b10x:ekr/cli}";
    let body = read_tree(ECOSYSTEM);
    assert_eq!(body.matches(from).count(), 1, "{ECOSYSTEM}: {from}");
    let problems = check(&with(
        ECOSYSTEM,
        body.replace(from, "target: {kind: contract, id: b10x:ekr/session}"),
    ));
    assert!(
        problems
            .iter()
            .any(|p| p.contains("b10x:cortex-uses-ekr-cli")),
        "b10x:cortex-uses-ekr-cli targeting b10x:ekr/session passed: {problems:?}"
    );
}

/// Adversary: `website/docs/spec-file.md` gives users the spec's `ekr:` line to copy; the version
/// in it is the binary `cortex create` resolves and checks (`src/main.rs` `resolve_bin`,
/// `check_version`), so it decides what a user's instance runs, and it is held by nothing.
#[test]
fn adv_the_spec_file_page_names_the_pin() {
    let pin = tree_version(EKR_CLI);
    let path = "website/docs/spec-file.md";
    let body = read_tree(path);
    let line = format!("ekr: {{version: \"{pin}\"}}");
    assert_eq!(body.matches(&line).count(), 1, "{path}: {line}");
    let problems = check(&with(
        path,
        body.replace(&line, "ekr: {version: \"0.0.1\"}"),
    ));
    assert!(
        problems.iter().any(|p| p.starts_with(path)),
        "{path} naming ekr 0.0.1 against the pin {pin} passed: {problems:?}"
    );
}

/// Adversary: `.github/scripts/scope.sh` lets a pull request that changes only planning and
/// prose skip `task check`. No EKR pin site may be such a file, or a pull request that changes
/// only its version merges without this check having run.
#[test]
fn adv_a_pull_request_changing_only_an_ekr_pin_site_runs_the_gate() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/scripts/scope.sh");
    for (path, _) in EKR_SITES {
        let mut child = Command::new("/bin/sh")
            .arg(&script)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(format!("{path}\n").as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success());
        assert_eq!(
            String::from_utf8(out.stdout).unwrap().trim(),
            "run",
            "a pull request changing only {path} skips task check"
        );
    }
}
