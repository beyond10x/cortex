---
format: aep.planning-md/3
id: review-result:topology-stories-parallel-round-1
kind: review-result
status: active
title: 'Plan critic (parallel), round 1: topology stories'
relations:
- reviews: story:topology-runtime-edges
- reviews: story:topology-hosting-needs
- reviews: story:upstream-workarounds-versioned
revision: 1
---
needs-revision

- story:upstream-workarounds-versioned — its acceptance ("Every row names a contract `topology/cortex.yaml` declares") covers the sixth row of the table. That row concerns `ess generate --kind docs` (ESS 0.59.0 to 0.98.0), and `story:topology-runtime-edges` declares only the systems `b10x:cortex`, `b10x:ekr` and `b10x:connectors`. So this story must add an ESS system or contract, or a Claude system for rows citing `claude` 2.1.289, to `topology/cortex.yaml`. `story:topology-hosting-needs` edits that same file (a system's `requires_capability` edges and capability declarations). The two share the file, no `depends_on` edge or sentence orders them, and neither body names the other. The need for the edit is inferred from the row text. The shared file is cited. A revision either adds an ordering edge between the two stories with `topology/cortex.yaml` as the reason, or has `story:topology-runtime-edges` declare every contract the six rows name, so this story only reads the file.

Pairs I found no finding on:
- `story:topology-runtime-edges` and `story:topology-hosting-needs`: they share `topology/cortex.yaml`, and a `depends_on` edge records it.
- `story:topology-runtime-edges` and `story:upstream-workarounds-versioned`: both add a `mod` line to `tests/main.rs`, and a `depends_on` edge orders them.

**What you read:** 3 stories, the epic `epic:weft-hosted-cortex`, and `tests/main.rs`. Commands: `aep plan artifact show` on each of the four artifacts, `aep plan artifact list --format json`, `aep plan artifact waves`, plus `git grep` and `sed` on `AGENTS.md`, `src/ekr.rs`, `.github/workflows/check.yml` and `tests/`. Surfaces: 3 cited, 0 inferred, 0 unplaceable (one finding rests on an inferred need to edit the shared file). Of 2 acceptance reads that trace to a producer in the set (`story:topology-hosting-needs` and `story:upstream-workarounds-versioned` each read `topology/cortex.yaml`, which `story:topology-runtime-edges` creates), 2 are recorded by a `depends_on` edge.

**What I could not establish:**
- `story:topology-hosting-needs` names its "second file" with no path. That file does not exist yet and no other story in the set touches it, so I could not check it for collisions.
- Outside my lane (design or acceptance critic): `story:topology-runtime-edges` says the EKR pin is checked "to `src/ekr.rs`", but the only `0.0.43` hits there are doc comments (`src/ekr.rs:72`, `:170`, `:187`, `:205`). The pin the test compares against is not named as a constant.

```findings
- file: .engineering/planning/story/upstream-workarounds-versioned.md
  line: 38
  category: parallel-safety
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "the acceptance needs a contract in topology/cortex.yaml for every row of the table, including the ESS row (ess generate --kind docs) that story:topology-runtime-edges does not declare, so this story must edit the same file as story:topology-hosting-needs (lines 34-35 there) with no ordering edge between the two and neither body naming the other; the need to edit is inferred from the row text, the shared file is cited"
```
