---
format: aep.planning-md/3
id: story:upstream-workarounds-versioned
kind: story
status: proposed
title: Each upstream workaround names its contract and the version it was last checked at
relations:
- serves: vision:self-updating-instances
- depends_on: story:topology-runtime-edges
scope:
- confidence: cited
  path: AGENTS.md
- confidence: inferred
  path: tests/it/upstream_facts.rs
- confidence: cited
  path: tests/main.rs
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:44:46Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"review_outcome":4}}}
---
## Outcome

Each row of `AGENTS.md` "Upstream facts the code works around" names the upstream contract it
concerns and the upstream version it was last checked at; a test fails when a row's pinned upstream
is newer than that version; and the 3 rows that cite EKR 0.0.30 or 0.0.31 are rechecked at the
EKR pin.

## Why

`docs/design/topospec-for-cortex.md`, idea 3. The table has 6 rows: 2 cite EKR 0.0.30, 1 cites EKR
0.0.31, 1 cites EKR 0.0.43, 1 cites `claude` 2.1.289 and 1 cites ESS 0.59.0 through 0.98.0. The EKR
pin is 0.0.43 (`src/main.rs:203`); nothing records whether the 3 older rows were checked again at a
later pin. `story:ekr-pin-0-0-43` found one such row obsolete, the web-page evidence kind
(`tests/it/review_ekr_pin.rs:1-3`).

This story is cortex maintenance and serves the vision directly. It is not part of
`epic:weft-hosted-cortex`, which promises nothing about upgrading EKR.

## Work

- Add a "contract" and a "checked at" column to the table. Each row is compared as follows:
  - the 4 EKR rows: a contract of `b10x:ekr` in `topology/systems/ekr.yaml`; compared to the EKR
    pin, `src/main.rs:203`;
  - the ESS row: `b10x:ess/generate`; "checked at" is the upper end of its range; compared to
    `requires:` in `spec/ess-inputs.yaml`;
  - the `claude` row: `external:claude`, an upstream outside the ecosystem (TopoSpec 0.1 refuses a
    system outside the `b10x` qualifier, `TS-QUALIFIER`); cortex pins no `claude` version, so the
    row is compared to nothing and only needs a non-empty "checked at".
- Recheck the 3 rows that cite EKR 0.0.30 or 0.0.31 against EKR 0.0.43, each with a command or a
  test of the tree, and keep, update or remove the row by its result.
- A module of `tests/it/` reads the table and `topology/` (read only; this story declares no
  contract) and fails, naming the row, when a row names a contract the declaration does not hold
  (other than `external:<name>`), has no "checked at", or has a "checked at" older than its pin.
  Its `mod` line in `tests/main.rs` is shared with `story:topology-hosting-needs`, which adds one
  too; whichever merges second rebases it.
- `AGENTS.md` says that a pin bump rechecks and updates the "checked at" of its rows.

## Acceptance

- With the "checked at" of an EKR row set to a version older than `src/main.rs:203`, `task check`
  fails naming that row; restored, it passes in under 5 s.
- With the "checked at" of the ESS row set to a version older than `requires:` in
  `spec/ess-inputs.yaml`, the test fails naming that row; restored, it passes.
- With a row's contract renamed to one `topology/` does not declare, the test fails naming the row.
- Each of the 3 rows that cited EKR 0.0.30 or 0.0.31 has a recheck entry in this story's body
  ("Rechecks"): the row, the command or test run against EKR 0.0.43, its output, and the result
  (kept, updated or removed), and the table matches that result.

## Depends on

`story:topology-runtime-edges`: the contracts the rows name.

## Not in this story

Reading `version_constraint` in topospec, or a pin adapter there (topospec M3); declaring a
contract under `topology/`.
