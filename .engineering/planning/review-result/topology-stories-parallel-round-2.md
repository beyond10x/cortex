---
format: aep.planning-md/3
id: review-result:topology-stories-parallel-round-2
kind: review-result
status: active
title: 'Plan critic (parallel), round 2: topology stories'
relations:
- reviews: story:topology-runtime-edges
- reviews: story:topology-hosting-needs
- reviews: story:upstream-workarounds-versioned
revision: 1
---
needs-revision

The round 1 finding is fixed. `story:topology-runtime-edges` now declares `systems/ess.yaml` and the contract `b10x:ess/generate`. `story:upstream-workarounds-versioned` treats the `claude` row as `external:claude` and says it "declares no contract". That story now only reads `topology/`, so the `topology/cortex.yaml` collision is gone.

One new collision is left.

story:topology-hosting-needs — it and `story:upstream-workarounds-versioned` each add a module to the one test binary, so each needs a `mod` line in `tests/main.rs` (cited, both bodies). Neither body says so, and no `depends_on` edge or sentence orders them; they are siblings that both depend only on `story:topology-runtime-edges`. A revision either adds an ordering edge between the two with `tests/main.rs` as the reason, or has each body state the `mod` line as a known shared line, so a person accepts the merge. This is cited, but the collision is small: the entries sit at different alphabetical positions. — .engineering/planning/story/topology-hosting-needs.md:43, .engineering/planning/story/upstream-workarounds-versioned.md:42, tests/main.rs:2

**What you read:** 4 stories plus the round-1 review, `epic:weft-hosted-cortex` untouched this round. Commands: `aep plan artifact show` on the three stories and the round-1 result, `aep plan artifact list --format json`, `aep plan artifact waves`, `ls` and `grep` on the story files, and `sed` on `tests/main.rs` and `AGENTS.md`.

Surfaces: 3 of 3 stories cited, 0 inferred, 0 unplaceable. Of 4 acceptance reads traced to a producer in the set, 4 are recorded by a `depends_on` edge:
- `story:topology-hosting-needs` reads the `topology/` files from `story:topology-runtime-edges`.
- `story:upstream-workarounds-versioned` reads the same files from `story:topology-runtime-edges`.
- `story:upstream-workarounds-versioned` reads `topology/systems/ekr.yaml`, which `story:topology-hosting-needs` may add capability declarations to. This is a read of a contract name, with no ordering between those two. I did not make it a finding, because the contract names do not change.
- `story:topology-runtime-edges` reads the pin sites. `story:upstream-workarounds-versioned` edits the `AGENTS.md` table (lines 207 to 214), while the pin site is at lines 280 to 285. The sites hold unless the table edit adds lines above them. The test message names a line, but I did not make this a finding.

**What I could not establish:**
- `story:topology-hosting-needs` still names no path for the provider's repository document it cites. That is outside my lane, so I do not count it.
- Outside my lane (acceptance): the EKR pin "to `src/ekr.rs`" from round 1 no longer appears in the revised body.

```findings
- file: .engineering/planning/story/topology-hosting-needs.md
  line: 43
  category: parallel-safety
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "this story and story:upstream-workarounds-versioned (line 42) each add a module to tests/it/ and so each need a mod line in tests/main.rs (cited, both bodies; tests/main.rs:2 requires the line); neither body mentions the other and no depends_on edge orders them, so a wave would hold both; the fix is an ordering edge with tests/main.rs as the reason, or each body naming the shared mod line"
```
