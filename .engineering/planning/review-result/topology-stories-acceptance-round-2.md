---
format: aep.planning-md/3
id: review-result:topology-stories-acceptance-round-2
kind: review-result
status: active
title: 'Plan critic (acceptance), round 2: topology stories'
relations:
- reviews: story:topology-runtime-edges
- reviews: story:topology-hosting-needs
- reviews: story:upstream-workarounds-versioned
revision: 1
---
needs-revision

story:topology-runtime-edges — acceptance 4 joins two independent outcomes, the EKR version checked against its 7 sites and the ESS version checked against `spec/ess-inputs.yaml`, so one can pass while the other fails. Move the ESS check to its own bullet — .engineering/planning/story/topology-runtime-edges.md:86 ("The same holds for `b10x:ess/generate` against `spec/ess-inputs.yaml`.")

story:topology-hosting-needs — acceptance 1 joins the validator's exit 0 with a second outcome the validator does not check, that each provided need's edge has a `justification` naming a path, a line and a commit. Split it into two bullets — .engineering/planning/story/topology-hosting-needs.md:50

story:upstream-workarounds-versioned — acceptance 1 joins the EKR-row check with the ESS-row check ("the same for the ESS row against `spec/ess-inputs.yaml`"), two independent pins that can pass or fail separately. Give the ESS row its own bullet — .engineering/planning/story/upstream-workarounds-versioned.md:50

What I read: 3 artifacts given, 3 read in full (`aep plan artifact show` for the three stories and for `review-result:topology-stories-acceptance-round-1`). I checked the cited lines against the tree: the 7 EKR pin sites (`src/main.rs:203`, `.github/workflows/check.yml:19`, `tests/common/mod.rs:20` and `:198`, `AGENTS.md:280-285`, `website/docs/commands.md:392`, `website/docs/quickstart.md:46`), `requires: ess 0.98.0` in `spec/ess-inputs.yaml`, the 6 table rows at `AGENTS.md:207-216`, `serde_yaml_ng` at `Cargo.toml:29`, and `mod it` in `tests/main.rs`. In topospec I read `validate`'s usage (`--spec <file> [--digest] [--strict]`, exit 2 for TS002) and `docs/format.md`'s rule for `TS-QUALIFIER`.

Round 1 is fixed except for the three findings above:
- **Contracts and edges:** the 8 contract IDs and 8 edge IDs are named, and acceptance 3 tests for them.
- **Edge type:** acceptance 2 now states `uses_contract` for the renamed target.
- **Pin file:** the file and symbol are named as `src/main.rs:203`.
- **Provider criterion:** it is stated, and each file's edges are stated.
- **Contract per row:** each upstream-table row names its contract, with `claude` marked `external:claude`.
- **Pin per row:** each row names the pin it is compared to.
- **Rechecks:** the 3 older rows require a "Rechecks" entry.

What I could not establish:
- I did not run `topospec`, so exit 0, exit 2 and "no other finding" for `topology/unprovided.yaml` are not confirmed on a real file. They rest on the design doc's probe and on `validate`'s documented exit codes.
- Out of my lane: the title of `story:topology-runtime-edges` says "Claude" while its Outcome says "EKR, Connectors and ESS". That is a design or scope question.

```findings
- file: .engineering/planning/story/topology-runtime-edges.md
  line: 86
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "acceptance 4 joins two independent outcomes, the EKR version checked against its 7 sites and the ESS version checked against spec/ess-inputs.yaml (\"The same holds for b10x:ess/generate\"); move the ESS check to its own bullet"
- file: .engineering/planning/story/topology-hosting-needs.md
  line: 50
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "acceptance 1 joins the validator's exit 0 with a second outcome the validator does not check, that each provided need's edge has a justification naming a path, a line and a commit; split it into two bullets"
- file: .engineering/planning/story/upstream-workarounds-versioned.md
  line: 50
  category: acceptance
  severity: warning
  verdict: needs-revision
  origin: introduced
  message: "acceptance 1 joins the EKR-row check against src/main.rs:203 with the ESS-row check against spec/ess-inputs.yaml (\"the same for the ESS row\"), two independent pins that can pass or fail separately; give the ESS row its own bullet"
```
