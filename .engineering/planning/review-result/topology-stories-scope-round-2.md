---
format: aep.planning-md/3
id: review-result:topology-stories-scope-round-2
kind: review-result
status: active
title: 'Plan critic (scope), round 2: topology stories'
relations:
- reviews: story:topology-runtime-edges
- reviews: story:topology-hosting-needs
- reviews: story:upstream-workarounds-versioned
revision: 1
---
needs-revision
- story:topology-runtime-edges — the title says "EKR, Connectors and Claude" are declared, but the Outcome and "Not in this story" say the Claude CLI is not declared (TopoSpec 0.1 refuses it, `TS-QUALIFIER`), and ESS is declared though the title omits it. The title still claims the narrowed promise, so it needs to name EKR, Connectors and ESS. — .engineering/planning/story/topology-runtime-edges.md:6
- story:topology-runtime-edges — the story `decomposes epic:weft-hosted-cortex`, but its Why and Work cite no epic sentence and nowhere say it claims only part of it. The only sentence it traces to is "holding the cortex binary of one release and the `ekr` binary that release pins". The ESS contract and the `generated_from` edge are build-time and not in the epic. The body must name the sentence it claims and say the ESS and `cortex/*` declarations serve idea 1 rather than the epic. This is the same standard round 1 applied to the third story. — .engineering/planning/epic/weft-hosted-cortex.md:43

What I read: 6 artifacts through `aep plan artifact show` (the epic, the 3 stories, round 1's `review-result:topology-stories-scope-round-1` and `vision:self-updating-instances`), plus `aep plan artifact graph` and `docs/design/topospec-for-cortex.md`. I checked the 7 pin-site lines against the tree and found they match. I also checked the `AGENTS.md` table (6 rows).

Round 1 follow-up:
- Finding 1 (7-file pin check) is fixed. The story lists all 7 sites with correct lines, with `src/main.rs:203` as the default.
- Finding 2 (contract for the `claude` and ESS rows) is fixed. `external:claude` and `b10x:ess/generate` are handled, and the ESS pin is `spec/ess-inputs.yaml`.
- Finding 3 (story:upstream-workarounds-versioned has no epic sentence) is fixed. The `decomposes` edge is gone, it now serves the vision, and its Why says it is not part of the epic.

From the epic and ideas 1-3, I extracted 12 promises and traced all 12 to an item. Of the epic's promises, I extracted the 4 that stories 1 and 2 touch (binary and version pins, host needs, PostgreSQL, volume) and traced all 4. For ideas 1-3, I extracted 8 and traced all 8. The epic's other promises (scheduling, health, add and remove, the placement description) are not claimed, and your brief names that as deliberate. No two items claim the same outcome. No item reaches into the epic's "Not in this epic" list.

Not established or out of my lane:
- Whether the vision's "Measured by" list covers cortex-maintenance work like the workaround recheck. A `serves` edge promises nothing, so I did not count it as reach.
- `topology/` does not exist yet, which is expected for drafts.
- Whether the acceptance lines are checkable, and whether `unprovided.yaml` exiting 2 is a sound design, belong to other lanes.

```findings
- file: .engineering/planning/story/topology-runtime-edges.md
  line: 6
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the title names Claude as declared, but the Outcome and 'Not in this story' exclude the Claude CLI (TS-QUALIFIER) and declare ESS, so the title still carries the narrowed promise and must name EKR, Connectors and ESS"
- file: .engineering/planning/epic/weft-hosted-cortex.md
  line: 43
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "story:topology-runtime-edges decomposes the epic but its body cites no epic sentence and does not say it claims only 'the ekr binary that release pins' of 'What weft places'; the ESS contract and generated_from edge are not traceable to the epic, so the body must name the sentence it serves and say which declarations serve idea 1 alone"
```
