---
format: aep.planning-md/3
id: story:topology-runtime-edges
kind: story
status: draft
title: cortex's runtime contracts with EKR, Connectors and Claude are a TopoSpec declaration held to the pins
relations:
- decomposes: epic:weft-hosted-cortex
- serves: vision:self-updating-instances
revision: 1
---
## Outcome

cortex's runtime coupling to EKR, Connectors and the Claude CLI is written as a `topospec/0.1`
declaration in `topology/cortex.yaml`, which `topospec validate --strict` accepts, and a cortex test
fails when a version the declaration names differs from the pin in the code.

## Why

`docs/design/topospec-for-cortex.md`, idea 1. cortex couples to its upstreams by spawning
processes, so TopoSpec's Cargo evidence sees none of it (`observations: 0`, `unexamined: 28` for
cortex in topospec's `fixtures/b10x/observations/cargo.json`). The EKR pin `0.0.43` is written in 7
files (`.github/workflows/check.yml:19`, `src/ekr.rs:72`, `tests/common/mod.rs:20`, `:198`,
`AGENTS.md:280-285`, `website/docs/commands.md:392`, `website/docs/quickstart.md:46`), and no
upstream repository can see which of its contracts cortex calls. The probe in the design document
showed `topospec validate --strict` accepting the edges (exit 0) and refusing a renamed contract
(TS002, exit 2).

## Work

- `topology/cortex.yaml`: the systems `b10x:cortex`, `b10x:ekr`, `b10x:connectors` and the
  contracts cortex calls (`ekr apply-extraction` with `ekr.extraction-document/1`, `ekr session`,
  `ekr view`, `ekr mcp`; `connectors connections launch`, `connectors invoke`; `claude -p`), cortex's
  own contracts (CLI, `cortex.instance.InstanceSpec`, `cortex.ask`), and one `runtime_calls` or
  `uses_contract` edge per use. IDs follow topospec's `TS-ID-CHARS`; system IDs match the b10x
  fixture.
- A module of the one integration test binary (`tests/it/`) reads the file and holds each version
  it names for EKR to `src/ekr.rs` and `.github/workflows/check.yml`. No network, no `topospec`
  binary in the gate (topospec has no release).
- Record `topospec validate --strict` over the file as the story's evidence, with the topospec
  commit it was built from.
- Offer the file to the topospec maintainers as cortex's part of their `m1-inventory` epic; their
  repository is not edited from here.

## Acceptance

- `topospec validate --strict --spec topology/cortex.yaml` exits 0 at a named topospec commit.
- The same file with one `uses_contract` target renamed exits 2 with TS002 naming that contract.
- With the EKR version in `topology/cortex.yaml` changed and the code unchanged, `task check`
  fails in the new test, naming both versions; restored, it passes. The test runs under 5 s.

## Not in this story

Required capabilities (`story:topology-hosting-needs`); the upstream-facts table
(`story:upstream-workarounds-versioned`); a topospec adapter that reads pins (a topospec M3 story).
