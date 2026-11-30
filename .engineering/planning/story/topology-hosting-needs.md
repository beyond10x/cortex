---
format: aep.planning-md/3
id: story:topology-hosting-needs
kind: story
status: draft
title: What a hosted cortex needs from its host is declared as required capabilities
relations:
- decomposes: epic:weft-hosted-cortex
- serves: vision:self-updating-instances
- depends_on: story:topology-runtime-edges
revision: 1
---
## Outcome

What a placed cortex needs from its host is declared as `requires_capability` edges in
`topology/cortex.yaml`, and the list of needs with no provider in the b10x topology is written for
weft's planning.

## Why

`docs/design/topospec-for-cortex.md`, idea 2; `epic:weft-hosted-cortex` "What it needs from its
host". A need no host provides is found today only when `cortex create` or the first scheduled run
fails on a placed instance. weft's `epic:managed-needs` provisions an instance's needs (PostgreSQL,
credential custody, the model through a gateway) and needs them in a form it can read. TopoSpec
resolves a capability ID (TS002, measured in the probe); TS008, provider resolution, is not built.

## Work

- Add to `topology/cortex.yaml` one `requires_capability` edge per need: credential custody
  (Connectors), a model route without interactive sign-in (a model gateway), a PostgreSQL store
  (EKR's provider), a persistent home volume and network egress (the host). A need present only
  for some instance specs (PostgreSQL) says so in the edge's `justification`, because `optional`
  is not read by topospec 0.1.
- Declare each capability on the system that provides it where one does; leave a need with no
  provider unresolved in a second file, and write the list of such needs into the epic body.
- Send that list to the weft maintainers for `epic:managed-needs`.

## Acceptance

- `topospec validate --strict` over `topology/cortex.yaml` exits 0 with every provided capability
  declared, at a named topospec commit.
- The second file, holding the needs with no provider, exits 2 with one TS002 line per such need,
  and the epic body lists the same needs.

## Depends on

`story:topology-runtime-edges`: the same file and its systems.

## Not in this story

Building TS008 (topospec's); provisioning anything (weft's); per-instance needs computed from an
instance spec.
