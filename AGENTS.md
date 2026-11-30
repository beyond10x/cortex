# AGENTS.md — cortex

Instructions for agents changing this repository. Humans start at [README.md](README.md); the
user documentation is the site under `website/`, published at <https://beyond10x.github.io/cortex/>.

## What this is

`cortex` spins up EKR knowledge brains from an instance spec. One instance is one EKR store, SQLite
or PostgreSQL as its spec names, plus the data sources that feed it on a schedule. The engine is EKR (`ekr` binary); integrations
and every secret belong to Connectors (`connectors` binary); extraction is a tool-less
`claude -p` call whose output is checked against EKR's own schema.

| path | holds |
|---|---|
| `spec/` | the ESS specification, the source of truth |
| `generated/` | everything `ess` generates from `spec/`; never edited by hand |
| `src/` | the `cortex-cli` crate: the `cortex` binary and its library |
| `tests/` | the one integration-test binary: `main.rs` declares each file of `it/` as a module (`it/conformance.rs` runs the suite of `spec/suite.json`, `it/e2e.rs` the binary end to end); `common/` is the shared end-to-end world, `fixtures/` its data |
| `crates/cortex-docs/` | generates and checks the derived files of the documentation site |
| `website/` | the Docusaurus documentation site |
| `examples/` | a complete spec file and its seed schema |
| `topology/` | the TopoSpec (`topospec/0.1`) declaration of cortex's runtime coupling to EKR, Connectors and ESS; `tests/it/topology_edges.rs` holds its contracts, edges and versions to the EKR and ESS pins, so a pin bump changes `topology/systems/ekr.yaml` or `ess.yaml` too; `topology/unprovided.yaml` holds the host needs no declared system provides (`tests/it/topology_needs.rs`) |
| `.engineering/` | the AEP planning store |
| `STATUS.md` | pass/fail against named targets, each row dated with the command it was read from |

## Serves

The objectives of the collection this repository moves, by id from `atlas/ROADMAP.md`:

- **O2 — decisions as data, with evidence.** Every fact a run adds to a brain cites evidence cortex
  minted for the document it came from, and EKR commits it only as a validated transaction.
- **O5 — the generic agent platform.** A data source configured as a Connectors connection becomes
  a brain on a schedule, which agents read through `ekr mcp`.

A change here that moves none of these is a question for the operator, not a task.

## Commands

| command | does |
|---|---|
| `task check` | the gate: spec validity, generated-code drift, spec compatibility, fmt, clippy (`-D warnings`), every test, documentation drift |
| `task generate` | regenerate `generated/`, `spec/suite.json` and the derived site files from `spec/` |
| `task drift` | fail when `generated/` or `spec/suite.json` differ from what `spec/` generates |
| `task compat` | fail when `spec/` changes in a breaking or unknown way against `spec/` at the newest release tag and `spec/compat-ack.json` does not acknowledge the change |
| `task docs-generate` | regenerate the derived site files (`cortex-docs generate`) |
| `task docs-check` | fail when a derived site file is missing, stale or edited by hand |
| `task website` | build the site (`npm ci`, `npm run build` in `website/`), as CI does |
| `task build` | release build |
| `task test` | every test of the workspace with cargo-nextest, after `task test-build` builds the test binaries: a test over 60 s is killed and fails, and the step prints its wall time and its ten slowest tests; the default `TEST_BUDGET=enforce` also ends the run at 120 s and fails it (`TEST_BUDGET=report` only prints the over-budget line) |
| `aep plan artifact validate` | validate the planning store |

## The specification comes first

`spec/` is an ESS specification (`ess/33`, pinned to ESS 0.98.0 in `spec/ess-inputs.yaml` and
`.github/workflows/check.yml`). It is the source of truth for every noun, command, outcome, error
and event.

- Change `spec/`, then run `task generate`. Never edit anything under `generated/` or
  `spec/suite.json` by hand; `task drift` fails when they differ from what `spec/` generates.
- `task compat` compares `spec/` with `spec/` at the newest release tag (`git describe --tags
  --abbrev=0 --match 'v[0-9]*'`, so CI checks out with `fetch-depth: 0`) through
  `ess verify diff --fail-on breaking-or-unknown`, and fails on a breaking or unknown change
  that `spec/compat-ack.json` does not acknowledge. Review each such change, add its id to
  `compat-ack.json` and its reason as a row of `spec/compat-ack.md` (`tests/it/compat_ack.rs` holds
  the two files to each other). The acknowledgements are bound to the spec digests of both sides,
  so every change to `spec/` also rewrites `after` in `compat-ack.json`; a stale file is refused,
  and the refusal names the digest it compared. Never acknowledge a change you have not reviewed
  to make the gate pass.
- When the pinned `ess` refuses `spec/` at the release tag (ESS 0.93.0 refused the command tree of
  v0.8.0: a group named like a first-level command), `spec/compat-base-<tag>.patch` brings that
  side to the form the pinned `ess` reads, and `task compat` applies it before the comparison. It
  changes the form only, never a contract, so the delta is the one a reader of the tag meets. No
  such file exists while the pinned `ess` reads the tag's `spec/` as it is.
- Exit statuses of `task compat`: `ess verify diff` exits 0 when the gate passes, 4 on an
  unacknowledged change (each named on a `fails --fail-on` line) and 1 when it refuses the
  acknowledgements file (stale digests, an id the delta does not hold, an id twice). `task compat`
  reports both failures as 201 (`task: Failed to run task "compat": exit status <n>`); run
  `task -x compat` to get ess's own status. Branch on that status, or on the `fails --fail-on`
  and `refused:` lines it prints: 4 means review and acknowledge, 1 means rewrite the file's
  digests.
- **Reset the acknowledgements after each release.** Once the tag `v<version>` is pushed, the next
  change to `main` sets `before` and `after` in `spec/compat-ack.json` to `.before.spec_digest`
  and `.after.spec_digest` of `ess verify diff --from <spec at the tag> --to spec --format json`,
  empties `acknowledged`, and
  empties the table of `spec/compat-ack.md`, and deletes `spec/compat-base-<old tag>.patch`.
  Until then `task compat` refuses the old file (ess exit 1, `task` exit 201).
- `generated/cortex-model` (`ess generate synthesize --target rust --layout crate`) holds the
  model types and the command behaviours. Two behaviours are obligations the code implements:
  `RunSource` and `RecordFailure` (`generated/cortex-model/PLAN.md`).
- `generated/spec-types` (`ess generate types`) holds the serde types the spec file is read with.
- `src/model_map.rs` maps the serde types onto the model types. The compiler checks it field by
  field; keep it a mapping and nothing else.
- The command line is clap derive (`src/main.rs`). `ess generate synthesize --target clap` is not
  used: it emits the builder API (`clap::ArgMatches`).
- Every `UNMAPPED:` marker in `spec/domains/instance.yaml` is a rule the specification cannot
  state; the Rust tests hold it instead. Do not delete a marker without the construct that
  replaces it.

## Documentation site

The site follows the independent project-site pattern of the sibling repositories canon and loom:
Docusaurus with `@beyond10x/docs-system` (pinned by commit in `website/package.json`), built in
this repository and published by the organisation's reusable workflow.

- **Generated, never hand-edited:** `website/docs/reference/ess/` (from `ess generate --kind docs`),
  `website/data/ess/` (domain graphs from `ess specify compile`) and `website/static/schemas/`
  (the spec file's JSON Schema from `ess generate --kind schema`). `task docs-check`, part of
  `task check`, fails when they drift.
- **Hand-written:** every other page under `website/docs/`, the landing page `website/product.json`
  and the status record `website/data/status.json`. Every claim on them must be checkable against
  the code, `spec/`, `examples/` or the planning store. When a change alters behaviour a page
  describes, update the page in the same change. `shipped` in `status.json` means code on `main`;
  `planned` means a story in `.engineering/`.
- **Admonitions** carry their title in brackets (`:::note[Title]`); `cortex-docs` refuses a raw
  title.
- **Publication:** `.github/workflows/pages.yml` ("Documentation validation") builds the site on
  every pull request and push, and on a push to `main` binds it to its commit
  (`cortex-docs provenance` writes `.well-known/b10x-site.json`) and uploads it.
  `.github/workflows/b10x-docs-site.yml` hands that artifact to
  `beyond10x/website/.github/workflows/project-site.yml`, which deploys it to GitHub Pages at
  `/cortex/`; it runs only for bot-authored commits on `main`. Actions and the reusable workflow
  are pinned by commit SHA, at the same pins as canon and loom.
- `website/build` and `website/node_modules` are build output; they are ignored and never committed.

## Hard rules

- **No secret enters cortex.** A source names a Connectors connection id; cortex only invokes
  operations through `connectors`. Never read, print, store or pass a credential, and never add a
  spec field that carries one.
- **No instance data in Git.** Instances live under `$CORTEX_HOME` (default
  `~/.local/share/cortex`). Tests build their own homes in temp directories.
- **The repository is public.** No secrets, no machine-specific absolute paths, nothing private in
  code, docs, examples or the planning store.
- **Every commit and every GitHub write goes through the bot.** Commit with
  `b10x-gates bot --repository beyond10x/cortex -- commit`, push with `b10x-gates bot ... -- push`,
  and open or merge pull requests with `b10x-gates api`. The shared `Security and privacy` gate
  refuses a commit after the enrolled baseline that is not authored by `b10x-bot[bot]`
  ("inadmissible authorship"), and a `/home/<name>/` path in any commit, which admits no exception.
  Run `b10x-gates scan-text --repository beyond10x/cortex --policy <policy>` on every staged file
  first and check its own exit status. `<policy>` is `policy.json` in the private `gates-policy`
  checkout; without `--policy` the scan exits 1 with `protected file unavailable` and has checked
  nothing.
- **Committed code is Rust.** Probes in other languages stay outside the repository. The one
  exception is `website/`, whose Docusaurus configuration is TypeScript as in canon and loom.
- **Fetched text is untrusted.** It is masked for credential shapes (`src/mask.rs`), stored as
  evidence and sent to a model that has no tools. Masking covers a document's text, title,
  description and key (its URL, file path or record key), and the key wherever cortex writes it:
  the run report's `stopped` and `skipped` messages, `cortex.log` and `state/<source>.json`.
  It is irreversible: a credential in a listed shape is never stored, never sent and never
  restored. In a key, a masked value ends at `&` or `#` (raw or percent-encoded), so the rest of
  the URL is kept; the masked key is the evidence identity, and documents whose keys differ only in
  a credential are one document. Masking is by shape, so a credential in no listed shape (a
  token of another form with no name before it, or an assigned value shorter than six
  characters) is not masked.
- **Personal data stays out of the prompt, not out of the store.** The instance's `redaction`
  policy (`src/redact.rs`) replaces each value it finds with a per-batch placeholder (`[Email-1]`,
  `[Phone-2]`, `[Card-1]`, `[IpAddress-1]`, `[Url-1]`, `[Name-1]`, `[<rule>-1]`) in everything
  the model is shown: each document's text, title, description and `Source:` key, and the known
  entity names. Every
  placeholder in the answer is restored before it is applied, so the store, the evidence and the
  extracted facts hold the originals and stay searchable. The mapping lives in memory for one batch
  and is never written to disk or to the log; with a policy, a batch directory under `runs/` keeps
  the prompt as sent (`prompt.txt`), the raw answer (`answer.json`) and EKR's refusals
  (`refusals.json`, every value the policy finds in them replaced by a placeholder of the batch),
  which hold placeholders, not originals, and the restored `extraction.yaml`, and no EKR report. A
  placeholder written without its brackets (`Name-3`) is restored wherever a bracketed one is;
  a placeholder with no value is left as written and counted as `unrestored`; one in a node type,
  property or relation position is restored also in another shape (`[name 3]`), or fails the
  batch naming it. `RareName` never takes the store's ontology names (`Batch::keep_names`): the
  model writes back the type names it is shown, and a replaced one made EKR refuse every entity
  (`extraction-type-undeclared`). Nor does it take the store's names and aliases of the node
  types `keep_store_types` lists, read once per run before anything is applied
  (`known::Lookup::names_of_types`); a node of any other type, a `Person` among them, stays
  hidden when rare, which `tests/it/redaction_gate.rs` holds. Limits: detection is by pattern (the classes `Url`, `Email`, `Phone`,
  `IpAddress`, `PaymentCard` and `RareName`, the `known_names` list, and the policy's regex
  `rules`), so four-part version numbers and long digit ids that look like an IP address or a card
  are hidden from the model too (and restored); a person's name is found only when listed in
  `known_names` or rare in the batch (`rare_limit`); the instance's own description and
  instructions are sent as written; and a spec without a `redaction` policy sends text unchanged.
  Rarity counts only the batch's document texts outside what another class hides (for a record
  read from a file, its own text only, not its thread context, key or title); known entity
  names do not count. Known names match in any case and either Unicode normal form.
  `Credential` is irreversible (`[masked:<shape>]`, also in the stored key). `refuse_if_left`:
  every batch is checked as the model would be shown it before the first model call, and a class
  still detected then fails the run with nothing sent or stored; each batch is checked again just
  before it is sent (the known entity names grow), and a class found then stops the run before
  that batch, with the batches before it applied. A question that still holds a `refuse_if_left`
  class after redaction is refused (the ask service: `bad-request`, 400; an eval case: recorded as
  failed), and a withheld tool result leaves none of its values in the mapping.
- **A rule with a `replacement` is irreversible, like a credential.** A `rules` entry with a
  non-empty `replacement` replaces its matches by that text in a document's text, title and
  description before the document is stored (`Redactor::scrub`), and in its URL before the model
  is shown it; nothing is ever restored to them. The URL is stored as it is, as for credentials.
  A rule with `replacement: ""` is a reversible `[<rule>-N]` placeholder.
- **The model never issues evidence.** cortex mints every evidence id and payload; a fact citing
  an id cortex did not issue for that batch is refused.
- **The model call is isolated.** `claude -p` runs with `ANTHROPIC_API_KEY` removed from its
  environment (the key otherwise overrides the OAuth sign-in), `--setting-sources ""`,
  `--strict-mcp-config`, `--disable-slash-commands` and `--tools ""`, in an empty directory.
  Measured on 2026-10-05: 423 input tokens with these flags against 10,837 with the user's
  setting sources, which carry the user's global instructions. Keep the flags.
  The one call given a tool is the eval `mcp` runner's (`Model::ask_with_mcp`): the same flags plus
  `--mcp-config` naming `ekr mcp` as its only server and `--allowedTools mcp__ekr`. Under a
  `redaction` policy that server is `src/ask/proxy.rs` instead, a redacting MCP server over HTTP
  on `127.0.0.1` in front of `ekr mcp`, so the model reads the store only redacted, as the ask
  service's tool loop does.

## Upstream facts the code works around

| fact | where | effect here |
|---|---|---|
| EKR's ESS spec models `ExtractedFact` as a `kind`-tagged union, its YAML reader wants `!Property` tags, and `ekr schema` writes `"!Property"` keys | EKR 0.0.30 `systems/ekr/domains/integrate.yaml:203`, `ekr schema ekr.extraction-document/1` | the model answers in `ekr schema`'s form; `src/extract.rs` turns `"!X"` keys into YAML tags |
| `ekr apply-extraction` takes an evidence payload of at most 16,384 bytes: it reads the payload as a YAML sequence of one element per byte and rejects every fact citing a longer one (`transaction document limit: sequence_elements (at most 16384)`) | EKR 0.0.30 `ekr` help on `payload`; measured on 2026-10-06 (`tests/evidence_bound.rs`: 16,384 bytes apply) | `src/evidence.rs` cuts each payload at a character boundary to `PAYLOAD_MAX_BYTES`, and a run cuts the text it shows the model to what the payload holds. The cut keeps whole characters, not grapheme clusters (a letter can lose a following combining mark); the model text is cut at the same byte, so a citation still matches its evidence. A structured record's evidence leads with its mapped values; a record whose mapped values alone exceed the bound is skipped |
| `ekr session` serves `ontology`, `snapshot`, `schema`, `head`, `mint`, `propose`, `validate`, `commit` and `quality`, one request per line, and refuses `apply-extraction` and the `ekr stage` verbs (`session-verb-refused`) | EKR 0.0.43 `docs/cli.md`, `ekr session` | a run holds one session for its reads and runs `ekr apply-extraction` as a process of its own (`src/ekr.rs` `Session::apply`) |
| Claude's `--json-schema` refuses a schema that names draft 2020-12 in `$schema` | `claude` 2.1.289 | the `$schema` key is removed before the call |
| A schema transaction cites no evidence: EKR holds `transaction.evidence` to the evidence its assertions cite, and a schema change travels alone, so a non-empty set is `evidence-set-mismatch` | EKR 0.0.31 `docs/cli.md` ("Evolve the schema"); measured on 2026-10-06 | `cortex schema` records each change's facts and evidence in `schema/<stamp>/proposals.jsonl` beside its transaction |
| `ess generate --kind docs` titles the domain page with the domain's display name (`Instances`), which equals a view's name, and Docusaurus then moves that view's anchor | ESS 0.59.0 through 0.98.0 (`generated/docs/docs/domains/cortex-instance.md` heads `# Instances` and holds the view heading `Instances`), `spec/domains/instance.yaml` `naming.display` | `cortex-docs` drops the page's level-one heading; the front-matter title heads the page |

## Build and verify

- `task check` is the gate (see [Commands](#commands)); `STATUS.md` records its last result.
- Format with `cargo fmt -p cortex-cli -p cortex-docs`. `cargo fmt --all` also rewrites the
  generated crates, which are path dependencies, and `task drift` then fails.
- `tests/it/conformance.rs` runs every scenario of `spec/suite.json` (148) in process and reads
  each spec document a create, adopt or update step supplies through the command line's loader
  (a refused one fails its scenario); `tests/it/e2e.rs` drives the binary end to end; the clap ⇔ spec test in `src/main.rs` holds the command line to
  the commands, inputs and views `spec/` puts on it.
- **One integration-test binary.** Every integration test is a module of `tests/main.rs`, in
  `tests/it/<name>.rs`. A new test file goes to `tests/it/`, gets a `mod <name>;` line in the
  `mod it` block of `tests/main.rs` (in the order `cargo fmt` keeps), and reaches the shared
  world with `use crate::common;` or `use crate::common::{World, ...};`, never `mod common;`.
  `tests/it/layout.rs` fails on a `.rs` file beside `tests/main.rs` (it would be a binary of its
  own) and on a file under `tests/it/` without its `mod` line (it would never run). Run one file
  with `cargo nextest run --test main it::<name>::`. A path `tests/<name>.rs` in `spec/`, the
  CHANGELOG or a comment written before this layout means `tests/it/<name>.rs`.
- **Test budget.** `task test` runs `cargo nextest run` (cargo-nextest 0.9.143, the version CI
  installs; `.config/nextest.toml` requires it): each test runs in its own process, a test over
  60 s is killed and fails (`slow-timeout`), and the task prints the run's wall time and its ten
  slowest tests from nextest's JUnit report (`target/nextest/<profile>/junit.xml` in the tree).
  The 120 s step budget is a switch, `TEST_BUDGET` in `Taskfile.yml`: `enforce` runs the nextest
  profile `budget` (`global-timeout = "120s"`) and fails the step over 120 s, and is the default;
  `report` prints an over-budget line and passes. The step is held to 90 s: over that it prints a
  `warning:` line, keeping 30 s of the budget free. Building the test binaries is
  `task test-build` and outside the 120 s. `priority` in `.config/nextest.toml` starts the long
  tests first, so none of them starts late and draws out the end of the run; a test that waits
  seconds by design (a drain time, a lock wait, a default pause) belongs in that list. A test
  waits on an event (a file, a record, a process gone), never a fixed sleep after the fact. An expensive product (a synthesis, a build, a server)
  is made once, never per test: under nextest a `OnceLock` is per test. The PostgreSQL tests share
  one server per run (`tests/common/pg.rs`): the first test that asks for a database starts it in a
  container under a lock in `<target>/tmp/cortex-test-postgres-v1/`, every later test finds it
  there and takes a database of its own whose role names end in the database's id; the server
  ends itself after 15 minutes, and `task test` prints how many servers the step started. No
  PostgreSQL test waits on that start: `task test` pulls the image while the test binaries build
  (`task test-postgres-image`), `it::postgres_server::the_shared_server_answers` is the first test
  nextest starts and starts the server, and the PostgreSQL tests start after the long tests. Time a
  new test; one over 5 s is named with its time in the change's report.
- Test builds carry no debug info: `.cargo/config.toml` sets `debug = false` for the `dev` and
  `test` profiles (a cargo config file wins over the manifest and over a user-wide
  `line-tables-only`). `readelf -S` on the test binary shows no `.debug_*` section. The same
  file builds every dependency at `opt-level = 2` (cortex-cli itself stays at 0): the masking and
  HTTP tests spend their time in regex and hyper. `task test` runs 12 tests at once
  (`TEST_THREADS`): on the forge's 4 CPUs the step is bound by CPU, about 9 in 10 of it busy at
  8 threads, and 12 threads took 93 s where 8 took 98 s on one runner (16 took 92 s). Most of
  that CPU is the kernel starting processes (`ekr`, `cortex`, the `/bin/sh` stand-ins and the
  tools they run): a stand-in that runs one process fewer per call saves CPU in every test that
  calls it. CI's `task check` step puts `TMPDIR`, where the test worlds and their SQLite stores
  live, on a tmpfs, as `/tmp` is on most developer hosts: on the runner's disk the same step ran
  91 s and 84 s against 74 s on tmpfs.
- `rust-toolchain.toml` pins rustc (1.99.0, with rustfmt and clippy) for the local gate and every
  workflow; each workflow installs it with `rustup toolchain install`. Change the pin there only.
- **Planning-only pull requests skip the build.** `.github/workflows/check.yml` keeps its required
  job `task check`, and runs `.github/scripts/scope.sh` over the paths the pull request changes:
  when every path is `.engineering/**` or a `*.md` outside `website/`, `spec/`, `generated/`,
  `src/`, `crates/`, `tests/` and `examples/`, it validates the planning store and skips the
  toolchain, the build and `task check`. `tests/it/ci_scope.rs` holds both sides of that list;
  change the two together.
- Build into this tree's own `target/` (leave `CARGO_TARGET_DIR` unset), and end each tree with
  `worktree finish --discard-cache --archive <tree>`, so its build cache goes with it. Check
  `df -h /` first; do not start a build with less than 10 GB free. Before a test run counts as
  evidence for a tree, check that the test names it printed exist there (`cargo test -- --list`).
- The end-to-end tests run a real `ekr` (`CORTEX_TEST_EKR`, default the binary of the EKR pin under
  `~/.cache/cortex/bin/<pin>/bin/ekr`, where `cortex setup` puts it; `<pin>` is the default of
  `cortex setup --ekr-version`, `src/main.rs`, and the version of `b10x:ekr/cli` in
  `topology/systems/ekr.yaml`) with stand-in
  `connectors`, `claude` and `systemctl`. A missing `ekr` fails them; it never skips them. When that file is missing, build
  `ekr` as CI does into the tree,
  `cargo install --locked --git https://github.com/beyond10x/epistemic-knowledge-runtime --tag <pin> --bin ekr --root target/ekr-<pin> ekr`,
  and set `CORTEX_TEST_EKR` to the absolute path of `target/ekr-<pin>/bin/ekr`.
- After a site change, `task website` must build; it fails on a broken link or anchor.

## Cutting a release

A release is the tag `v<version>`, where `<version>` is `version` in `Cargo.toml`, and a GitHub
Release on that tag. `.github/workflows/release.yml` runs when the Release is published: it reads
the version from `Cargo.toml` and fails before uploading anything when the tag is not
`v<version>`, runs `cargo build --release --locked`, checks that the binary prints
`cortex <version>`, and attaches `cortex-<version>-x86_64-unknown-linux-gnu.tar.gz` (the `cortex`
binary, `LICENSE`, `README.md`) and `SHA256SUMS` to the Release. Only its upload job holds
`contents: write`. A tag push alone starts no release build. A manual run (`workflow_dispatch`)
builds the same two files as a workflow artifact and attaches nothing. Repackaging the same binary
gives the same tarball: entries sorted, dated at the commit time, owned by 0/0, setuid and setgid
bits cleared, and gzip without a name or time. An independent rebuild does not: the binary embeds
the build host's Cargo registry paths.

- The upload job refuses a prerelease before uploading anything; publish a full release.
- The upload job refuses a tag whose commit is not on `origin/main` before uploading anything; tag
  only a commit merged to `main`.

1. On a `release/<version>` branch from current `origin/main`: set `version` in `Cargo.toml` and
   let a build update the `cortex-cli` entry in `Cargo.lock` (`--locked` refuses a lock file that
   disagrees). In `CHANGELOG.md`, turn `## Unreleased` into `## <version> — <YYYY-MM-DD>` and put
   a new, empty `## Unreleased` above it. Set the version in the install commands of `README.md`
   and `website/docs/quickstart.md` (`version=`) to `<version>`.
2. `task check`, exit 0.
3. Commit and push through the bot (`b10x-gates bot --repository beyond10x/cortex -- commit`,
   `... -- push`), open the pull request with `b10x-gates api`, and merge it once `Check` and the
   shared gates are green.
4. Tag the merge commit on `origin/main` through the bot:
   `b10x-gates bot --repository beyond10x/cortex -- tag -a v<version> <commit> -m "cortex <version>"`
   and `b10x-gates bot --repository beyond10x/cortex -- push origin v<version>`.
5. Write the version's `CHANGELOG.md` section to a notes file outside the checkout and publish the
   Release page through the bot:
   `b10x-gates gh --repository beyond10x/cortex -- release create v<version> --verify-tag --title "cortex <version>" --notes-file <file>`.
   Publishing it starts the `Release` workflow.
6. Verify, and report the release only when every line holds:
   - the `Release` run for the tag succeeded (`gh run list --repo beyond10x/cortex --workflow release.yml`);
   - the Release carries exactly the tarball and `SHA256SUMS`
     (`gh release view v<version> --repo beyond10x/cortex --json assets,author`), and its author
     is `b10x-bot[bot]`;
   - the checksum: `gh release download v<version> --repo beyond10x/cortex --dir <dir>`, then
     `sha256sum --check --strict SHA256SUMS` in `<dir>`, and the unpacked `cortex --version`
     prints `cortex <version>`;
   - the tagger: `git for-each-ref refs/tags/v<version> --format='%(objecttype) %(taggername)'`
     prints `tag b10x-bot[bot]`;
   - the author: `git log -1 --format='%an' 'v<version>^{commit}'` prints `b10x-bot[bot]`.
7. Reset `spec/compat-ack.json` and `spec/compat-ack.md` against the new tag in the next change
   to `main` ([The specification comes first](#the-specification-comes-first)).

The workflow never overwrites an asset (`gh release upload` without `--clobber`). After a partial
upload, delete the stray asset through the bot
(`b10x-gates gh --repository beyond10x/cortex -- release delete-asset v<version> <asset>`) and
re-run the workflow.
