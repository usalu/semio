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

## Tests

PENDING

## Not done / not verified

- Nothing was run against a live shell, hub or plugin guest; the history relay rule has a unit test only.
- `history_undo`/`history_redo` and the saga do not wait for the hub's acknowledgment.
- `inference_submit`, `inference_approve`, `artifact_create` and `ui_command` take no idempotency key.
