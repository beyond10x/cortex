---
format: aep.planning-md/3
id: story:topology-runtime-edges
kind: story
status: implemented
title: cortex's runtime contracts with EKR, Connectors and ESS are a TopoSpec declaration held to the pins
relations:
- decomposes: epic:weft-hosted-cortex
- serves: vision:self-updating-instances
scope:
- confidence: inferred
  path: tests/it/topology_edges.rs
- confidence: cited
  path: tests/main.rs
- confidence: cited
  path: topology
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:44:46Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"review_outcome":6}}}
- {from: "proposed", to: "active", at: "2026-11-30T09:06:44Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"review_outcome":6}}}
- {from: "active", to: "implemented", at: "2026-11-30T09:25:18Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":3,"review_outcome":8}}}
---
## Outcome

cortex's runtime coupling to EKR, Connectors and ESS is written as a `topospec/0.1` declaration
under `topology/`, which `topospec validate --strict` accepts, and a cortex test fails when a
contract or edge the declaration must hold is missing or when a version it names differs from a
pin site in the tree.

## Why

`docs/design/topospec-for-cortex.md`, idea 1. cortex couples to its upstreams by spawning
processes, so TopoSpec's Cargo evidence sees none of it (`observations: 0`, `unexamined: 28` for
cortex in topospec's `fixtures/b10x/observations/cargo.json`). The EKR version cortex runs is
decided by the default of `cortex setup --ekr-version` (`src/main.rs:203`,
`default_value = "0.0.43"`) and repeated at 6 other sites that decide what runs or what a user
installs (listed under Work); no test holds them to one another. No upstream repository can see
which of its contracts cortex calls.

The probe in the design document showed `topospec validate --strict` accepting such edges (exit 0)
and refusing a renamed contract (TS002, exit 2). It also showed TopoSpec 0.1 refusing a system
outside the ecosystem's qualifier (`TS-QUALIFIER`, exit 2, for `ext:claude-code`), so the Claude CLI
is not declared here; `story:upstream-workarounds-versioned` handles its row as external.

Of `epic:weft-hosted-cortex` this story claims one sentence of "What weft places": "holding the
`cortex` binary of one release and the `ekr` binary that release pins". The EKR and Connectors
edges are the binaries a placement must provide. The ESS contract, the `generated_from` edge and
the `b10x:cortex/*` contracts serve idea 1 of the design document alone, not the epic.

Limit: until topospec composes a declaration held by a consumer repository (not built; a
candidate for topospec's `m1-inventory` epic), TS002 checks cortex's own copy of the upstream
contracts. An upstream rename is caught only after topospec composes this file.

## Work

- `topology/ecosystem.yaml` (ecosystem `b10x`, the layout of topospec's `fixtures/b10x/`) naming
  `systems/cortex.yaml`, `systems/ekr.yaml`, `systems/connectors.yaml` and `systems/ess.yaml`.
  System IDs, kinds and layers match the b10x fixture where it declares the system
  (`b10x:cortex`, `b10x:ess`).
- Contracts, by ID and kind, with `reference` naming the version cortex pins where it pins one:
  - `b10x:ekr/cli` (cli, `ekr@<EKR pin>`): `apply-extraction`, `view`, `mcp`, `postgres-schema`.
  - `b10x:ekr/extraction-document` (data_format, `ekr.extraction-document/1`).
  - `b10x:ekr/session` (protocol, `ekr-session@<EKR pin>`).
  - `b10x:connectors/cli` (cli, `connectors`, no version: cortex pins none):
    `connections launch`, `invoke`.
  - `b10x:ess/generate` (cli, `ess@<ESS pin>`): `ess generate`, `ess verify diff`.
  - `b10x:cortex/cli` (cli), `b10x:cortex/instance-spec` (data_format,
    `cortex.instance.InstanceSpec`), `b10x:cortex/ask` (service_api, `cortex.ask`).
- Edges, by ID: `b10x:cortex-calls-ekr` and `b10x:cortex-calls-connectors` (`runtime_calls`,
  system targets); one `uses_contract` edge per upstream contract,
  `b10x:cortex-uses-ekr-cli`, `b10x:cortex-uses-ekr-extraction-document`,
  `b10x:cortex-uses-ekr-session`, `b10x:cortex-uses-connectors-cli`, `b10x:cortex-uses-ess-generate`;
  and `b10x:cortex-generated-from-ess` (`generated_from`), as in the b10x fixture.
- A module of the one integration test binary (`tests/it/`, `mod` line in `tests/main.rs`) reads
  the files with `serde_yaml_ng` (already a dependency, `Cargo.toml:29`) and fails when:
  - one of the 8 contract IDs or 8 edge IDs above is missing;
  - the EKR version in the reference of `b10x:ekr/cli` differs from any of the 7 EKR pin sites:
    `src/main.rs:203` (`Setup::ekr_version` default), `.github/workflows/check.yml:19`
    (`EKR_VERSION`), `tests/common/mod.rs:20` (default `CORTEX_TEST_EKR` path) and `:198` (the
    spec's `ekr.version`), `AGENTS.md:280-285`, `website/docs/commands.md:392`,
    `website/docs/quickstart.md:46`;
  - the ESS version in the reference of `b10x:ess/generate` differs from `requires:` in
    `spec/ess-inputs.yaml`.
  The message names the site's path and line and both versions.
- Not held: the `0.0.43` literals in fixture specs under `tests/it/` (85 files on 2026-11-30),
  `spec/` scenarios and `examples/`; they are inputs of tests, not pins.
- Record `topospec validate --strict` over `topology/ecosystem.yaml` as the story's evidence, with
  the topospec commit it was built from. No `topospec` binary in the gate (topospec has no
  release); no network in the test.
- Offer the files to the topospec maintainers for `m1-inventory`; their repository is not edited
  from here.

## Acceptance

- `topospec validate --strict --spec topology/ecosystem.yaml` exits 0 at a named topospec commit.
- With the target of `b10x:cortex-uses-ekr-session` renamed to `b10x:ekr/stage`, the same command
  exits 2 with a TS002 line naming `b10x:ekr/stage`.
- With any one of the 8 contract IDs or 8 edge IDs removed from the files, `task check` fails in
  the new test, naming the missing ID.
- With the EKR version in `b10x:ekr/cli` changed and the 7 sites unchanged, the test fails naming
  each site and both versions; with one site changed and the declaration unchanged, it fails naming
  that site.
- With the ESS version in `b10x:ess/generate` changed and `spec/ess-inputs.yaml` unchanged, the test
  fails naming `spec/ess-inputs.yaml` and both versions; with `requires:` changed and the declaration
  unchanged, it fails the same way.
- Restored, the test passes and runs under 5 s.

## Not in this story

Required capabilities (`story:topology-hosting-needs`); the upstream-facts table
(`story:upstream-workarounds-versioned`); a topospec adapter that reads pins (a topospec M3 story);
the Claude CLI as a system (refused by TopoSpec 0.1).
