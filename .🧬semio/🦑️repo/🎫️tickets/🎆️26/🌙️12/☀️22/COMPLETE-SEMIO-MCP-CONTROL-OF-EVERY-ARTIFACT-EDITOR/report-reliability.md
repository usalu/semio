# 🔁️ Reliability findings of the gateway review

`MCP/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`. Changed paths are in `kept-files.txt`.

## Findings and fixes

| Finding | Root cause | Fix |
|---|---|---|
| H2 idempotency | failures cached as success-shaped reports, key not bound to the request, lock released during compute | `IdempotencyStore::run(principal, key, fingerprint)`: fingerprint of tool + canonical arguments, other arguments → `INPUT_INVALID` `idempotencyKeyReused`, concurrent calls share one run, only successes, `COMPENSATION_FAILED` and `outcome: unknown` are retained, 4096 entries / 24 h. Used by `action_invoke`, `history_apply`, `view_apply` |
| H4 history retries | no key, `expectedRevision` optional, restore appends again, relay ignored | `expectedRevision` required for every verb but `setHistoryCommandFilter`; `idempotencyKey` required for `commitCheckpoint`/`createAlternative` (head does not move); restore refuses while a later applied edit holds the same operations; unacknowledged restore is undone and fails, unacknowledged history verb fails with `outcome: unknown` |
| M2 unbounded state | no sweep, no caps | handles: swept on mint, 4096, typed `handleExpired`; jobs: 1 h after settling, 1024, 256 MiB results, typed `jobExpired`; guest jobs follow the registry; 4 concurrent inference runs (`BUDGET_EXCEEDED`); finite default budgets (30 min, 2^32 units); spent approvals 1024 |
| M3 paging | arrays repeated per page, unpaged resource | entry cursor names a `seq`; checkpoints/alternatives/transitions on the first page only; oversized members and facet values move to `semio://result/` pages; `…/history/{cursor}` |
| M4 untrusted | `payload` and editor warnings outside the envelope | inference answers, partials, proposals and incomplete results carry `untrusted`; report warnings that quote the editor are in `untrustedWarnings` |
| Low: slow shell | retry re-sent the command | unanswered `ShellCommand` is remembered; the identical call waits for it (`outcome: unknown`, `commandId`) |
| Low: `artifact_state {at}` | live stamp on past content | stamp and provenance of the answered past content, `at` echoed |
| Low: `view_apply` | view stored before authorization | authorization and `expectedRevision` first; headless view stored only on success; live shell restored on failure and reported (`viewChanged`, `viewRestored`) |
| Low: `setActiveTool` | missing `toolId` cleared the tool | refused; `null` clears |
| Low: view schema | open `expectedRevision` | full revision stamp |
| Unchecked: sagas | a saga could commit twice and against a moved head | handles claimed atomically, every member's baseline checked before any prepare |
| Unchecked: undo/redo tokens | repeatable | one direction at a time (`alreadyUndone`, `notUndone`) |
| Unchecked: stdio cancel | the serve loop never entered the admitted request, so `notifications/cancelled` did nothing; an elicitation wait ignored it | admission entered per request (also `resources/read`); elicitation ends on cancel and withdraws its request |
| Unchecked: `view_get` read-only | routing verb's scopes demanded | `view_target_instance` selects the guest without them |
| Unchecked: export, snapshot | read-only, no retry hazard found | none |

## Guest jobs: state for the owner of the resident job driver

`MCP/🏠️workspace/📨️plugin-artifact-channel/💼️spawned-jobs/🦀️.rs` is the job host.

**Blocked.** The gateway's editor instance is an interpreter instance in original-core mode (opened by the poll session). `start_job`/`step_job` (`GuestRuntimes::start_job_funded`/`step_job_funded`) are refused on it: `owned_operation_resumes` returns `refusal(4)` when `original_core` is set, so the guest answers nothing and the call fails with `original host operation admission refused the guest producer`. Only the scalar/unit steps (`begin_original_unit_step`, `advance_original_scalar_step_receiving` with an operation ledger) run on such an instance. Inference does not use this instance: it runs cold jobs on a fresh origin through `GuestRelayColdController` (`🔌️plugin/🖥️host/🔀️post-turn-relay/🎟️unit`), which holds no document or history state.

**Keep** (independent of how a job is stepped):

- `note_jobs`: every turn's `Effect::SpawnJob` is queued, `Effect::CancelJob` removes it. Called from the headless loop (`🔀️extension-router`), `await_response` (`🔁️exchange-turns`) and the view session (`🎥️view-session`).
- Commit: each job ends as `Event::JobCompleted { job, result }` delivered to the same instance, and the guest commits it like any edit. The calling verb answers only after that turn (`await_response` is `settling` and resets its deadline after a job).
- Progress: `ActivationScope::advance(ReadingDocument, steps / (steps + 64))` per running step.
- Cancellation and budget: the scope checkpoint and a 600 s wall limit per job; a stopped job is cancelled in the guest and the rest of the queue is dropped.
- Failures: instance gone → `guest.instance-lost` (retryable); a job that cannot run → `guest.job-unrunnable` (not retryable, remedy names `history_undo`/`history_redo` with the `undoToken`).

**Replace**: only the functions `crossing` and `cancel`, and their `with_native_step` call in `run_spawned_job`.

**Open**: when a job cannot run, no `JobCompleted` reaches the guest, so its pending verb is never unwound. No job handle is returned for long jobs (the call waits inline). The ignored test `history_verbs_run_as_guest_jobs_on_a_real_document` (workspace quick `🕰️artifact-history`) covers undo, redo, checkpoint, checkout, alternatives and a cancelled job through a real note guest; it cannot pass until jobs run.

**Measured** on the 12:24 gateway: `history_undo`/`history_redo` with the `undoToken` work; `history_apply` undo/redo fail at the refusal above; `history_apply` `revertToCommand` with `entrySeq: 1` is refused by the guest with `original action window is unknown` after 54 s (not analysed).

## Added after the live runs

| Item | State |
|---|---|
| Data loss after an abandoned guest | only a loaded guest is saved, a failed load discards the instance, `document.reopen-mismatch` and `document.history-shortened` are typed with EN/DE remedies; built (second gateway), not yet exercised by the kill/soak runs |
| Unrunnable guest job | `guest.job-unrunnable`, not retryable, remedy names the `undoToken` |
| `history_get` → `history_apply` | entries answer `entrySeq` (was `seq`); fixture `argumentSources` checks every id argument comes from `history_get`; schema mirror not yet regenerated |
| `revertToCommand`, `setHistoryCommandFilter` refused | the gateway sent an empty view; it now carries the addressed window |
| Model of another app channel | typed "too old/too new" error with both versions; `CHANNEL_VERSION` is still 26 although the guest gained the `revision` state part, so today's stale model is not detected until the version is bumped |
| Test sets | `take-set.sh`, builds land in `.cache/native-mcp/gateway-built`, `gateway-live` names the newest verified set |

The second gateway with the note model of 11:16 answers `unknown state part revision` on every edit: models must be rebuilt from the same state.

## Set 1 (verified 2026-12-23 15:05)

`.cache/native-mcp/sets/1` (gateway, note model, catalog; channel version 26). `edit.mjs`: 12 calls ok, 0 refused. `history_apply` undo and redo now work on the headless note editor through the handed-back guest jobs. The schema mirror is regenerated from this gateway. Not verified on it: kill and soak runs (runtime agent), the other history verbs, `revertToCommand`, `setHistoryCommandFilter`, the typed app-channel error.

## Wedged document after a cancel (set 1, found by the runtime agent)

**Why neither limit ended it.** Each load had its own wall budget (210 s, extended on progress up to 300 s) and nothing bounded the number of loads: a failed load discards the guest, so every exchange of one call and every later call loaded again from the start. A cancel discarded the warm guest (that is what forces the reload) and, inside a load, was settled cooperatively for up to 60 s while the load's turns ran under their own token, so the running turn never saw it. The stdio server answers one request after the other and the channel lock is held for the whole seed, so everything queued behind.

**Changed (live, parse-checked, not compiled).** One load deadline per call (`ActivationScope::load_deadline`); a seeding guest is discarded at its next turn on cancel or spent budget and the call's cancel reaches the running turn; three failed loads of the same content refuse it for 60 s with `document.not-loadable` (`🏠️workspace/🚧️load-breaker`, shared corpus); a discarded guest leaves no previewed ticket, held view lane or deferred effect behind.

**Not fixed by this.** A cold load of this seven-edit note exceeds the budget in itself (performance work: head records); such a document now fails fast and typed but stays unopened. `escrow exceeds its genuine issued purpose scope` and the abandoned guests are on the guest side (runtime agent). Other documents of the same plugin still wait while one load runs: one lock serialises all commands, and stdio is serial anyway. No native law hangs a guest on demand: no counting guest can; the laws are the deadline and breaker cases and the ignored real-guest cancel law.

## Gateway step 3: one owner per document (design, not implemented)

**Today.** `stdio` dispatches one request after the other on one thread (`server.dispatch`, `&mut self`), so even `ping` waits. `ActionAdapter.channel` is one mutex over the whole routing channel; `RoutingArtifactChannel.channels` is one mutex held from seeding to persist; one `PluginArtifactChannel` serves every document of a plugin; `history_apply` has a process-wide `WRITES` mutex; `resolve_native_instance_origin` holds the compiled-component cache lock while a guest step runs; the head courier yields to commands of any document.

**State.**

| Shared by all documents (short locks, never across a guest step, file write or human) | Owned by one document |
|---|---|
| catalogue, plugin registry, compiled components (clone the `Arc`, release) | guest channel and instances (`PluginArtifactChannel` keyed by route **and artifact**) |
| workspace index of bindings (`plugin_artifacts`) | seeded/saved pair, hub position, selected target |
| handle table, idempotency store (single flight per key), job registry | previewed tickets, held view lanes, view session |
| approvals, audit, notices, subscriptions, load breaker | folder log writer, history verbs (replaces `WRITES`) |
| the running-guest budget | head courier work and the guest's jobs |

**Owner.** `DocumentLanes`: a FIFO per artifact id; the front command holds the document. Commands take `&self`. Reads answered from the stored pair (`unloaded_read`) take no lane.

**Connection.** The serve thread keeps `initialize`, `ping`, cancellation, subscriptions and lists. `tools/call` and `resources/read` run on workers against the `Send + Sync` registries; answers go out in completion order through the one line writer; a request is appended to its document's lane on the reading thread, so arrival order per document holds. A call naming no document takes no lane.

**Limit.** A counted budget of running guests (configured maximum, lowered by resident memory). A command that finds no free slot and cannot evict an idle warm guest is answered `gateway.busy` (retryable, EN/DE, names the running documents' count); it does not wait silently.

**Several documents.** A transaction or saga takes all its lanes in ascending artifact id order before the first prepare, and takes no further lane afterwards.

**Laws** (a gated test double of the guest exchange, `GateChannel`, behind the same trait): second document answers within 1 s while the first loads; 20 concurrent reads; cancel during a load; a load that never finishes ends at the call deadline and trips the breaker; two crossing transactions both finish; per document the answers keep arrival order; the busy answer at the limit.

**Agreed with the performance agent.** Folder storage stays shared (several lanes write one `events.semio`): `open_pair_source`/`open_archive_source` wait, bounded, instead of answering `WouldBlock` while another lane appends. `HeadSchedule` counts busy and quiet per document (`schedule.json` changes with it), builds at most one head at a time in the process, and a build takes a running-guest slot; closing builds go through each lane. A trapped or forbidden head build concerns that document's channel only.

**Agreed with the jobs agent.** A lane grants: it runs the work on the calling thread (never hands it to another), so cancel and progress stay on the request context. The turn loops yield between turns at `owe_spawned_jobs`/`settle_spawned_jobs`; with a channel per artifact `spawned_jobs` is per document. To check when moving history verbs: the staged change in `🕰️artifact-history` runs a verb under a detached scope after a cancel check.

**Order of work.** 1 channel per artifact and lanes, 2 compiled-cache lock, 3 concurrent dispatch, 4 budget and busy, 5 head courier and jobs on the lanes. Starts once set 2's copy is taken and the cancel fix has compiled.

## Tests

PENDING

## Not done / not verified

- Nothing was run against a live shell, hub or plugin guest; the history relay rule has a unit test only.
- `history_undo`/`history_redo` and the saga do not wait for the hub's acknowledgment.
- `inference_submit`, `inference_approve`, `artifact_create` and `ui_command` take no idempotency key.
