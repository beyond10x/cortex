---
format: aep.planning-md/3
id: review-result:topology-stories-design-round-2
kind: review-result
status: active
title: 'Plan critic (design), round 2: topology stories'
relations:
- reviews: story:topology-runtime-edges
- reviews: story:topology-hosting-needs
- reviews: story:upstream-workarounds-versioned
revision: 1
---
approve

Round 1's one finding is closed. `story:topology-runtime-edges` now declares the ESS generator contract, `b10x:ess/generate` and its edge `b10x:cortex-uses-ess-generate` (`.engineering/planning/story/topology-runtime-edges.md:34-35`). That gives the ESS docs-generation row of `story:upstream-workarounds-versioned` a declared contract to name, and the existing `depends_on` edge covers it. `story:upstream-workarounds-versioned` now declares no contract itself ("this story declares no contract"), so it no longer edits the file `story:topology-runtime-edges` creates.

I found no cycle, no chain and no split abstraction. `story:topology-hosting-needs` and `story:upstream-workarounds-versioned` each depend only on `story:topology-runtime-edges`, so the set is one producer and two readers. Neither reader reads anything the other produces:
- `story:topology-hosting-needs` adds edges and capability declarations.
- `story:upstream-workarounds-versioned` reads only contract IDs.

Neither story is a horizontal slice. Each has its own acceptance, and each can fail `task check` on its own.

What I read: 3 stories and `review-result:topology-stories-design-round-1`, all with `aep plan artifact show`. I also ran `aep plan artifact relations`, `graph`, `validate` and `list --format json`, and read `AGENTS.md:205-222`, `src/main.rs:203` and `docs/format.md` in the topospec copy.
- **Edges:** I walked 3 `depends_on` edges and 2 `decomposes` edges. I also followed the `serves` edges to the vision and the `reviews` edges from the round-1 results. Walking outside the set found no cycle. `story:ekr-pin-0-0-43`, which the recheck acceptance leans on, is implemented.
- **Acceptance reads:** I traced 5 reads of state another story in the set produces. All 5 have an edge to `story:topology-runtime-edges`:
  - `topology/ecosystem.yaml`, read by `story:topology-hosting-needs`
  - `topology/systems/*.yaml`, read by `story:topology-hosting-needs`
  - `topology/systems/ekr.yaml`, read by `story:upstream-workarounds-versioned`
  - the contract IDs, read by `story:upstream-workarounds-versioned`
  - the ESS contract, read by `story:upstream-workarounds-versioned`
- **Validator:** `aep plan artifact validate` printed `valid`. Its only warnings are old, unrelated review-results.

What I could not establish (out of my lane, none of it sets the verdict):
- **Acceptance:** `topospec validate --spec topology/unprovided.yaml` exiting 2 with only TS002 lines depends on topospec 0.1 raising nothing else for an ecosystem with no capability declarations. `docs/format.md` states the capability-endpoint rule but not that no other finding appears. I did not run it.
- **Scope:** the file still says its TS002 check proves only cortex's own copy of the contracts until topospec composes consumer-held files. That is stated openly in the body.
- **Parallel safety:** `story:topology-runtime-edges` and `story:topology-hosting-needs` both add a module line to `tests/main.rs` and edit `topology/ecosystem.yaml` and `topology/systems/*.yaml`. The `depends_on` edge orders them, so I did not weigh in on that.

```findings
[]
```
