---
format: aep.planning-md/3
id: review-result:topology-stories-acceptance-round-1
kind: review-result
status: active
title: 'Plan critic (acceptance), round 1: topology stories'
relations:
- reviews: story:topology-runtime-edges
- reviews: story:topology-hosting-needs
- reviews: story:upstream-workarounds-versioned
revision: 1
---
needs-revision

story:topology-runtime-edges — acceptance 1, "`topospec validate --strict --spec topology/cortex.yaml` exits 0", is also met by a file that declares only `b10x:cortex`. No acceptance requires the contracts and edges listed in Work, so the Outcome's "runtime coupling to EKR, Connectors and the Claude CLI is written" is never checked. Name the contracts and edges the file must hold, for example each contract id and one edge per use — .engineering/planning/story/topology-runtime-edges.md:47

story:topology-runtime-edges — acceptance 2 renames a `uses_contract` target, but Work line 34 lets each use be a `runtime_calls` or a `uses_contract` edge. If the file uses `runtime_calls`, which targets systems, the check cannot be run. State which edge type carries each contract use — .engineering/planning/story/topology-runtime-edges.md:48

story:topology-runtime-edges — acceptance 3 fails the test on a change to the EKR version "with the code unchanged", but `src/ekr.rs`, the file the test reads, holds no pin. Line 72 is a doc comment, and the other `0.0.43` hits there are comments too. The pin in code is `src/main.rs:203` (`default_value = "0.0.43"`) and `tests/common/mod.rs:20`. Neither the story nor the design doc's list of 7 files names `src/main.rs`. Name the file and symbol the test reads — .engineering/planning/story/topology-runtime-edges.md:49 (`git grep -n 0.0.43 -- src` shows `src/ekr.rs:72` as a `///` comment and `src/main.rs:203` as the clap default)

story:topology-hosting-needs — acceptances 1 and 2 pass for any split of the five needs between the two files, because nothing says what "no provider in the b10x topology" means. The b10x fixture declares no capability anywhere and has no `ekr` or `connectors` system, so the file would decide the split by declaring capabilities on those systems itself. The Outcome and Work line 29 also put one edge per need in `topology/cortex.yaml`, while acceptance 1 only holds if the no-provider edges are not in it. State the provider criterion and which edges each file holds — .engineering/planning/story/topology-hosting-needs.md:40 (`ls fixtures/b10x/systems` in topospec lists `cloudspec cortex ess slot substrate weft`; `grep -rn capabilit fixtures/b10x/systems` finds nothing)

story:topology-hosting-needs — acceptance 2 joins two outcomes with "and": the second file's TS002 lines, and the epic body's list. One can pass while the other fails. Split it into two bullets — .engineering/planning/story/topology-hosting-needs.md:42

story:upstream-workarounds-versioned — acceptance 2, "Every row names a contract `topology/cortex.yaml` declares", cannot hold for the `ess generate --kind docs` / Docusaurus row (`AGENTS.md:216`). The story-1 declaration lists only EKR, Connectors, Claude and cortex contracts, and this story depends only on story 1. Either name the contract for that row or exclude it — .engineering/planning/story/upstream-workarounds-versioned.md:38

story:upstream-workarounds-versioned — acceptance 1's "a version older than the pin" is defined only for EKR rows. The `claude` 2.1.289 row (`AGENTS.md:214`) has no pin anywhere in the tree, and the ESS row cites a range "0.59.0 through 0.98.0". Say which pin each row is compared to and what happens to rows with none — .engineering/planning/story/upstream-workarounds-versioned.md:36

story:upstream-workarounds-versioned — the acceptance never says the 3 rows citing EKR 0.0.30 or 0.0.31 were rechecked. Setting "checked at" to 0.0.43 satisfies the test without any recheck. Add what shows each of the three was rechecked, such as kept, updated or removed, with the command and its result — .engineering/planning/story/upstream-workarounds-versioned.md:28

What I read: 3 artifacts, given 3 and read 3, each in full with `aep plan artifact show` (`story:topology-runtime-edges`, `story:topology-hosting-needs`, `story:upstream-workarounds-versioned`), plus the story lifecycle. I checked the tree citations (7 pin locations, `review_ekr_pin.rs:1-3`, the 6 rows of `AGENTS.md:207-216`, `ekr view`/`launch`/`invoke` in `src`), the epic's "What it needs from its host", the design doc, and topospec `docs/format.md` and `fixtures/b10x`.

What I could not establish:
- I did not run `topospec`, so I did not confirm exit 0, TS002 or exit 2 behaviour on a real file beyond the design doc's recorded probe.
- Whether the ESS row and the `claude` row belong in the table at all is a scope question, outside my lane.
- `depends_on` edges (stories 2 and 3 on story 1) and the shared `topology/cortex.yaml` surface belong to the design and parallel-safety critics, outside my lane.

```findings
- file: .engineering/planning/story/topology-runtime-edges.md
  line: 47
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "acceptance 1 (validate exits 0) is also met by a file declaring only b10x:cortex; no acceptance requires the contracts and edges Work lists, so the Outcome's runtime coupling is never checked"
- file: .engineering/planning/story/topology-runtime-edges.md
  line: 48
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "acceptance 2 renames a uses_contract target but Work line 34 allows runtime_calls or uses_contract per use, so the check cannot be run if the file uses runtime_calls; state the edge type per contract use"
- file: .engineering/planning/story/topology-runtime-edges.md
  line: 49
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "acceptance 3 holds the declared EKR version to the code, but src/ekr.rs holds no pin (line 72 is a doc comment); the pin is src/main.rs:203 and tests/common/mod.rs:20, so the file and symbol the test reads are unnamed"
- file: .engineering/planning/story/topology-hosting-needs.md
  line: 40
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "acceptances 1 and 2 pass for any split of the five needs between the two files because 'no provider in the b10x topology' is undefined (the b10x fixture declares no capability and no ekr or connectors system), and the Outcome puts every need's edge in topology/cortex.yaml while acceptance 1 only holds without the no-provider edges"
- file: .engineering/planning/story/topology-hosting-needs.md
  line: 42
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "acceptance 2 joins two independent outcomes with 'and' (the second file's TS002 lines, the epic body's list); split into two bullets"
- file: .engineering/planning/story/upstream-workarounds-versioned.md
  line: 38
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "'Every row names a contract topology/cortex.yaml declares' cannot hold for the ess/Docusaurus row (AGENTS.md:216) because story 1 declares no ESS or Docusaurus contract; name its contract or exclude the row"
- file: .engineering/planning/story/upstream-workarounds-versioned.md
  line: 36
  category: acceptance
  severity: blocker
  verdict: needs-revision
  origin: introduced
  message: "'a version older than the pin' is defined only for EKR rows: the claude 2.1.289 row has no pin in the tree and the ESS row cites a range; state the pin compared per row and the handling of rows with none"
- file: .engineering/planning/story/upstream-workarounds-versioned.md
  line: 28
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "the acceptance never says the 3 rows citing EKR 0.0.30 or 0.0.31 were rechecked; setting 'checked at' to 0.0.43 passes the test without a recheck, so add what shows each was rechecked (kept, updated or removed, with the command and result)"
```
