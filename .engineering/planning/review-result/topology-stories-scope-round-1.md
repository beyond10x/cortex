---
format: aep.planning-md/3
id: review-result:topology-stories-scope-round-1
kind: review-result
status: active
title: 'Plan critic (scope), round 1: topology stories'
relations:
- reviews: story:topology-runtime-edges
- reviews: story:topology-hosting-needs
- reviews: story:upstream-workarounds-versioned
revision: 1
---
needs-revision

- story:topology-runtime-edges — the Why quotes "a pin written in one of the 7 files and not the others", but the test holds versions only to `src/ekr.rs` and `.github/workflows/check.yml`. The other 5 files are not held, and the body does not say that was dropped. Separately, the pin default is at `src/main.rs:203`; `src/ekr.rs:72` is only a doc comment. — docs/design/topospec-for-cortex.md:92
- story:upstream-workarounds-versioned — the acceptance "Every row names a contract `topology/cortex.yaml` declares" cannot hold for 2 of the 6 rows. One is the `claude` 2.1.289 row and the other is the ESS 0.59.0 through 0.98.0 row. story:topology-runtime-edges declares no ESS contract and no system that owns `claude -p`. The body also says "the pin" in the singular, so it does not say which pin the `claude` and ESS rows are compared against (EKR's pin or ESS's `spec/ess-inputs.yaml`). The story must state how those rows are handled or what story 1 adds. — AGENTS.md:214
- story:upstream-workarounds-versioned — no sentence of the epic asks for this outcome. The epic promises placing, provisioning, scheduling, health and removal, and says nothing about upgrading an EKR. The design doc itself rates idea 3 as serving the epic only "partly", through a weft upgrade. The story's Why never names that link, and its work is rechecking and removing AGENTS.md rows. The body must say which epic sentence it serves, or the `decomposes` edge to the epic must be reconsidered. — docs/design/topospec-for-cortex.md:133

What I read: 4 artifacts (the epic and the 3 stories) and the design doc, through `aep plan artifact show` and `aep plan artifact graph`. I also checked the AGENTS.md table (6 rows) and where the pin `0.0.43` is written. From the design doc's ideas 1-3 I extracted 13 promises and traced 11 fully. The two narrowed ones are the 7-file pin check (idea 1) and "each row" (idea 3). No item reaches into the epic's "Not in this epic" list. No other store item claims these outcomes, and no two of the three stories claim the same outcome.

Not established or out of my lane:
- The `claude -p` contract has no owning system in story 1's system list, so `topospec validate --strict` would likely return TS002 on it. That is a feasibility question for the design critic.
- Whether "a named topospec commit" is checkable is for the acceptance critic.
- Epic promises that no story claims (health reading, add and remove through weft, the placement description) are deliberate omissions per the brief, so I did not count them as gaps.

```findings
- file: docs/design/topospec-for-cortex.md
  line: 92
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "story:topology-runtime-edges quotes the pin written in 7 files in its Why but its test holds versions only to src/ekr.rs and .github/workflows/check.yml, so idea 1's 'a pin written in one of the 7 files and not the others' is narrowed with nothing recording the dropped files (the pin default is also at src/main.rs:203, not src/ekr.rs:72)"
- file: AGENTS.md
  line: 214
  category: scope
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "story:upstream-workarounds-versioned promises every row names a declared contract, but the claude 2.1.289 row and the ESS 0.59.0-0.98.0 row have no contract or pin in story:topology-runtime-edges, and the body does not say how those rows are handled or which pin 'the pin' is"
- file: docs/design/topospec-for-cortex.md
  line: 133
  category: scope
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "story:upstream-workarounds-versioned is not traceable to any sentence of epic:weft-hosted-cortex (the epic promises no weft upgrade of EKR; the design doc says idea 3 serves it only 'partly') and its Why names no such link, so it reaches beyond the parent unless the body states the epic sentence it serves"
```
