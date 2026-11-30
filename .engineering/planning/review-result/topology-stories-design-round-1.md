---
format: aep.planning-md/3
id: review-result:topology-stories-design-round-1
kind: review-result
status: active
title: 'Plan critic (design), round 1: topology stories'
relations:
- reviews: story:topology-runtime-edges
- reviews: story:topology-hosting-needs
- reviews: story:upstream-workarounds-versioned
revision: 1
---
needs-revision

Findings:

story:topology-runtime-edges — the "Every row names a contract `topology/cortex.yaml` declares" acceptance in story:upstream-workarounds-versioned cannot hold for the ESS docs-generation row (`ess generate --kind docs`, `AGENTS.md:216`), because the contract list here (EKR, Connectors, `claude -p`, cortex's own) declares no ESS contract and no body assigns adding one. If story:upstream-workarounds-versioned adds it, that story edits the file this story creates and the file story:topology-hosting-needs extends. The seam closes by adding the ESS generator contract (the one row 6 concerns) to this story's Work, so the depends_on edge already declared covers it. — .engineering/planning/story/topology-runtime-edges.md:32-33, .engineering/planning/story/upstream-workarounds-versioned.md:38, AGENTS.md:216

The other edges hold. There is no cycle, no chain (one producer, two readers) and no horizontal slice. The two `depends_on` edges to story:topology-runtime-edges match what story:topology-hosting-needs and story:upstream-workarounds-versioned read: the file, its systems and its contracts.

What I read: 3 stories (`aep plan artifact show` on each), `aep plan artifact relations`, `validate` (valid, nothing about these three), `graph` and `list --format json`. I also read `docs/design/topospec-for-cortex.md`, `epic:weft-hosted-cortex`, the `AGENTS.md` upstream-facts table and the topospec `validate` source and `format.md`. I walked 3 `depends_on` edges, plus the `decomposes`, `serves` and `informed_by` edges to the epic, the vision and `story:ekr-pin-0-0-43`. That includes edges outside the set, and no cycle. I traced 3 acceptance reads to a producer in the set (the two stories reading `topology/cortex.yaml`, and the contract set story:upstream-workarounds-versioned reads). All 3 have an edge.

What I could not establish (out of my lane, so none of it sets the verdict):
- **Pins (acceptance lane):** story:upstream-workarounds-versioned names no pin for the "older than the pin" test on the `claude` and ESS rows. Story 1's test holds only the EKR version, `claude` 2.1.289 is written only at `AGENTS.md:214`, and the ESS pin sits in `spec/ess-inputs.yaml`.
- **Second file (acceptance lane):** story:topology-hosting-needs's second file has no path, and a standalone `topospec validate --spec` run needs its own system declarations.
- **Self-referential check (scope lane):** story:topology-runtime-edges declares EKR's contracts itself, so its TS002 check proves only cortex's own copy. It catches no upstream rename until topospec composes consumer files, which the maintainers have not built.
- **Version names (scope lane):** the file names versions for Connectors and `claude` that cortex does not pin, and the story does not say what they are.

```findings
- file: .engineering/planning/story/topology-runtime-edges.md
  line: 32
  category: design
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "the contract list declares no ESS contract, so the acceptance of story:upstream-workarounds-versioned that every AGENTS.md row names a declared contract cannot hold for the ESS docs-generation row, and adding it there would edit the file this story creates; the ESS generator contract belongs in this story's Work"
```
