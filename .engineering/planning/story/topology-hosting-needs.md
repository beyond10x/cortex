---
format: aep.planning-md/3
id: story:topology-hosting-needs
kind: story
status: implemented
title: What a hosted cortex needs from its host is declared as required capabilities
relations:
- decomposes: epic:weft-hosted-cortex
- serves: vision:self-updating-instances
- depends_on: story:topology-runtime-edges
scope:
- confidence: cited
  path: .engineering/planning/epic/weft-hosted-cortex.md
- confidence: inferred
  path: tests/it/topology_needs.rs
- confidence: cited
  path: tests/main.rs
- confidence: cited
  path: topology
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:44:46Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"review_outcome":3}}}
- {from: "proposed", to: "active", at: "2026-11-30T09:12:48Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"review_outcome":3}}}
- {from: "active", to: "implemented", at: "2026-11-30T09:25:18Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":3,"review_outcome":4}}}
---
## Outcome

Each of the five needs a placed cortex has of its host is a `requires_capability` edge in exactly one
of two declarations: `topology/ecosystem.yaml` when a declared system provides it, and
`topology/unprovided.yaml` when none does. The needs with no provider are listed in
`epic:weft-hosted-cortex` for weft's planning.

## Why

`docs/design/topospec-for-cortex.md`, idea 2; `epic:weft-hosted-cortex` "What it needs from its
host". A need no host provides is found today only when `cortex create` or the first scheduled run
fails on a placed instance. weft's `epic:managed-needs` provisions an instance's needs (PostgreSQL,
credential custody, the model through a gateway) and needs them in a form it can read. TopoSpec
resolves a capability ID (TS002, measured in the probe); TS008, provider resolution, is not built,
and topospec's b10x fixture declares no capability on any system.

## Work

- The five needs, by capability ID: `credential-custody`, `model-route` (a model call without
  interactive sign-in), `postgres-store`, `home-volume` (a persistent volume for `$CORTEX_HOME`),
  `egress` (network to the Connectors providers, the model or gateway, and PostgreSQL).
- Provider criterion: a need is provided when a system of `topology/` declares the capability and
  its repository, at a commit the capability's declaration names, has a document or code that
  provides it, cited by path and line in the edge's `justification`. A need without such a citation
  is unprovided. The PostgreSQL need is present only for specs whose `store` names `postgres`; its
  `justification` says so, because `optional` is not read by topospec 0.1.
- `topology/ecosystem.yaml` (from `story:topology-runtime-edges`) gains the edges of the provided
  needs and the capability declarations on their providers.
- `topology/unprovided.yaml`: an ecosystem file naming the same `systems/*.yaml` and holding only
  the edges of the unprovided needs.
- A module of `tests/it/` reads both files and fails when one of the five needs is in neither file
  or in both. Its `mod` line in `tests/main.rs` is shared with
  `story:upstream-workarounds-versioned`, which adds one too; whichever merges second rebases it.
- Write the unprovided needs into `epic:weft-hosted-cortex` "What it needs from its host" and send
  the list to the weft maintainers for `epic:managed-needs`.

## Acceptance

- `topospec validate --strict --spec topology/ecosystem.yaml` exits 0 at a named topospec commit.
- Each provided need's edge in `topology/ecosystem.yaml` has a `justification` naming a path, a line
  and a commit.
- `topospec validate --strict --spec topology/unprovided.yaml` exits 2 with one TS002 line per edge
  in that file, and no other finding.
- The epic body lists, by capability ID, the same needs `topology/unprovided.yaml` holds.
- With one need's edge removed from both files, or copied into the other file, `task check` fails
  naming the need; restored, it passes in under 5 s.

## Depends on

`story:topology-runtime-edges`: the files and systems under `topology/`.

## Not in this story

Building TS008 (topospec's); provisioning anything (weft's); per-instance needs computed from an
instance spec.
