---
format: aep.planning-md/3
id: story:upstream-workarounds-versioned
kind: story
status: draft
title: Each upstream workaround names its contract and the version it was last checked at
relations:
- decomposes: epic:weft-hosted-cortex
- serves: vision:self-updating-instances
- depends_on: story:topology-runtime-edges
revision: 1
---
## Outcome

Each row of `AGENTS.md` "Upstream facts the code works around" names the contract of
`topology/cortex.yaml` it concerns and the upstream version it was last checked at, and a test fails
when the pinned version is newer than that and the row has not been checked again.

## Why

`docs/design/topospec-for-cortex.md`, idea 3. Of the 6 rows, 2 cite EKR 0.0.30 and 1 cites EKR
0.0.31 while the pin is 0.0.43 (`src/ekr.rs:72`); nothing records whether they were checked again
at a later pin. `story:ekr-pin-0-0-43` found one such row obsolete, the web-page evidence kind
(`tests/it/review_ekr_pin.rs:1-3`).

## Work

- Give each row a contract ID from `topology/cortex.yaml` and a "checked at" version; recheck the 3
  rows that cite 0.0.30 or 0.0.31 at 0.0.43 and update or remove them.
- A module of `tests/it/` reads the table and the declaration and fails, naming the row, when a row
  names no declared contract or a "checked at" version older than the pin.
- `AGENTS.md` says that a pin bump updates the "checked at" column.

## Acceptance

- With a row's "checked at" set to a version older than the pin, `task check` fails naming that
  row; restored, it passes. The test runs under 5 s.
- Every row names a contract `topology/cortex.yaml` declares.

## Depends on

`story:topology-runtime-edges`: the contracts the rows name.

## Not in this story

Reading `version_constraint` in topospec, or a pin adapter there (topospec M3).
