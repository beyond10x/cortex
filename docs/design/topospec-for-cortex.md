# TopoSpec for cortex

**Status:** ideas, nothing built. **Date:** 2026-11-30. **Read against:** cortex `main` at
`f01fd550b` (release 0.9.1) and `beyond10x/topospec` `main` at `4b30247` (slice 1 merged).

The owner, 2026-11-30 09:24 CET: "introduce TopoSpec to cortex - come up with ideas how this is
becoming useful for cortex". This document is that introduction and the ranked ideas. The top three
are filed as draft stories; see [Filed](#filed).

## What TopoSpec is

1. TopoSpec describes a software ecosystem as a typed graph: systems, their contracts and
   capabilities, typed edges between them (`build_depends_on`, `uses_contract`, `runtime_calls`,
   `requires_capability`, `deploys_on`, `generated_from` and 8 more), owners and lifecycle.
2. A system's identity is independent of where its code lives; a repository move is a `relocate`
   change, not a new system.
3. `topospec validate --strict` resolves every reference (TS002), refuses build cycles (TS003) and
   evaluates layer policies (TS004, TS005); `topospec check` compares the declared graph with
   observations from GitHub and Cargo and answers PASS, FAIL or UNKNOWN with fingerprinted findings.
4. The b10x instance is a fixture inside the topospec repository (`fixtures/b10x/`, 6 systems). It
   already holds `b10x:cortex` (kind `runtime`, layer `composition`) with one edge,
   `b10x:cortex-generated-from-ess`.
5. Not yet read by the loader: a relationship's `version_constraint`, `optional`, `scope` and
   `environment`, a contract's `compatibility_policy`, and declarations held in a consumer
   repository (topospec `docs/format.md` "Model fields this version does not read").

## What TopoSpec sees of cortex today

- cortex couples to its upstreams at run time, not at build time: it spawns `ekr`, `connectors`
  and `claude` as processes (`src/ekr.rs`, `src/connectors.rs`, `src/extract.rs`, `src/main.rs:34`,
  `:39`). Its Cargo manifests name no other b10x system as a dependency.
- So the Cargo evidence of topospec's fixture records for cortex `observations: 0`, `internal: 2`,
  `unexamined: 28` (`fixtures/b10x/observations/cargo.json`, cortex at `f01fd550b`). TopoSpec has
  no edge from cortex to EKR or Connectors, and neither EKR nor Connectors is a system of the b10x
  fixture yet.
- Every coupling cortex has to EKR, Connectors and the Claude CLI lives in prose and constants:
  the EKR pin `0.0.43` is the default of `cortex setup --ekr-version` (`src/main.rs:203`) and is
  repeated at 6 more sites that decide what runs or what a user installs
  (`.github/workflows/check.yml:19`, `tests/common/mod.rs:20` and `:198`, `AGENTS.md:280-285`,
  `website/docs/commands.md:392`, `website/docs/quickstart.md:46`); 106 files outside
  `.engineering/`, `generated/` and `CHANGELOG.md` name `0.0.43`, 85 of them test files under
  `tests/it/` (`git grep -l`, 2026-11-30). The "Upstream facts the code works around" table of
  `AGENTS.md` cites EKR 0.0.30 (2 rows), 0.0.31 (1 row), 0.0.43 (1 row), `claude` 2.1.289 and
  ESS 0.59.0 to 0.98.0.
- Pin moves are a large share of cortex's planning: 8 story slugs contain `pin`
  (`.engineering/planning/story/`: `aep-pin-0-80`, `dependency-pins-current`, `ekr-pin-0-0-43`,
  `ess-pin-0-59`, `ess-pin-0-77`, `ess-pin-0-98`, `ess-pin-newest`, `review-ekr-pin-and-busy`).

## Probe

A declaration of cortex, EKR, Connectors and weft with cortex's runtime edges (the
[appendix](#appendix-the-probe-declaration)) was run on 2026-11-30 through a `topospec` binary built
from commit `8a17ca6`, an ancestor of `main` `4b30247`:

| input | command | result |
|---|---|---|
| the declaration | `topospec validate --strict` | exit 0: `runtime_calls`, `uses_contract` to a contract, `requires_capability` to a capability and `deploys_on` are all accepted |
| the declaration | `topospec check` | `verdict UNKNOWN`, `not run TS006`, `not run TS017`, exit 3 (no observations given) |
| plus `weft build_depends_on cortex` | `topospec validate --strict` | `TS004 … b10x:weft (execution) depends on b10x:cortex (composition) … execution may depend on semantics, primitives, execution`, exit 1 |
| `uses_contract` to `b10x:ekr/stage`, a contract EKR does not declare | `topospec validate --strict` | `TS002 … contract b10x:ekr/stage is not declared`, exit 2 |
| Connectors without the capability `credential-custody` | `topospec validate --strict` | `TS002 … capability b10x:connectors/credential-custody is not declared`, exit 2 |

A required capability resolves only by its ID: TS008 ("required capabilities resolvable" through a
provider registry, design § 9.2) is not implemented, so a capability with no provider that can be
placed is not found.

## Answers from the topospec maintainers (2026-11-30)

1. A declaration file held by a consumer repository and composed into the b10x instance (design
   § 10.1) is not built and has no story; it is a candidate for topospec's `m1-inventory` epic.
   For now the instance lives only in topospec's `fixtures/b10x/`.
2. An adapter that reads runtime pins (a CI variable, a pinned-tool constant) into `runtime_calls`
   or `uses_contract` observations with a version is welcome as a proposal; it belongs to M3
   (observed topology), beside the GitHub and Cargo adapters, with recorded inputs and no network
   in tests. Reading `version_constraint` against the pin would be part of that story.
3. EKR and Connectors are public repositories and fit `m1-inventory`; no story yet, and not in
   topospec's slice 2.

## Ideas, ranked by value to cortex

Value is judged by how often the defect class has cost cortex work (the pin stories above, the
upstream-facts table) and by whether TopoSpec adds something cortex cannot check alone.

### 1. cortex's runtime contracts with EKR, Connectors and the Claude CLI are declared

- **Checks:** every contract cortex uses resolves to a contract its provider declares (TS002); the
  provider sees cortex as a consumer. Later, with `version_constraint` and the pin adapter of
  answer 2: the version cortex pins lies in the range the declaration states.
- **Reads:** the EKR pin (`src/main.rs:203`, `.github/workflows/check.yml:19`), the contracts cortex
  calls (`ekr apply-extraction` and the document `ekr.extraction-document/1`, `ekr session`,
  `ekr view`, `ekr mcp`; `connectors connections launch`, `connectors invoke`; `claude -p` with its
  isolation flags, `AGENTS.md` hard rules), and cortex's own contracts (the CLI, the spec file
  `cortex.instance.InstanceSpec`, the ask service `cortex.ask`).
- **Catches:** an EKR or Connectors change that renames or drops a contract cortex calls, seen in
  the upstream repository before release instead of in cortex's end-to-end tests after a pin
  bump; an EKR pin changed at one of its 7 sites and not the others.
- **First experiment (one story):** `story:topology-runtime-edges`. cortex writes the declaration of
  cortex, EKR, Connectors and ESS, 8 contracts and 8 edges, as `topology/ecosystem.yaml` and its
  system files (the Claude CLI is left out: TopoSpec 0.1 refuses a system outside the `b10x`
  qualifier, `TS-QUALIFIER`);
  a Rust test in cortex holds each version the files name to the 7 EKR pin sites and the ESS pin; the probe's
  `topospec validate --strict` run (exit 0, and TS002 on a renamed contract) is recorded as the
  story's evidence; the files are offered to topospec as cortex's part of `m1-inventory`.
- **Serves the weft-hosting epic:** yes. The same edges are the list of binaries and versions a
  weft placement of cortex must provide (`epic:weft-hosted-cortex`, "What weft places").

### 2. What a hosted cortex needs is declared as required capabilities

- **Checks:** each need of a placed cortex is a `requires_capability` edge to a capability some
  system provides: credential custody (Connectors), a model route without interactive sign-in (a
  model gateway), a PostgreSQL store (EKR's provider, optional per instance), a persistent home
  volume and egress (weft). TS002 resolves the IDs today; TS008, once built, finds a need with no
  provider.
- **Reads:** `epic:weft-hosted-cortex` "What it needs from its host", the spec file's `store`,
  `model` and `serve` settings (`spec/domains/instance.yaml`), `story:model-through-gateway`.
- **Catches:** a need no host provides, found when the topology is validated instead of when
  `cortex create` or the first scheduled run fails on a placed instance; a new need added to cortex
  (a new store backend, a new model route) without a provider.
- **First experiment (one story):** `story:topology-hosting-needs`. Put each of the 5
  `requires_capability` edges in `topology/ecosystem.yaml` when a declared system provides it (cited
  by path, line and commit) or in `topology/unprovided.yaml` when none does, and write which have no
  provider in the b10x topology; that list is handed to weft's `epic:managed-needs`.
- **Serves the weft-hosting epic:** yes, directly; it is the machine-readable form of that
  epic's host needs, and weft's `epic:managed-needs` provisions from such needs.

### 3. Each upstream workaround names the contract and version it was measured on

- **Checks:** each row of `AGENTS.md` "Upstream facts the code works around" names a contract of
  the declaration (idea 1) and the upstream version it was measured on; a pin newer than that
  version lists the rows to recheck.
- **Reads:** the table in `AGENTS.md`, `topology/`, the EKR pin and the ESS pin.
- **Catches:** a workaround that outlived its cause, or one a pin bump broke, unseen today: 3 rows
  cite EKR 0.0.30 or 0.0.31 while the pin is 0.0.43, and nothing records whether they were checked
  again at 0.0.34 or 0.0.43. (`story:ekr-pin-0-0-43` removed one such row, the web-page evidence
  kind, `tests/it/review_ekr_pin.rs:1-3`.)
- **First experiment (one story):** `story:upstream-workarounds-versioned`. A Rust test in cortex
  reads the table and `topology/` and fails when a row names no declared contract (the `claude` row
  is `external:claude`, compared to nothing) or a "checked at" version older than its pin; the 3 old
  EKR rows are rechecked at 0.0.43.
- **Serves the weft-hosting epic:** no; it is cortex maintenance. (A weft upgrade of the EKR it
  places would read the same list, but the epic promises no such upgrade.)

### 4. weft hosts cortex without depending on it to build

- **Checks:** the hosting relation is `cortex deploys_on weft`; a `build_depends_on` or
  `generated_from` edge from weft (layer `execution`) to cortex (layer `composition`) is refused by
  the b10x layer matrix (TS004).
- **Reads:** the b10x fixture's systems and `policies/layer-matrix.yaml`.
- **Catches:** weft linking a cortex crate to embed or seed it, which couples weft's build to
  cortex releases. weft states its catalog seeds the engine cortex 0.9.1; nothing in either
  repository refuses a build edge today.
- **First experiment:** done by the probe (TS004, exit 1). What remains is the accepted
  `deploys_on` edge in topospec's fixture, a change for the topospec maintainers, not a cortex
  story. Not filed.
- **Serves the weft-hosting epic:** yes.

### 5. A compact architecture context for agents working on cortex

- **Generates:** from the topology, the per-system context of design § 12.3: purpose, contracts,
  consumers, allowed dependencies. It could replace the hand-kept "Serves" and part of
  "Upstream facts" in `AGENTS.md`.
- **Catches:** `AGENTS.md` claims that drift from the graph.
- **Blocked on:** topospec has no `explain` command yet (design § 12.2 lists it as proposed).
  Not filed. Does not serve the weft-hosting epic.

### 6. Rejected: cortex instances as TopoSpec systems

An instance (its sources, connections, store) is runtime data, created and removed by operators;
TopoSpec IDs are immutable and never reused (design § 6.2), and deployments belong to CloudSpec and
weft (design § 4). `cortex sources` and the instance registry already answer which instance reads
which connection. Not filed.

## Filed

| story | idea | depends on |
|---|---|---|
| `story:topology-runtime-edges` | 1 | nothing |
| `story:topology-hosting-needs` | 2 | `story:topology-runtime-edges` (same files) |
| `story:upstream-workarounds-versioned` | 3 | `story:topology-runtime-edges` (reads its contracts) |

The first two are drafts under `epic:weft-hosted-cortex`; the third serves
`vision:self-updating-instances` directly. Each went through the four plan critics (records
`review-result:topology-stories-*-round-*`).

## Appendix: the probe declaration

```yaml
schema: topospec/0.1
ecosystem: {id: b10x, name: beyond10x}
systems:
  - id: b10x:cortex
    kind: runtime
    domain: knowledge
    layer: composition
    lifecycle: incubating
    owner: b10x:maintainers
    purpose: Evidence-backed knowledge systems
    contracts:
      - {id: b10x:cortex/cli, kind: cli, stability: unstable, reference: cortex@0.9.1}
      - {id: b10x:cortex/instance-spec, kind: data_format, stability: unstable, reference: cortex.instance.InstanceSpec@0.9.1}
      - {id: b10x:cortex/ask, kind: service_api, stability: unstable, reference: cortex.ask@0.9.1}
  - id: b10x:ekr
    kind: runtime
    domain: knowledge
    layer: execution
    lifecycle: incubating
    owner: b10x:maintainers
    purpose: Epistemic knowledge runtime
    contracts:
      - {id: b10x:ekr/cli, kind: cli, stability: unstable, reference: ekr@0.0.43}
      - {id: b10x:ekr/extraction-document, kind: data_format, stability: unstable, reference: ekr.extraction-document/1}
      - {id: b10x:ekr/session, kind: protocol, stability: unstable, reference: ekr-session@0.0.43}
  - id: b10x:connectors
    kind: runtime
    domain: infrastructure
    layer: execution
    lifecycle: incubating
    owner: b10x:maintainers
    purpose: Provider integrations and credential custody
    capabilities:
      - {id: b10x:connectors/credential-custody, context: credentials}
    contracts:
      - {id: b10x:connectors/cli, kind: cli, stability: unstable, reference: connectors@0.78.0}
  - id: b10x:weft
    kind: runtime
    domain: infrastructure
    layer: execution
    lifecycle: incubating
    owner: b10x:maintainers
    purpose: Realize specification-defined infrastructure
relationships:
  - {id: b10x:cortex-calls-ekr, type: runtime_calls, source: {kind: system, id: b10x:cortex}, target: {kind: system, id: b10x:ekr}}
  - {id: b10x:cortex-uses-ekr-extraction-document, type: uses_contract, source: {kind: system, id: b10x:cortex}, target: {kind: contract, id: b10x:ekr/extraction-document}}
  - {id: b10x:cortex-uses-ekr-session, type: uses_contract, source: {kind: system, id: b10x:cortex}, target: {kind: contract, id: b10x:ekr/session}}
  - {id: b10x:cortex-uses-connectors-cli, type: uses_contract, source: {kind: system, id: b10x:cortex}, target: {kind: contract, id: b10x:connectors/cli}}
  - {id: b10x:cortex-requires-credential-custody, type: requires_capability, source: {kind: system, id: b10x:cortex}, target: {kind: capability, id: b10x:connectors/credential-custody}}
  - {id: b10x:cortex-deploys-on-weft, type: deploys_on, source: {kind: system, id: b10x:cortex}, target: {kind: system, id: b10x:weft}}
```

The probe also carried the b10x layer matrix (`fixtures/b10x/policies/layer-matrix.yaml`) inline
under `policies`. The Connectors version `0.78.0` is the release installed where the probe ran,
not a pin of cortex: cortex names no Connectors version.
