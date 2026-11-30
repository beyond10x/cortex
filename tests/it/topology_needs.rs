//! `story:topology-hosting-needs`: each of the five needs a placed cortex has of its host is a
//! `requires_capability` edge in exactly one of two TopoSpec files: `topology/ecosystem.yaml` when a
//! declared system provides it, `topology/unprovided.yaml` when none does.
//!
//! - A provided need's edge cites its provider by path, line and a 40-hex commit.
//! - No system file declares the capability of an unprovided need; otherwise `topospec validate`
//!   reports fewer TS002 lines than `topology/unprovided.yaml` has edges.
//!
//! The list in `epic:weft-hosted-cortex` ("Needs no declared system provides") is a copy for
//! readers and is not read here: a pull request that changes only a planning file skips the
//! tests (`.github/scripts/scope.sh`), so a test that read one could go red on `main`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use regex::Regex;
use serde_yaml_ng::Value;

const PROVIDED: &str = "topology/ecosystem.yaml";
const UNPROVIDED: &str = "topology/unprovided.yaml";

const NEEDS: [&str; 5] = [
    "credential-custody",
    "model-route",
    "postgres-store",
    "home-volume",
    "egress",
];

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

/// The `requires_capability` edges of one file: capability id → justification.
fn needs_in(read: &dyn Fn(&str) -> String, path: &str) -> Result<BTreeMap<String, String>, String> {
    let doc: Value = serde_yaml_ng::from_str(&read(path)).map_err(|e| format!("{path}: {e}"))?;
    let mut out = BTreeMap::new();
    for edge in doc
        .get("relationships")
        .and_then(Value::as_sequence)
        .into_iter()
        .flatten()
    {
        if edge.get("type").and_then(Value::as_str) != Some("requires_capability") {
            continue;
        }
        let target = edge
            .get("target")
            .and_then(|t| t.get("id"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let why = edge
            .get("justification")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        out.insert(target, why);
    }
    Ok(out)
}

/// The need a capability id names: its last `/` segment.
fn need_of(capability: &str) -> &str {
    capability.rsplit('/').next().unwrap_or(capability)
}

/// Every way the two files and the epic disagree with the story; empty when they agree.
fn check(read: &dyn Fn(&str) -> String) -> Vec<String> {
    let (provided, unprovided) = match (needs_in(read, PROVIDED), needs_in(read, UNPROVIDED)) {
        (Ok(p), Ok(u)) => (p, u),
        (p, u) => return [p.err(), u.err()].into_iter().flatten().collect(),
    };
    let mut problems = Vec::new();
    for need in NEEDS {
        let here: Vec<&str> = [(PROVIDED, &provided), (UNPROVIDED, &unprovided)]
            .into_iter()
            .filter(|(_, edges)| edges.keys().any(|c| need_of(c) == need))
            .map(|(path, _)| path)
            .collect();
        match here.len() {
            1 => {}
            0 => problems.push(format!(
                "need {need} is in neither {PROVIDED} nor {UNPROVIDED}"
            )),
            _ => problems.push(format!(
                "need {need} is in both {PROVIDED} and {UNPROVIDED}"
            )),
        }
    }
    for (path, edges) in [(PROVIDED, &provided), (UNPROVIDED, &unprovided)] {
        for capability in edges.keys() {
            if !NEEDS.contains(&need_of(capability)) {
                problems.push(format!(
                    "{path}: {capability} is not one of the five needs {NEEDS:?}"
                ));
            }
        }
    }
    let citation = Regex::new(r"\b[0-9a-f]{40}\b").expect("pattern");
    let place = Regex::new(r"\S+\.\w+:\d+").expect("pattern");
    for (capability, why) in &provided {
        if !citation.is_match(why) || !place.is_match(why) {
            problems.push(format!(
                "{PROVIDED}: the edge to {capability} cites no provider path:line at a 40-hex commit"
            ));
        }
    }
    match declared_capabilities(read) {
        Err(e) => problems.push(e),
        Ok(declared) => {
            for capability in unprovided.keys().filter(|c| declared.contains(*c)) {
                problems.push(format!(
                    "{UNPROVIDED}: {capability} is declared by a system under topology/, so the need is provided"
                ));
            }
        }
    }
    problems
}

/// The capability ids the system files of `topology/unprovided.yaml` declare.
fn declared_capabilities(read: &dyn Fn(&str) -> String) -> Result<BTreeSet<String>, String> {
    let parse = |path: &str| -> Result<Value, String> {
        serde_yaml_ng::from_str(&read(path)).map_err(|e| format!("{path}: {e}"))
    };
    let mut out = BTreeSet::new();
    for file in parse(UNPROVIDED)?
        .get("system_files")
        .and_then(Value::as_sequence)
        .into_iter()
        .flatten()
    {
        let path = format!("topology/{}", file.as_str().unwrap_or_default());
        for system in parse(&path)?
            .get("systems")
            .and_then(Value::as_sequence)
            .into_iter()
            .flatten()
        {
            for capability in system
                .get("capabilities")
                .and_then(Value::as_sequence)
                .into_iter()
                .flatten()
            {
                if let Some(id) = capability.get("id").and_then(Value::as_str) {
                    out.insert(id.to_string());
                }
            }
        }
    }
    Ok(out)
}

/// `text` without the `requires_capability` edge whose target is `capability`: the edge's
/// `- id:` line through the line before the next `- id:` or the end.
fn without_edge(text: &str, capability: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let target = format!("id: {capability}}}");
    let at = lines
        .iter()
        .position(|l| l.contains(&target))
        .unwrap_or_else(|| panic!("no edge to {capability}"));
    let start = (0..=at)
        .rev()
        .find(|&i| lines[i].trim_start().starts_with("- id:"))
        .expect("edge start");
    let end = (at + 1..lines.len())
        .find(|&i| lines[i].trim_start().starts_with("- id:") || !lines[i].starts_with("  "))
        .unwrap_or(lines.len());
    let mut out: Vec<&str> = lines[..start].to_vec();
    out.extend_from_slice(&lines[end..]);
    out.join("\n") + "\n"
}

/// The edge's lines, as `without_edge` cuts them.
fn edge_lines(text: &str, capability: &str) -> String {
    let kept = without_edge(text, capability);
    let lines: Vec<&str> = text.lines().collect();
    let kept_lines: Vec<&str> = kept.lines().collect();
    let first = lines
        .iter()
        .zip(kept_lines.iter())
        .position(|(a, b)| a != b)
        .unwrap_or(kept_lines.len());
    let n = lines.len() - kept_lines.len();
    lines[first..first + n].join("\n") + "\n"
}

fn file_of(capability: &str) -> &'static str {
    let provided = needs_in(&read_tree, PROVIDED).expect("provided");
    if provided.contains_key(capability) {
        PROVIDED
    } else {
        UNPROVIDED
    }
}

fn capability_of(need: &str) -> String {
    let mut all = needs_in(&read_tree, PROVIDED).expect("provided");
    all.extend(needs_in(&read_tree, UNPROVIDED).expect("unprovided"));
    all.into_keys()
        .find(|c| need_of(c) == need)
        .unwrap_or_else(|| panic!("no edge for {need}"))
}

#[test]
fn each_need_is_in_exactly_one_file() {
    let problems = check(&read_tree);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn a_need_in_neither_file_is_named() {
    for need in NEEDS {
        let capability = capability_of(need);
        let path = file_of(&capability);
        let body = without_edge(&read_tree(path), &capability);
        let problems = check(&with(path, body));
        assert!(
            problems
                .iter()
                .any(|p| p == &format!("need {need} is in neither {PROVIDED} nor {UNPROVIDED}")),
            "{need}: {problems:?}"
        );
    }
}

#[test]
fn a_need_in_both_files_is_named() {
    for need in NEEDS {
        let capability = capability_of(need);
        let from = file_of(&capability);
        let to = if from == PROVIDED {
            UNPROVIDED
        } else {
            PROVIDED
        };
        let edge = edge_lines(&read_tree(from), &capability).replace(
            "- id: b10x:cortex-requires-",
            "- id: b10x:cortex-also-requires-",
        );
        let body = read_tree(to) + &edge;
        let problems = check(&with(to, body));
        assert!(
            problems
                .iter()
                .any(|p| p == &format!("need {need} is in both {PROVIDED} and {UNPROVIDED}")),
            "{need}: {problems:?}"
        );
    }
}

#[test]
fn a_provided_need_without_a_citation_is_named() {
    let body = Regex::new(r"\b[0-9a-f]{40}\b")
        .unwrap()
        .replace_all(&read_tree(PROVIDED), "main")
        .into_owned();
    let problems = check(&with(PROVIDED, body));
    assert!(
        problems
            .iter()
            .any(|p| p.contains("cites no provider path:line at a 40-hex commit")),
        "{problems:?}"
    );
}

/// Adversary: the story's Acceptance has `topospec validate --strict --spec
/// topology/unprovided.yaml` exit 2 with one TS002 line per edge in that file. With
/// `b10x:host/egress` declared on a system (Connectors here), topospec prints 3 TS002 lines for
/// the 4 edges, and the check, which reads no system file, still passes.
#[test]
fn adv_an_unprovided_need_whose_capability_a_system_declares_is_named() {
    let path = "topology/systems/connectors.yaml";
    let body = read_tree(path);
    assert_eq!(body.matches("    capabilities:\n").count(), 1, "{path}");
    let body = body.replace(
        "    capabilities:\n",
        "    capabilities:\n      - {id: b10x:host/egress, context: network}\n",
    );
    let problems = check(&with(path, body));
    assert!(
        problems.iter().any(|p| p.contains("egress")),
        "b10x:host/egress declared on b10x:connectors and still in {UNPROVIDED}: {problems:?}"
    );
}
