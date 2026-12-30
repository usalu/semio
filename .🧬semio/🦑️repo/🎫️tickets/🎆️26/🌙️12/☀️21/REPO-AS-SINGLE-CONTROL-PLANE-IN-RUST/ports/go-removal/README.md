# 🐹️ Go removal: prepared steps

Status 22.12.2026: **nothing deleted, nothing applied, nothing compiled.** M = `🧰️framework/🛍️products/🦑️repo/🔨️modules`. Repeat the searches before each step: the tree moves.

Each step needs the coordinator's check of its file list first.

## Step 0: dead references

| What | Where | Evidence |
|---|---|---|
| dependabot entry for `M/💻️client/🔌️mcp` | `.github/dependabot.yml`, `gomod` block | the folder has no `go.mod` (checked every entry of the block; this is the only one) |
| two ignore rules for `…/🎛️coordinator/⚡️implementations/🐹️go/server{,.exe}` | `.gitignore:58-59` and `🧪️tests/🧱️checked-in-asset-contracts/🟦️.ts:50-51` | the folder does not exist; remove rules and assertions together |
| "the launcher built from the checkout with the pinned Go" | `.github/actions/repo-launcher/action.yml:4-6` | the installer builds the Rust seed (`🚀️launcher/📥️install/🟨️.mjs`, `bootstrapSeedArgumentsV1`) |
| header comment naming Go for the launcher build | `🚀️launcher/📥️install` callers: `M/🔩️native/🥾️bootstrap/🔵️.ps1:5` | read the PowerShell launcher path on Windows before rewording; not checked |
| verb `repo benchmark` | see below | all five work folders (`js/compose`, `py/compose`, `go/compose`, `net`, `rs/compose`) are absent: every run does nothing |

**Decision on `benchmark`: remove it.** `repo bench list|run|compare` already exists and measures this repository. No new benchmark is written.

Remove: `benchmark` in `M/⌨️cli/🧭️repo-cli/🚦️verbs/📊️code-metric-verbs/🦀️.rs` (and its word in the header), the re-export in `🚦️verbs/🦀️.rs:36`, `🌳️command-tree/🦀️.rs:178`, `🌳️command-tree/root.json:133`, its rows in `⌨️cli/🧪️tests/🧫️fixtures/{📖️usage-text/📖️usage-goldens.json,🚪️entrypoint/language-flag.json}`.

That leaves `M/📊️metrics/⏱️benchmark` (`parse_benchmark_output`, `benchmark_csv`, `summarize_benchmarks`) with no caller outside its own tests. Delete it with the verb: module, `pub use` in `📊️metrics/🦀️.rs:58`, case `🧪️tests/📈️benchmark-summary`, its rows in `🧪️tests/🔬️unit`, `🧬️schema/🔣️.json`, `🔮️oracles/🔣️.json` and `README.md`. The Go twin goes with `metrics`; the case has a Go and a Rust adapter and no TypeScript one; its Go adapter goes now, the Go unit tests stay until then.

## Step 1: coordinator Go and the committed binary

- Delete: `step1-delete.txt`, 46 files (39 `.go`, 9,787 lines; 3 `go.mod`; `project.json`; 2 scripts; the 9.5 MB arm64 binary `server`, tracked in git).
- Edit: `step1-references.txt`, 36 lines in 18 files. `bun.lock` files name only the TypeScript package and stay. The two `.go` files in it (`🏠️workspace` unit test, `client` compose-policy test) mention the folder in Go code that stays for now: check they do not read it before deleting.
- `go.work` lines 23-24; `.github/dependabot.yml` lines 60-61; `📋️build-owners.json` entry `@semio-tech/repo-coordinator-go`.
- Prose: `🖥️server/README.md:10`, `🎛️coordinator/README.md` ("Shipped twice"), the "both implementations" wording of the four features. `AGENTS.md` is not edited.
- Licences: no licence file is in scope. No runtime dependency leaves with it besides the in-repo modules.
- Root module `M/🖥️server/🎛️coordinator/go.mod` (`repo/server`) is not even in `go.work`.
- After this step the Go module `framework/filesystem/durability` has no importer. It belongs to the framework product: decide separately.

### The four shared cases

| Case | Rust adapter | TypeScript adapter |
|---|---|---|
| `✉️canonical-envelope-checksum` | yes | yes (and a Node crypto oracle) |
| `🌐️http-route-contract` | yes | **no** (`@no-oracle`) |
| `💥️filesystem-fault-recovery` | yes | **no** (`@no-oracle`) |
| `📜️append-replay-roundtrip` | yes | **no** (`@no-oracle`) |

So the proof asked for ("run in Rust and TypeScript") does not exist for three of them: removing Go leaves them with Rust alone. None of the four was run here.

### Coverage that leaves with the Go tests

Seven folders are Go only, with no Rust or TypeScript counterpart: `⛔️g3-cancellation-bounds`, `🗂️g3-filesystem`, `🗄️g3-event-store`, `🛟️g3-recovery`, `🧠️g3-repository-projection`, `🧯️g3-hostile-source`, `🧬️schema-contract` (27 test functions). The Rust unit tests have four.

Behaviour, not only tests: the Go server has cancellation and progress for projections (70 lines each), the Rust server has **none** (0 mentions of `cancel` or `progress`). CLAUDE.md asks for both. Decide before deleting: add them to Rust, or accept the loss.

## Step 3: launcher version and launcher cases

The Go launcher is not built by the installer any more (step 0). The version is declared twice today (`const Version` in Go, `const VERSION` in Rust).

`version.py` moves it to `🔖️current/🔣️.json` (`launcherVersion`), makes TypeScript and Rust read it and rewrites the two tests. `--check` runs; 6 files. Run it in the same wave that deletes the Go launcher, because Go cannot embed a file outside its module. Not compiled, TypeScript not run.

### Cases only Go has

**Not ported yet.** What was checked: names and signatures, not behaviour.

| Case | scenarios | Rust counterpart | state for a port |
|---|---:|---|---|
| `🔖️version-contract` | 1 | `🔖️version` `show_fast_version` | Rust unit tests already load its `flags.json` and `🔣️.json` |
| `🧭️root-contract` | 5 | `paired_root`, `required_root`, `start_directory` | 3 scenarios have a public API (`start_directory` cannot inject the working directory); final path and prefix are private in the seed |
| `🗣️language-contract` | 5 | `language()` | returns the language or a text; the case also compares source and refusal kind: needs a seam |
| `🗂️registry-contract` | 1 | `registry`, `runtime_location`, `runtime_stores` | `🔖️version/🧪️tests/stores.json` covers part |
| `🪟️runtime-outside-partition` | 5 | `runtime_stores` | not compared |
| `📥️provision-contract` | 6 | `🏃️script-runtime/📥️adoption/🌐️download` | not compared |
| `🧭️route-contract` | 3 | seed `route()` (private), entrypoint | not compared |
| `🏗️entry-contract` | 8 | seed `launch()`, `🏃️script-runtime` | not compared |
| `🛰️resident-contract` | 14 | `📚️library/🏗️build/🏡️resident/🚪️client` | not compared |
| `🪟️windows-contract` | 5 | `⚙️runtime/🚀️process/🪟️windows-child` | not compared; needs Windows |
| `🫥️hidden-children` | 2 | same | not compared |
| `📌️runtime-pin-contract` | — | has Python and TypeScript adapters | nothing to port |

Go-only unit folders without a feature: `🏠️machine-state`, `📜️run-record`, `🕳️empty-workspace`, `🛰️fleet-provision` (and `📦️workspace-links`, `🏷️managed-workspaces`, which also have TypeScript). `🏠️workspace/🧪️tests` holds the thirteenth case of the inventory.

Other readers of the Go launcher sources to update in that wave: `🏗️build/🏡️resident/🧪️tests/🚫️retired/🟦️.ts:45`, `🔍️discovery/🐹️go-layout/🧪️tests/🟦️.ts:14`, `⚖️laws/🚷️raw-process-spawn/🧪️tests/🟦️.ts:77`, `⚙️runtime/🗣️language/🧪️tests/🟦️.ts:103`, `⌨️cli/📦️packages/🐹️go/go.mod:43`, `go.work:27-28`, dependabot lines 35-36.

## Client gaps G1-G4

| | Finding |
|---|---|
| G1 policy groups | No gap in checking: every statute of the nine groups is checked or retired in Rust, except the two comment statutes (ports/naming-rules). Go's `analyze [scope]` command offers no group selection either; narrowing exists only as a library function (`AnalyzePolicies`, no caller found). Rust has scope and `--statute <id>`. **Drop.** |
| G2 `analyze <id>` | **Already in Rust**: `verbs::analyze` → `entity_summary::summarize`, test `⌨️cli/🧪️tests/🪪️analyze-entity`. |
| G3 MCP resources | **Already in Rust**: `🔌️mcp/🧬️schema/🪪️entity-resources.json` has all 13 entity templates and the `statutes` and `checkpoints` lists. The three tools named as missing from the name list are in `TOOL_NAMES`. |
| G4 posting tickets | **Real gap.** Go posts `/api/v1/ticket` (client, served by the Next.js app) when `COMPOSE_SERVER_ADDR` is set. Rust has the HTTP client (`📡️events/🔐️server-client`) but no caller; the Rust coordinator serves `/ticket/{open,close,reopen}`, not `/api/v1/ticket`. `/api/v1/tickets` (Go `tickets`) is served by nobody: drop. Recommendation: the Rust ticket verbs post to `/ticket/*`, and the Next.js route goes or forwards. |

## `compose/no-ui-dependency`

**Drop.** It is already retired in the catalog as `compose/import/no-ui-dependency` ("There is no compose source left"), and no `compose.*.ts(x)` file exists outside the ticket archive. Nothing breaks it because there is nothing to check. The Go function leaves with Go `statutes`.

## Prepared patches

Run each from this folder with `python3 -B <script>` (they import `patch.py`, so not `-I`). Without a target nothing is written (`--check` is the default); `--apply` writes the live tree, `--overlay DIR` writes copies; `patch.py` scripts also take `--base DIR` to stack on an earlier overlay. No script deletes a file.

| Turn | Script | Does | Files |
|---|---|---|---|
| 11 | `faults.py`, then `feature.py <test log>` | the three faults, a case each (`faults/`), and the differential HTTP case leaving out `emoji`, `goal`, `parent` of tickets | 11 + 1 |
| 11, after `faults.py` | `notifications.py` | contributor tracking, delivery through the fleet HTTP transport, named refusals (`notifications/`) | 13 |
| 20, with the Go deletion, after both | `coordinator.py` | bounded waits, claims, the unsent routes and `/scopes` removed, Go test ports (`coordinator/`); then delete `coordinator-delete.txt` | 23 |
| 20, after `coordinator.py` | `facade.py` | the Next.js facade's `/api/v1/diff`, `/repo`, `/scope` and the schema definitions nothing else reads; then delete `facade-delete.txt` | 9 |
| 18 | `step0.py` | dead references, `repo benchmark` and its metrics module; deletions in `step0-delete.txt` | 15 |
| 11, after `faults.py`; needs no Go deletion | `tickets.py` | ticket commands to `/ticket/*` with an outbox (`tickets/`) | 9 |
| 18 | `version.py`, then `launcher/apply.py` | step 3, see `launcher/README.md` | 6 + 23 |

The two benchmark fixtures of `📊️metrics` stay until its Go unit tests go.

`measure_the_fault_table` prints one `FAULT` line per planned index (run with `--nocapture`); `feature.py` writes the feature sentence from those lines and `🔮️shared-case-oracle/🐍️.py --faults <log>` checks that each index left a whole log.

## Are the three faults live today?

No coordinator is installed or running on this machine: no `semio-repo-coordinator` binary in the semio caches, no process, no reference from the launcher installer or the dashboard registry. The faults are in today's source (read, not run), so any coordinator built from it has them.

## Claims: dropped, with the evidence

`record_claim` has no production caller. The only other producers of section and definition scopes are `/diff/ingest` and `/repo/*`, and nothing in the tree sends to them. `coordinator.py` removes the claim events, projections, conflict warnings and `/ticket/{id}/claims`. Conflict warnings were the only writer of stored warnings, so `/warnings` then lists notification refusals only. `coordinator.py` also removes `/diff/ingest`, `/repo/reindex`, `/repo/index-file` and their module.

Searched for a sender and found none: tracked and untracked text outside tickets and the coordinator, `.github`, `.claude`, `.codex`, `.devcontainer`, the installed git hooks, the dashboard's Android and iOS app. The one mention is a design note in `✍️notes`. A sender outside this machine's checkout cannot be ruled out.

`/scopes` goes with them in Rust, and `facade.py` removes the facade's three routes.

Build check on a scratch copy (`tsc --noEmit` of the facade package and of the server project, before and after `facade.py` and its deletions): 0 errors both times; the parsers still match the schema's 32 definitions and 38 recorded cases.

Now without a caller and left for a decision: `replaceScopes`, `listScopesByFile`, `upsertClaim`, `listConflicts`, `replaceWarnings` in the persistence library, the whole `🔎️source-index` library, and the facade's `?claims=true`, which can only answer an empty list (it is why `Scope` stays in the schema).

The derived `🔣️schema-catalog.json` has to be regenerated afterwards.

## Ticket commands against a Go coordinator

`tickets.py` needs no Go deletion to compile or apply. The Go server that is built today refuses unknown members and its ticket requests declare no `action`, `goal` or `parent` (read, not run), so it answers 400 to what the outbox sends. The command is then set aside in the outbox's `refused/` folder and stderr says, in English and German, that the ticket is stored locally and how to send the command again. Against the Rust coordinator the requests are read. Without a configured coordinator nothing is sent.

## Notifications

A notification that is not sent is one warning per reason in `/warnings` without `ticket_id`, and one line on stderr, in English and German. The webhook address is in neither, in no record and not in `Debug` output. Delivery is queued, so requests do not wait for the webhook. macOS TLS goes up to 1.2: a peer that speaks TLS 1.3 only is refused as `insecure`.

## Cancellation and progress: who can reach them

No protocol carries either: every answer is one `Content-Length` body and there is no cancel route or stream. `StoreProgress` and `ProjectionQuery.Progress` receive `nil`/nothing from every production caller. **Progress: dropped.** Explicit cancellation between commit phases has no canceller: **dropped**. What every request does reach is the bound on waiting (Go: 15 s request context; Rust: unbounded lock wait, no socket timeout, four workers): **ported**.

Senders found (repository search, without tickets): Rust `emit` to `/api/v1/events` (dashboard, MCP, CLI moves and tickets); GitHub to `/webhooks/github` when configured. No sender of `/diff/ingest`, `/repo/*`, `/warnings`, `/breachs`, `/scopes`, `/tickets` or `/ticket/*` in the tree.

## The 27 Go-only tests, one by one

| Go test (without `TestG3`) | Verdict |
|---|---|
| CancellationBeforeDuringAndAfterCommit | dead: no canceller |
| PayloadEventDepthAndLogBounds | port `📏️bounds` |
| UnavailableStoreAndBoundedLockWait | port `📏️bounds` (new lock wait) |
| LanguageNeutralGoldenEnvelope | covered: unit `golden_envelope_matches_the_frozen_fixture`, case `golden_line_is_canonical` |
| EmptyAppendReplayAndProgress | port `🗄️event-store` (without progress) |
| ConcurrentWritersAndExpectedSequence | port `🗄️event-store` |
| ExpectedSequenceConflictPreservesLog | port `🗄️event-store` |
| DuplicateEventIsIdempotentAndMismatchIsExplicit | port `🗄️event-store` (mismatch, mixed batch) |
| InterruptedWriteAtEveryDurablePhase | covered: case `every_injected_fault_preserves_the_committed_log` |
| CommitAcknowledgementNeverReportsFailureAfterDurability | dead: only the Go test hook runs after the commit |
| MetadataDurabilityProtocolAndExplicitFailure | dropped: needs an injected filesystem; Rust syncs through `remove_durably`/`rename_durably`, unasserted |
| PartialTailRecoveryPreservesLastValidEvent | port `🛟️recovery` |
| CorruptTruncatedAndChecksumFailuresPreserveBytes | port `🛟️recovery` |
| InvalidStageAndOrphanBackupFailClosed | port `🛟️recovery` |
| FaithfulFilesystemFaultsEveryPrecommitOperation | covered at the mutation level by the fault case; its lock write/sync/close faults have no Rust seam |
| CommittedCleanupFailureIsExplicitAndRecoveryRetryObservable | port `🛟️recovery` |
| RepositoryAppliesCommittedEventWhilePropagatingPendingCleanup | port `🧠️repository-projection`; **Rust bug fixed** (projection stayed stale) |
| LockRemoveAndHeartbeatFailuresAreObservableCommittedState | port `📏️bounds`; **Rust had no heartbeat**, a live lock was taken over after 30 s. Reporting a failed beat: dropped |
| RepositoryCommandsReplayDeterministicProjectionsAndReopen | port `🧠️repository-projection` |
| ProjectionCancellationAndNotFound | not found covered by the route unit test; cancellation dead |
| ProjectionBoundsProgressAndDuringCancellationPreserveLastValid | dead: only the GET routes use the bounds, none has a sender |
| EveryProjectionFamilyRetainsOneBudgetedCursor | dead: same |
| PersistenceFailuresDoNotMutateCachesOrEscapeHandlers | port `🧠️repository-projection` (route answers); its cache and bus have no Rust twin |
| FailedAppendAtEveryPrecommitPhasePreservesProjection | port `🧠️repository-projection` |
| OwnedSourceHasNoExternalOrLegacyStoreFallback | dead: reads Go sources |
| GoTypesMirrorOwnerSchemaExports | port `📨️owner-contract`; **found: Rust ticket wrote `emoji`, lacked `goal` and `parent`** |
| CoordinatorDecodesOwnerFixtures | port `📨️owner-contract` |

The three shared cases without a TypeScript adapter get `🔮️shared-case-oracle` (Python: the appended log and the route statuses). The fault table is measured, not modelled.

## Go-only behaviour

- Contributor tracking, conflict notes, checkpoint release and Discord over https: ported by `notifications.py`.
- Section and definition scopes and claims: dropped, see above.
