---
format: aep.planning-md/3
id: epic:weft-hosted-cortex
kind: epic
status: draft
title: cortex runs as a hosted, managed service of weft
summary: weft places, provisions, schedules, watches and removes cortex instances; filed only.
relations:
- serves: vision:self-updating-instances
- informed_by: epic:periodic-collection-reconcile
revision: 3
---
## Outcome

cortex runs as a hosted, managed service that weft places and operates. An operator asks weft for a
knowledge instance from one cortex instance spec; weft provisions what the spec needs, starts the
instance, runs its sources on weft's schedule, shows whether it is healthy, and removes it again.
Nothing about an instance depends on a desktop session or on systemd user units of one account.

Filed only. Nothing is built under this epic until it is decomposed and its stories are approved.

## Why

The owner, 2026-11-30 09:24 CET: "cortex shall become a hosted/managed service of weft <- only file
this for now (if not done already)". Neither planning store mentioned the other before this draft.

## What cortex is today (main at f01fd550b, release 0.9.1)

| fact | source |
|---|---|
| One instance is one directory under `$CORTEX_HOME` (default `~/.local/share/cortex`) plus one EKR store: a SQLite file in that directory or a PostgreSQL database through EKR's provider, as the spec's `store` names | `AGENTS.md` "What this is", `src/home.rs`, `src/instance.rs` |
| The directory holds `state/<source>.json`, `registry.json`, the lock, `runs/`, `snapshots/`, `cortex.log`, and with `monitoring.metrics` a `metrics.prom` | `website/docs/operating.md:44`, `AGENTS.md` hard rules |
| Each source runs from a systemd user timer and a oneshot service, `cortex --home <home> run <instance>/<source> --record-failure`; each instance has a viewer unit running `ekr view` at `serve.view_port` | `src/schedule.rs:1`, `:640`, `:730`; `website/docs/operating.md:68-75` |
| `cortex ask serve` serves `POST /ask` at the spec's `ask.listen`; cortex installs no unit for it | `website/docs/operating.md:75-78` |
| cortex spawns `ekr` (pinned 0.0.43), `connectors` and `claude` as processes; no secret enters cortex, a source names a Connectors connection id | `src/ekr.rs:72`, `src/main.rs:34`, `:39`; `AGENTS.md` hard rules |
| `cortex run --no-wait` answers `busy` (exit 9) so an external scheduler can skip a collection | `src/main.rs` `Run` docs |
| A failed or skipped run shows as the source's status, a metric and an optional hook call | `story:run-failures-observable` (implemented) |
| A release is one x86-64 Linux tarball; no container image | `story:container-image` (draft) |

## What weft places

- One weft service per cortex instance (weft's answer 2), holding the `cortex` binary of one
  release and the `ekr` binary that release pins.
- The instance's home on its own volume: checkpoints, registry, lock, runs, snapshots, log and
  metrics (`story:checkpoints-volume-contract`).
- The EKR store: inside the home for `sqlite`; a PostgreSQL database weft provisions for
  `postgres`.
- One scheduled job per source, run on weft's schedule in place of the systemd user timer, through
  the one-shot runner whose exit statuses say why it did not run (`story:scheduler-one-shot-run`).
- Optional long-running processes per instance: the viewer (`ekr view`) and the ask service.

## What it needs from its host

- Credentials only through Connectors' custody, never in cortex, its spec, its image or its home
  (`story:headless-connectors-credentials`); the PostgreSQL role's password reaches cortex as it
  does today, through `connectors connections launch`.
- A model route with no interactive sign-in: the model gateway the spec names
  (`story:model-through-gateway`, implemented) or the unattended credential path
  (`story:unattended-model-credential-design`). Spend on it is the operator's decision.
- Egress to the Connectors providers each source reads, to the model or its gateway, and to
  PostgreSQL; nothing else. The model call keeps its isolation flags (`AGENTS.md` hard rules).
- A persistent volume for the home, sized for snapshots (an adopt copy needs the store's size plus
  64 MiB, `src/main.rs` `Adopt` docs).

## How weft sees it healthy

- Per source: the last outcome and its reason from the source status, `cortex sources` (`last_outcome`, `last_run_at`, `last_reason`, `website/docs/operating.md:646`).
- Per run: the counters in `metrics.prom` (Prometheus text format), read from the home volume or
  exported by weft.
- On a failure or a disabled source: the run hook, pointed at weft's own endpoint.
- The exit status of each scheduled run: 0 done, 9 busy, and the statuses
  `story:scheduler-one-shot-run` specifies.
- The viewer and the ask service: a listening port at the address the spec names.

## How an instance is added or removed

- Added: weft takes an instance spec, provisions its needs (store, connections, model route,
  volume), runs `cortex create <spec> --no-units` (no systemd units) against the volume, then
  schedules each enabled source.
- Changed: `cortex update` against the same home; weft reschedules sources whose schedule changed.
- Removed: `cortex remove` stops nothing on weft's side today and keeps the directory and the store
  (`src/main.rs` `Remove` docs); weft unschedules the sources, stops the long-running processes,
  and deletes the home and the store only after an explicit approval, as a data deletion (weft's
  answer).

## weft's side

Asked on 2026-11-30, the weft maintainers answered:

1. weft files the matching draft `epic:hosted-cortex` in its own planning store (plan commit
   `1af79e4f`, branch `plan/image-ingest`, not merged at the time of the answer). File only,
   nothing built.
2. The placement unit is one weft service per cortex instance, with its home on its own volume;
   each source runs on weft's schedule instead of a systemd user timer.
3. weft's `epic:managed-needs` provisions PostgreSQL when the instance spec names it, the
   Connectors credential custody, and the model through the model gateway; `epic:hosted-cortex`
   depends on it.
4. weft states that its catalog already seeds the engine cortex 0.9.1 under the offering
   `knowledge` (category ai), and that its container runtime epic matters only if cortex ships as
   an image.

## Relation to existing work

The drafts of `epic:periodic-collection-reconcile` that a hosted cortex needs: `container-image`,
`scheduler-one-shot-run`, `headless-connectors-credentials`, `checkpoints-volume-contract`,
`unattended-model-credential-design`. This epic does not duplicate them; its decomposition decides
which of them it takes over and what weft-specific work remains (the placement description cortex
publishes, health read by weft, add and remove through weft).

TopoSpec ideas that serve this epic are ranked in `docs/design/topospec-for-cortex.md`.

## Not in this epic

Building anything before decomposition; changing weft's repository; choosing or paying for a model
credential; a multi-tenant cortex serving several instances from one process.

## Needs no declared system provides

`topology/` declares five host needs of a placed cortex, each a `requires_capability` edge:
credential custody, a model route, a PostgreSQL store (only for a `postgres` store), a home volume
and egress (the bullets of "What it needs from its host" name four of them; the PostgreSQL store is
the database a `postgres` spec needs). One has a provider declared under `topology/`:
`b10x:connectors/credential-custody` (Connectors, `topology/ecosystem.yaml`). The four below have
none; each is an edge in `topology/unprovided.yaml`, and they are the input for weft's
`epic:managed-needs` (`story:topology-hosting-needs`).

- `b10x:host/model-route`
- `b10x:host/postgres-store`
- `b10x:host/home-volume`
- `b10x:host/egress`

This list is a copy for readers; `topology/unprovided.yaml` is the source, held by
`tests/it/topology_needs.rs`.
