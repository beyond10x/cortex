---
format: aep.planning-md/3
id: review-result:adversary-topology-stories-pass-1
kind: review-result
status: active
title: 'Adversary, pass 1: topology-runtime-edges and topology-hosting-needs'
relations:
- reviews: story:topology-runtime-edges
- reviews: story:topology-hosting-needs
revision: 1
---
NEEDS-CHANGE

Adversary pass 1 over story:topology-runtime-edges and story:topology-hosting-needs, tree at
5358ef905. Cases 13 → 21, 8 red, all introduced by the unit; no implementation file touched.

1. tests/it/topology_edges.rs:253 — only `b10x:ekr/cli` is held to the EKR pin; the reference
   `ekr-session@<pin>` of `b10x:ekr/session` is held by nothing
   (`adv_a_changed_ekr_session_version_is_named`).
2. tests/it/topology_edges.rs:157, :169 — duplicate contract and edge ids collapse in map inserts
   and pass, while `topospec validate --strict` refuses them with TS001
   (`adv_a_contract_declared_twice_is_named`, `adv_an_edge_declared_twice_is_named`).
3. tests/it/topology_edges.rs:240 — an edge is checked only for resolving, not for targeting the
   contract its id names (`adv_an_edge_pointed_at_another_contract_is_named`).
4. .github/scripts/scope.sh:18 — `AGENTS.md` (a pin site) and the epic (read by the needs test)
   are planning or prose paths, so a pull request changing only either skips `task check` and can
   leave `main` red (`adv_a_pull_request_changing_only_an_ekr_pin_site_runs_the_gate`,
   `adv_a_pull_request_changing_only_the_epic_list_runs_the_gate`).
5. tests/it/topology_edges.rs:49 — `website/docs/spec-file.md:31` names the `ekr` version a copied
   spec makes `cortex create` resolve and check, and is not a pin site
   (`adv_the_spec_file_page_names_the_pin`).
6. tests/it/topology_needs.rs:94 — the needs check reads no system file, so an unprovided edge
   whose capability a system declares passes although topospec then reports fewer TS002 lines
   than edges (`adv_an_unprovided_need_whose_capability_a_system_declares_is_named`).
7. .engineering/planning/epic/weft-hosted-cortex.md:119 — the new section counts five needs in
   "What it needs from its host", which lists four and omits the PostgreSQL need.

Held: one changed occurrence of a multi-occurrence site is caught; a reworded site fails as moved;
`examples/*.yaml` versions are held indirectly by tests that create instances from them; both
`topospec validate --strict` acceptance commands hold; the Connectors citation commit is on
`origin/main` and the lines state credential custody; every file the tests read is tracked, with
no network, git or environment variables; the epic parser failed safe on CRLF, `###` and trailing
text.

```findings
- file: tests/it/topology_edges.rs
  line: 253
  category: mutant
  severity: warning
  verdict: NEEDS-CHANGE
  origin: introduced
  message: the ekr-session@ version of b10x:ekr/session is never compared with the EKR pin, so a bump that edits only ekr@ passes
- file: tests/it/topology_edges.rs
  line: 157
  category: mutant
  severity: warning
  verdict: NEEDS-CHANGE
  origin: introduced
  message: duplicate contract and edge ids collapse in BTreeMap inserts (also :169) and pass, while topospec validate --strict refuses them with TS001
- file: tests/it/topology_edges.rs
  line: 240
  category: mutant
  severity: note
  verdict: CONFIRMED
  origin: introduced
  message: an edge is checked only for resolving, not for targeting the contract its id names, so b10x:cortex-uses-ekr-cli pointed at b10x:ekr/session passes
- file: .github/scripts/scope.sh
  line: 18
  category: contract-drift
  severity: warning
  verdict: NEEDS-CHANGE
  origin: introduced
  message: AGENTS.md and the weft-hosted-cortex epic are now inputs of the topology tests, but a pull request changing only either one is scoped skip and merges without them
- file: tests/it/topology_edges.rs
  line: 49
  category: acceptance
  severity: note
  verdict: CONFIRMED
  origin: introduced
  message: website/docs/spec-file.md:31 names the ekr version a copied spec makes cortex create resolve and check, and is not among the pin sites
- file: tests/it/topology_needs.rs
  line: 94
  category: acceptance
  severity: note
  verdict: INFEASIBLE
  origin: introduced
  message: the needs check reads no system file, so an unprovided edge whose capability a system declares passes although topospec then reports fewer TS002 lines than edges
- file: .engineering/planning/epic/weft-hosted-cortex.md
  line: 119
  category: contract-drift
  severity: note
  verdict: CONFIRMED
  origin: introduced
  message: the new section counts five needs in "What it needs from its host", which lists four and omits the PostgreSQL need
```
