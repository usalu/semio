# 💼️ Spawned jobs on the open document

`MCP/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`, `PLUGIN/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

## How jobs run today

| Host | Instance | Who drives a `SpawnJob` |
|---|---|---|
| Shard loop (`PLUGIN/🖥️host/🧵️shard`) | plain interpreter or wasmtime instance | host calls `start-job`/`step-job`, then delivers `Event::JobCompleted` |
| Browser and wgpu shells | jco or wgpu plugin bridge | same contract, host-side job ledger |
| Cold relay (`GuestRelayColdController`) | fresh "original core" instance, one job, closed afterwards | host runs AdmitActor → AdmitInput → Start → Step → Read → Ack → CloseJobs → CloseActor, each with journaled receipt and header return |
| Gateway editor (`MCP/.../🔁️native-poll`) | resident "original core" instance, poll session | nobody: `💼️spawned-jobs` calls `start_job_funded`, which the interpreter refuses on an original core |

## Options

| Option | New machinery | Verdict |
|---|---|---|
| (a) resident-instance job driver in the poll session, built on the cold controller | the controller assumes a fresh actor (it admits and closes it), so admission, input unit, six scalar export kinds, journals, header returns, output home, retirement and the failure route must be rebuilt inside the poll session, the most intricate host code | rejected: largest amount of new code, second protocol driver |
| (b) the reactor steps the job it spawned inside its own poll turns | one event, a small reactor pump over the existing `💼️jobs` registry (`abi::start`/`step`/`cancel`), no new export, no new host protocol | **chosen** |
| (c) open editor instances like the shard loop | replace the poll session by plain `execute_turn` | rejected: gives up the original-source accounting and rewrites the whole gateway channel that others are working in |

## Decision (b)

The guest cannot drive its own job today (the live-cleanup pump is not a job), so this is a guest change and needs the plugin wave.

- New kernel event `RunJob { job, kind, input }`. A host that cannot cross the job exports on an instance answers `Effect::SpawnJob` with it. Every kind goes the same way; history verbs are not special.
- The reactor keeps a queue of such jobs, one running at a time, and steps it in each turn under the turn's own context and grant; the turn reports more work while the queue is not empty.
- Done or failed, the job ends in the same `job_completed_event` as a host-run job, so results are committed like any other edit.
- Cancellation and wall budget: the host sends `JobCompleted { job, Err }`; the reactor cancels the running job and settles it with that fault. A queued job is dropped the same way. Nothing is abandoned silently.
- The shard loop and the shells keep driving the job exports.

## Rules of a handed-back job

- **Fair turns.** Each turn takes one job step before its event and commands, and afterwards a slice only when no command is in the turn: at most half of the remaining fuel and retained items, 4 ms, and only while steps make progress.
- **Document revision.** A framework-reserved job records the document's content revision at spawn (its permit's base revision). If it differs when the result arrives, nothing is committed and the guest publishes `interactive-job.stale-document`. This holds for every host, job exports included. Jobs a plugin spawns itself with `host.spawn_job` are not covered; only fem 3d does that, with its own run identity.
- **Same source.** Steps run under the resident actor's source; the poll session fixes operation, generation and absolute deadline at open.
- **Stop.** Cancel or wall budget: the gateway sends `JobCompleted { job, Err }`, keeps turning under a detached scope until the guest is idle, then answers the cancel or budget fault. A guest that does not close within 30 s is discarded with `guest.job-unrunnable`.

## One path for all hosts

The shard loop and the browser and wgpu shells could use `RunJob` too: it works for any instance that serves poll turns, and they would drop their job ledgers. Not done: they cross the job exports, which run jobs off the turn (parallel to commands, on other workers for `placement`), and `RunJob` runs them inside the actor's turns. Moving them is a separate decision; until then there are two ways, with the same job registry, the same `JobCompleted` door and the same stale-document rule.

## Protocol version

`Event::RunJob` ships with the app channel step 26 → 27 made by the performance work; nothing else is bumped.

## Long calls (job handle)

`action_invoke`, `history_apply` and `view_apply` run on a worker thread under the request's own cancellation and progress. One that is not done after 20 s, and is not waiting for a human, answers `{status: "RUNNING", jobHandle, tool}`; `job_get` reads the answer, `job_cancel` stops the call, which withdraws the guest job between turns. Staged in `job-handle.py`, verified and applied to the live tree by `handle-check.sh`.

## Job progress

Not built. The only kinds that reach a resident instance today are the reserved tool job and fem's visual solve, and neither reports progress bytes (`JobStep::Running(None)`); the builtin two-phase kinds that do are never spawned there. A wire design would have no producer. A deferred call shows that it is running, not how far it is.

## Jobs a plugin spawns itself

Only fem 2d/3d (`semio.fem*.mounted-live-visual`). Their results are view state keyed by the render revision (`surface_source_matches`) and never write the document, so a stale result is not shown and cannot be applied. No change.

## Native test with a real component

`history_verbs_run_as_guest_jobs_on_a_real_document` (artifact-history laws, ignored without the built `note` component): every history verb as a guest job plus a cancelled one. `jobs-check.sh` runs it against the note model it builds.

## Live on set 1 (note model, 2026-12-23)

`jobs-live.mjs` (story): undo, redo, commitCheckpoint, createAlternative, switchAlternative, checkoutCheckpoint, revertToCommand and setHistoryCommandFilter answered through `history_apply`; the first script compared block counts only, so alternatives and revert are not proven by it. `jobs-live.mjs ... fresh` (each verb on its own note): every verb answered, including restore. The story with exact block ids has not been run.

`history_verbs_run_as_guest_jobs_on_a_real_document` FAILED in `jobs-check.sh`: it ran unoptimised and its second exchange hit the poll wall budget. It needs the live profile.

## What a history verb costs

Gateway CPU seconds, which equal wall seconds, so it is work and not load. Fresh note, two blocks:

| verb | undo | redo | commitCheckpoint | createAlternative | switchAlternative | checkout | revert | restore | filter |
|---|---|---|---|---|---|---|---|---|---|
| CPU s | 8.4 | 7.8 | 8.6–11.4 | 11.8 | 10.7 | 14.3 | 15.0 | 3.5 | 16.3 |

Guest fuel per turn (`jobs-trace.mjs`, 2 and 8 edits):

| call | heavy turn | 2 edits | 8 edits | whole call 2 / 8 |
|---|---|---|---|---|
| undo | the turn of `RunJob` (job and reserved commit) | 354 M | 354 M | 471 / 546 M |
| commitCheckpoint | the turn of `RunJob` | 437 M | 546 M | 513 / 643 M |
| setHistoryCommandFilter | the turn of the command page | 564 M | 564 M | 1016 / 1101 M |
| action_invoke (for scale) | none | | | 32 / 41 M |

- The heavy turn does not grow with the history for undo and filter: it is not a fold or replay from genesis. The stale-document check added here reads an event-maintained revision and is not it.
- Reads grow with the history: `history_get` 0.5 s at 2 edits, 3.4 s at 8. `history_apply` reads the history before and after the verb, so this part grows with it.
- `restore` runs no job (a transaction) and costs 3.5 s: reads plus one commit. The reserved verbs pay 5–13 s more.
- Not proven: which step inside the heavy turn costs the fuel. The trace sees turns, not guest functions; splitting it needs marks in the guest (a rebuild).
- The job step checks its budget; the reserved job copies its arguments in a few steps. The long unit is the reserved commit (and, for the filter, the command turn), which calls into the verb without a budget check, so neither cancel nor progress can reach inside it.
- setHistoryCommandFilter changes only `history.history_filter`, then bumps `log_generation`, marks every command entry dirty and asks for the history panel again; the gateway then reads the history before and after and persists, although no document byte changed.

## Cancel of a history verb

Fix staged in `job-handle.py` (gateway, verified by `handle-check.sh`): a cancel before the verb is sent is answered `CANCELLED` (not done); once sent the verb runs to its end and the answer reports it (done). Reads and the verb no longer run under the caller's cancel, which discarded the guest mid-exchange.

### What a cancelled undo leaves behind (set 1, `jobs-cancel.mjs`)

| cancel after | answer | document and history | next edit | first read after |
|---|---|---|---|---|
| 0.3 s | `CANCELLED` after 1.4 s | unchanged (not done) | applied; a new gateway reads the same blocks | 103 s |
| 3.5 s | `CANCELLED` after 31 s | unchanged (not done) | applied; same after reopen | 110 s |
| 7.5 s | `changed=true` after 5.7 s | undone, entry marked withdrawn (done) | applied | 0.5 s |

Each run was one of the two and the answer named it. No acknowledged edit was lost. The open document is harmed only in time: a cancel before the verb was sent discards the guest, and reopening it costs over 100 s. The staged change stops that. One earlier run, with the SDK aborting at 30 ms, ended with the next edit not showing (1 block, expected 2); its script did not record the edit's answer, and none of the three runs above reproduced it. Unexplained.

### Reactor laws

`jobs-reactor`: 25 passed, 2 failed. Both laws were right and the pump was wrong: it used the registry's coarse step, which folds micro steps until the whole turn fuel is spent (62 of 64) and finished a 4 KiB job before the host could withdraw it. The pump now takes one micro step per iteration and applies its own bounds. This is not the cause of the 350 Mfuel turns: a history verb's job copies some 50 bytes. Rerun queued (`jobs-reactor.sh`).

The component law held the queue for 24 minutes because it ran the guest unoptimised; it now runs in the `live` profile (`component-law.sh`), not yet rerun.

## Edits after a checkout are not applied (set 1, open)

`jobs-line.mjs checkout`: add, add, commitCheckpoint, checkoutCheckpoint of that checkpoint, add, add, new gateway, add. Every add answers `SUCCEEDED` with the old head in `revisionAfter`; every entry is `applied: false`; the document never shows it, also after a restart. The edits are in the event log. Without a checkout (also right after `revertToCommand`) edits apply.

Cause: the checkout leaves `viewer_checkpoint_id` set, and `ViewerHead.checkpoint_id = Some` folds that checkpoint alone. Only create and switch alternative clear it; `apply_command` and the one-item publication do not.

The run with the edit that did not show after a 30 ms cancel (`data-loss-log/jobs-cancel30-ws`) is this fault: it had checked out a checkpoint before. Its edit is in the log as `applied: false`; on the trunk it is not shown either.

Required rule (coordinator): an edit after a checkout is applied on that state; later edits of the line are kept on their own line and the answer names the line; the latest checkpoint without later edits just continues; a guest-side check refuses any acknowledgement of an edit that is not applied. Not written. Staged meanwhile: the gateway answers `editNotApplied` instead of success for `action_invoke` (`job-handle.py`).

## Content stamp after undo and redo

Not a redo fault: the document is identical, the stamp hashes pack and history (`composition_content_stamp`), and the history grows. Decided: the stamp must cover content only, position stays its own field. Not changed yet.

## The store rule for edits after a checkout (written, not yet compiled)

One function, `release_checkout`, runs where a local edit is recorded (apply, first tick of a tool transaction, batched publication); the fold is unchanged, so old heads stay valid.

- Nothing after the checkpoint on its line: the pin is dropped, the line continues.
- Later work on the line: the edit starts a new line `↳ n` from the checkpoint; the old line keeps every edit. The revision stamp names it (`revisionAfter.line`, absent on the trunk).
- Applied check at the end of every commit: `history.edit-not-applied` (EN, DE) instead of success. Second line in the gateway for invoke and view_apply. `ui_command` has no gateway line: the shell holds that document, so the gateway sees no history of it.
- Live tree: `pin-release.py` (idempotent; `--check`, `--list`). Copy: `pin-check.py` runs it in its queue turn, with `pin-release-law.rs`, and restores the copy when red. Gateway half: hunks in `job-handle.py` (turn `handle-check.sh`).
- Member stores (composed children) use the same batched publication, so the rule holds for them. A branch made by a batched publication leaves with the store's next outbound flush.
- Not covered: undo and redo while a checkpoint is checked out are history steps, not edits; they keep the pin.

## How jobs-line.mjs is used

`SCRIPT=jobs-line.mjs sh $T/jobs-live.sh <own absolute empty folder> <set>/note/location.local-test.json <set>/catalog <set>/gateway <checkout|revert|alternative>`. It makes a note, adds blocks around commitCheckpoint, checkoutCheckpoint and (by scenario) revertToCommand or createAlternative, adds again, opens a new gateway, adds again. It prints after every step the block y values and every history entry `on`/`off`. On set 1 every `add` after a checkout prints `off`; with the rule every one must print `on`. `jobs-read.mjs` (same arguments plus `<artifactId> [trunk|alternativeId]`) reads a copy of a folder and can switch lines.

### Commit paths and their laws (pin-all.py, turn pin-all-check.py; nothing compiled yet)

Every path goes through `StoreReplay::release_checkout`; the three publications through its door `join_local_edit`, which also refuses (`history.edit-not-applied`) before anything is recorded. Apply and tool transactions check `ensure_edit_shown` afterwards.

| path | editors | law |
| --- | --- | --- |
| dispatch `Apply`/`ApplyInLane` | text ingestion, emit lanes, config | viewer-head, apply case |
| tool transaction (first tick) | drags, sliders | viewer-head, streamed case |
| batched publication (`advance_apply_batch`) | note-like editors, composed members | bin-03 batch laws |
| queued original publication (`advance_original_commit`) | draw, puzzle, remodel, raster, energy, process, stdio pdf | published-reload; this file is not in the build copy yet, so the law does not run there |
| member group (`stage_apply_batch_group`) | composed edits across artifacts | none: the release is there, no law |

Also in pin-all.py: checkout keeps the current line if it holds the checkpoint, else takes the trunk if that holds it (history-lines cases 2 and 3); a dispatch sends what is still unsent before it starts a new report, so a line started by a publication reaches peers with the next command. Open: a group decision recovered after a crash does not contain the new line's registration.

### Documents already affected

The fold is unchanged, so opening one shows what it showed before: the checked-out checkpoint, later edits `off`. Nothing is removed. Read with set 1 from copies of `data-loss-log/jobs-cancel30-ws` (7 entries): the alternative `Zweig` shows y 20, 140, 180, 220 (all edits made while pinned on it), the trunk y 20, 100. y 60 is on neither: by the run's own script it was undone. After the fix the first new edit there finds later work on the active line, starts a new line from the checkpoint, and `Zweig` and the trunk stay as they are; switching to them shows their edits.

### The two group gaps, undo/redo, the queued law (in pin-all.py; nothing compiled yet)

- **Crash between decision and publication.** `stage_store_member`, which recovery uses too, passes the same door. The line's id is a function of the checked-out checkpoint and the registered alternatives, so recovery derives the registration from the reopened head and the edit's line; the decision record is unchanged. Law: recovery-over-history, three checked-out members, decision, no publication, recovery, all three show the edit on the new line. The group test fixtures now tag their edits with the store's authoring line.
- **Member group law:** bin-01, a member store, checkout, admission, stage, common decision, adopt.
- **Undo under a checkout** changes the shown view (a revert is part of every checkpoint that holds the edit; this is the history-lines model's reading of the fold).
- **Redo under a checkout** could record a redo the view does not show. Now: nothing else after the checkpoint → the line continues and the redo shows; later work and an edit the checkpoint does not hold → refused before anything is recorded, `history.redo-not-shown` (EN, DE). Law in viewer-head, both cases. The store agent agreed; its redo-per-line comes on top.
- **Queued-publication law:** pin-all-check.py brings the test file, its corpus and its module line into the copy after the first check is green, and takes only those out again if they do not compile (`pin-queued-check.log`).

## Live test, night of 12-23: two faults

**Reopen (note, draw).** The live history listed an extra row without an edit id: the session's command row of the undo. The store keeps the undo as a `Revert` transition, not as a row, so after a reload it is gone. Decision: the store is right for a document history; `history_get` lists only rows that name an edit or a history transition, or stand for composed members' edits (kind `mutation`). Undo and redo are visible through `applied`, `canUndo`, `canRedo`; checkpoints and alternatives have their own lists. The shell's history panel reads the guest's patch and is unchanged (it shows the session's commands).
- `history-listed.py` (applied to live and `gateway-src`; `--check`): `listed_entry`, law `listed_history_is_the_same_live_and_reloaded` with `history-listed.json`.
- Live law: `SCRIPT=history-reload-law.mjs sh jobs-live.sh <folder> <note location> <catalog> <gateway>`.
- Gateway: `gateway-next.sh history-listed <gateway-src>` (queued; `.cache/native-mcp/gateway-history-listed`). Not yet run.

**Draw export.** Reproduced with `export-probe.mjs` (set 2): `artifact:out` exports, `vector:out` (the default port) fails; a `view_get` before it changes nothing. Cause by reading, not yet proven by a run: `drawing_vector_media` needs the scene of a mounted window, which a headless guest never has ("the drawing scene is still preparing"). The reported `unsupportedOwner` is most likely that refusal failing to travel through the media refusal path (`retain_media_submission_refusal`): the real message is hidden. That shared path is NOT changed or verified.
- `draw-vector-export.py` (applied to live; `--check`): without a mounted scene the export prepares its own with `DocumentVectorJob` in finite turns; law `a_drawing_without_a_rendered_window_exports_its_vector_media`. Parse-checked only, not compiled: the second plugin build is its first compile.
- Other users: draw is the only editor whose media export reads a rendered scene (`grep with_visual|still preparing`).
- Open: any media export that refuses may show `unsupportedOwner` instead of its reason. Check by making a port refuse in a native guest test.

## Fixed bounds of the gateway (`🌉️mcp`) and the plugin host (`🔌️plugin/🖥️host`)

Every `const` whose name says budget, limit, maximum, wall, turns, bytes, capacity or wait (160). "above" was taken from the code or its docstring where named; an empty cell means NOT READ. The guest-side constants and `codec-budget-classes.json` are not in this list.

| name | value | place | above |
| --- | --- | --- | --- |
| `INSTANCE_BUSY_MAX_ATTEMPTS` | `3` | mcp/🔀️dispatch:194 |  |
| `AGENT_LANE_PREVIEW_BUDGET_FAULT_CODE` | `"interactive-job.preview-budget"` | mcp/🔀️dispatch/🔌️channel-port:670 |  |
| `SESSION_RECORD_MAX_AGE_MS` | `12 * 60 * 60 * 1000` | mcp/🛰️rendezvous:134 | record ignored |
| `OFFER_MAX_BYTES` | `16 * 1024` | mcp/🛰️rendezvous:287 |  |
| `ADMISSION_PROOF_MAX_BYTES` | `2048` | mcp/🛰️rendezvous:290 |  |
| `SHELL_APPROVAL_TIMEOUT_MS` | `120_000` | mcp/🛡️policy/🙋️approval-coordinator:15 | refuse |
| `SHELL_APP_COMMAND_TIMEOUT_MS` | `60_000` | mcp/🐚️channel:339 |  |
| `SHELL_INSTANCE_WAIT_MS` | `10_000` | mcp/🐚️channel:345 | wait, then refuse |
| `HUB_JOURNAL_LIMIT_BYTES` | `16 * 1024 * 1024` | mcp/🏠️workspace/🤝️hub-relay:67 | fold into baseline |
| `HUB_SESSION_LIVE_LINK_LIMIT` | `8` | mcp/🏠️workspace/🤝️hub-relay:223 | refuse or release a link (not read) |
| `HUB_RELAY_ACK_WAIT_MS` | `10_000` | mcp/🏠️workspace/🤝️hub-relay:287 | wait, then revert and refuse |
| `SPAWNED_JOB_WALL_BUDGET` | `std::time::Duration::from_secs(600)` | mcp/🏠️workspace/📨️plugin-artifact-channel/💼️spawned-jobs:11 | withdraw jobs, refuse |
| `SPAWNED_JOB_WITHDRAWAL_BUDGET` | `std::time::Duration::from_secs(30)` | mcp/🏠️workspace/📨️plugin-artifact-channel/💼️spawned-jobs:13 | discard instance |
| `DEFERRED_EFFECTS_CEILING` | `256` | mcp/🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router:152 | drop oldest, silent |
| `PREVIEWED_TICKETS_MAXIMUM` | `32` | mcp/🏠️workspace/📨️plugin-artifact-channel/🧱️channel-record:15 | evict oldest |
| `HEADLESS_WORK_FUEL` | `1 << 30` | mcp/🏠️workspace/📨️plugin-artifact-channel/💰️budgets-and-limits:21 | turn yields, continues |
| `HEADLESS_ENCODING_BYTES` | `1 << 24` | mcp/🏠️workspace/📨️plugin-artifact-channel/💰️budgets-and-limits:48 |  |
| `INFERENCE_ALLOCATION_BYTES` | `1 << 30` | mcp/🏠️workspace/📨️plugin-artifact-channel/💰️budgets-and-limits:97 |  |
| `INFERENCE_RECURSION_DEPTH` | `4` | mcp/🏠️workspace/📨️plugin-artifact-channel/💰️budgets-and-limits:100 |  |
| `COMMAND_RESUME_WALL_BUDGET` | `std::time::Duration::from_secs(60)` | mcp/🏠️workspace/📨️plugin-artifact-channel/💰️budgets-and-limits:124 | refuse budget.exceeded and DISCARD the instance |
| `DOCUMENT_LOAD_WALL_BUDGET` | `std::time::Duration::from_secs(210)` | mcp/🏠️workspace/📨️plugin-artifact-channel/💰️budgets-and-limits:139 | stop load, refuse (only without progress) |
| `INSTANCE_CLOSE_WALL_BUDGET` | `std::time::Duration::from_secs(5)` | mcp/🏠️workspace/📨️plugin-artifact-channel/💰️budgets-and-limits:143 | abandon instance |
| `INSTANCE_OPEN_WALL_BUDGET` | `std::time::Duration::from_secs(210)` | mcp/🏠️workspace/📨️plugin-artifact-channel/💰️budgets-and-limits:150 | refuse budget.exceeded, discard instance |
| `DEFERRED_OPEN_WALL_BUDGET` | `std::time::Duration::from_secs(600)` | mcp/🏠️workspace/📨️plugin-artifact-channel/💰️budgets-and-limits:155 | same, for a deferrable call |
| `HUB_DESCRIPTOR_INDEX_MAX_DOCUMENTS` | `4_096` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:5 |  |
| `HUB_SPACE_MEMBERS_MAX` | `4_096` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:8 |  |
| `HUB_VERIFIED_CATALOG_MAX_PACKAGES` | `256` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:10 |  |
| `HUB_VERIFIED_CATALOG_MAX_DESCRIPTOR_BYTES` | `32 * 1024 * 1024` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:12 |  |
| `HUB_BINDING_DIAGNOSTIC_MAX_BYTES` | `4_096` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:14 |  |
| `HUB_BINDING_ID_MAX_BYTES` | `512` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:16 |  |
| `HUB_BINDING_OPERATION_TIMEOUT_MS` | `10_000` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:18 |  |
| `HUB_AUTHORITY_SETTLE_WAIT_MS` | `HUB_BINDING_OPERATION_TIMEOUT_MS` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:25 |  |
| `HUB_NETWORK_BUDGET_SETTLE_WAIT_MS` | `semio_os_services::HTTP_BUCKET_REFILL_IN` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:29 |  |
| `HUB_REFRESH_NETWORK_BUDGET_BYTES` | `16 * 1024 * 1024` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:33 |  |
| `HUB_NETWORK_BUDGET_POLL_MS` | `250` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:36 |  |
| `HUB_REFRESH_RETRY_MAX_MS` | `5_000` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:66 |  |
| `HUB_COMPONENT_ASSET_BYTES_PER_MINUTE` | `u64::MAX` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:86 |  |
| `HUB_COMPONENT_STREAM_FLOOR_BYTES_PER_SECOND` | `256 * 1024` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:95 |  |
| `HUB_COMPONENT_STREAM_RETRY_MAX_MS` | `30_000` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:104 |  |
| `HUB_EXECUTION_TARGET_LEASE_BUDGET_BYTES` | `64 * 1024` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:110 |  |
| `CANONICAL_CHECKPOINT_RESOURCE_MAX_TEXT_BYTES` | `6 * 1024 * 1024` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:114 |  |
| `CANONICAL_CHECKPOINT_RESOURCE_METADATA_MAX_BYTES` | `16 * 1024` | mcp/🏠️workspace/🔗️remote/📏️binding-limits:116 |  |
| `HUB_UNAVAILABLE_DETAIL_MAX_CHARS` | `512` | mcp/🏠️workspace/🔗️remote/🚨️binding-errors:7 |  |
| `HUB_PAIR_HEADER_MAX_BYTES` | `16 * 1024` | mcp/🏠️workspace/🔗️remote/🧩️pair:19 |  |
| `HUB_PAIR_RECORD_BYTES` | `4 * 1024` | mcp/🏠️workspace/🔗️remote/🧩️pair:21 |  |
| `HUB_PAIR_MAX_VERIFIED_BYTES` | `4 * 1024 * 1024` | mcp/🏠️workspace/🔗️remote/🧩️pair:23 |  |
| `HUB_PAIR_CACHE_MAX_BYTES` | `8 * 1024 * 1024` | mcp/🏠️workspace/🔗️remote/🧩️pair:25 |  |
| `HUB_PAIR_CACHE_MAX_ENTRIES` | `4` | mcp/🏠️workspace/🔗️remote/🧩️pair:27 |  |
| `HUB_PAIR_SCOPE_MAX_BYTES` | `512` | mcp/🏠️workspace/🔗️remote/🧩️pair:29 |  |
| `HUB_INFERENCE_OPERATION_TIMEOUT_MS` | `120_000 + HUB_BINDING_OPERATION_TIMEOUT_` | mcp/🏠️workspace/🔗️remote/💡️inference:40 |  |
| `ACTION_TURNS` | `2` | mcp/🏠️workspace/🚪️io/🔤️json:39 |  |
| `HEAD_OPEN_LIMIT_MILLISECONDS` | `2_000` | mcp/🏠️workspace/📇️head-schedule:15 | defer head build to close |
| `HEAD_CLOSE_LIMIT_MILLISECONDS` | `5_000` | mcp/🏠️workspace/📇️head-schedule:17 | give up the head |
| `FUEL` | `32_000_000_000` | mcp/🏠️workspace/🧊️compiled-components:278 | compile refused |
| `WALL` | `std::time::Duration::from_secs(1_800)` | mcp/🏠️workspace/🧊️compiled-components:280 | compile refused |
| `COMPONENT_HASH_CHUNK_BYTES` | `4 << 20` | mcp/🏠️workspace/🧊️compiled-components:359 |  |
| `ISOLATED_COMPILE_TEST_BYTES` | `"SEMIO_ISOLATED_COMPILE_BYTES"` | mcp/🏠️workspace/🧊️compiled-components:489 |  |
| `PREVIEW_BYTES` | `480` | mcp/🏠️workspace/🧩️artifact-app-frames/🔎️projection:300 |  |
| `PROBE_STORE_CLOSE_MAXIMUM_STALLED_TURNS` | `20_000` | mcp/🏠️workspace/🔬️probe-document:310 |  |
| `DEFERRABLE_CALL_WAIT` | `std::time::Duration::from_secs(20)` | mcp/🖥️ui:304 | answer with a job handle |
| `JOB_EVENT_JOURNAL_CAPACITY` | `256` | mcp/🖥️ui/📋️job-registry:119 | drop oldest row |
| `JOB_CAPACITY` | `1024` | mcp/🖥️ui/📋️job-registry:125 | evict oldest settled |
| `JOB_RESULT_BYTES` | `1 << 28` | mcp/🖥️ui/📋️job-registry:128 | evict oldest |
| `RESULT_INLINE_BYTES` | `1 << 18` | mcp/🖥️ui/📄️paged-result:8 | page |
| `RESULT_PAGE_BYTES` | `1 << 18` | mcp/🖥️ui/📄️paged-result:10 | page |
| `RESULT_STORE_BYTES` | `1 << 29` | mcp/🖥️ui/📄️paged-result:12 | evict oldest |
| `SHELL_COMMAND_TIMEOUT_MS` | `4_000` | mcp/🖥️ui/🪢️shell-command-dispatch:30 | refuse |
| `UNANSWERED_CAPACITY` | `16` | mcp/🖥️ui/🪢️shell-command-dispatch:87 | evict oldest |
| `EXPORT_CALL_WALL` | `std::time::Duration::from_secs(225)` | mcp/🗿️artifact:113 | refuse budget |
| `HTTP_CONNECTION_CAPACITY` | `64` | mcp/🚚️transport/🔁️http-transport-state:27 | 503 refusal |
| `HTTP_HEADER_CAPACITY` | `64` | mcp/🚚️transport/🔁️http-transport-state:29 |  |
| `HTTP_HEADER_BYTES` | `65_536` | mcp/🚚️transport/🔁️http-transport-state:31 |  |
| `HTTP_REQUEST_LINE_BYTES` | `4_096` | mcp/🚚️transport/🔁️http-transport-state:33 |  |
| `HTTP_HEADER_NAME_BYTES` | `64` | mcp/🚚️transport/🔁️http-transport-state:35 |  |
| `HTTP_HEADER_VALUE_BYTES` | `8_192` | mcp/🚚️transport/🔁️http-transport-state:37 |  |
| `HTTP_PATH_BYTES` | `2_048` | mcp/🚚️transport/🔁️http-transport-state:39 |  |
| `HTTP_REQUEST_BYTES` | `1_048_576` | mcp/🚚️transport/🔁️http-transport-state:41 |  |
| `HTTP_RESPONSE_BYTES` | `1_048_576` | mcp/🚚️transport/🔁️http-transport-state:43 |  |
| `HTTP_IO_PAGE_BYTES` | `16_384` | mcp/🚚️transport/🔁️http-transport-state:45 |  |
| `BRIDGE_OPENING_DEADLINE_MS` | `10_000` | mcp/🚚️transport/🔁️http-transport-state:51 | close socket |
| `HTTP_CAPACITY_REFUSAL` | `b"HTTP/1.1 503 Service Unavailable\r\nCo` | mcp/🚚️transport/🔁️http-transport-state:55 |  |
| `WEBSOCKET_FRAME_BYTES` | `1_048_576` | mcp/🚚️transport/🔁️http-transport-state:61 |  |
| `CAPACITY` | `256` | mcp/🚚️transport/🧾️http-surface:222 |  |
| `ELICITATION_TIMEOUT_MS` | `120_000` | mcp/🚚️transport/🙋️elicitation:178 | close the lane |
| `DEFAULT_MAX_TOKENS` | `4096` | mcp/🧠️context/🔭️context-resolve:9 |  |
| `HARD_MAX_TOKENS` | `32768` | mcp/🧠️context/🔭️context-resolve:11 |  |
| `INFERENCE_RESPONSE_MAX_BYTES` | `64*1024` | mcp/💡️inference/🧾️opaque-json:5 |  |
| `INFERENCE_MAXIMUM_EXACT_INTEGER` | `9_007_199_254_740_991` | mcp/💡️inference/💰️server-budgets:8 |  |
| `INFERENCE_MAXIMUM_WORK_UNITS` | `1 << 40` | mcp/💡️inference/💰️server-budgets:15 |  |
| `INFERENCE_MAXIMUM_ELAPSED_MILLISECONDS` | `24 * 60 * 60_000` | mcp/💡️inference/💰️server-budgets:21 |  |
| `RETAINED_MAXIMUM` | `u32::MAX as usize` | mcp/💡️inference/💰️server-budgets:31 |  |
| `INFERENCE_MAXIMUM_RETAINED_POLICY` | `RetainedCloneGrant { maximum_items: RETA` | mcp/💡️inference/💰️server-budgets:38 |  |
| `INFERENCE_SHORT_WAIT_MILLISECONDS` | `2_000` | mcp/💡️inference/💰️server-budgets:41 | answer with a job handle |
| `INFERENCE_PAGE_MAX` | `100` | mcp/💡️inference/🛠️tools-and-resources:12 |  |
| `INFERENCE_JOB_EVENT_PAGE_MAX_ITEMS` | `64` | mcp/💡️inference/💼️jobs/📡️hub-wire:16 |  |
| `INFERENCE_REQUEST_MAX_BYTES` | `64*1024` | mcp/💡️inference/💼️jobs/📡️hub-wire:108 |  |
| `INFERENCE_JOB_MAX_LIFETIME_MS` | `120_000` | mcp/💡️inference/💼️jobs/📡️hub-wire:110 |  |
| `INFERENCE_EVENT_PAGE_MAX_ITEMS` | `64` | mcp/💡️inference/💼️jobs/📡️hub-wire:112 |  |
| `INFERENCE_INFLIGHT_CAPACITY` | `32` | mcp/💡️inference/💼️jobs/📡️hub-wire:116 |  |
| `HANDLE_CAPACITY` | `4096` | mcp/🎫️handles:173 | evict first expiring |
| `IDEMPOTENCY_CAPACITY` | `4096` | mcp/🎫️handles:323 | evict first expiring |
| `IDEMPOTENCY_WAIT_SLICE` | `std::time::Duration::from_millis(25)` | mcp/🎫️handles:326 |  |
| `SEARCH_PAGE_MAX` | `100` | mcp/🧭️discovery-tools:40 |  |
| `INFERENCE_PROGRESS_MAX_CURSOR` | `9_007_199_254_740_991` | mcp/🧬️schema/🧭️core-and-mutation-tool-schemas:5 |  |
| `ARTIFACT_ID_MAX_LENGTH` | `128` | mcp/🧬️schema/📄️artifact-tool-schemas:9 |  |
| `BRIDGE_APP_FRAMES_MAX_BYTES` | `16_777_216` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:47 |  |
| `BRIDGE_APP_FRAMES_MAX_ITEMS` | `4096` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:50 |  |
| `BRIDGE_PENDING_APP_FRAMES_MAX` | `64` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:53 |  |
| `BRIDGE_PENDING_SHELL_RESULTS_MAX` | `64` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:56 |  |
| `BRIDGE_AGENT_INBOX_MAX_ITEMS` | `64` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:68 | drop oldest |
| `BRIDGE_OUTBOX_MAX_ITEMS` | `64` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:70 |  |
| `BRIDGE_OUTBOX_MAX_BYTES` | `1_048_576` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:72 |  |
| `BRIDGE_BROADCAST_MAX_RECIPIENTS` | `64` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:74 |  |
| `BRIDGE_BROADCAST_MAX_BYTES` | `BRIDGE_OUTBOX_MAX_BYTES * BRIDGE_BROADCA` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:76 |  |
| `BRIDGE_OUTBOX_PAGE_BYTES` | `16_384` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:78 |  |
| `BRIDGE_OUTBOX_MAX_PAGES` | `BRIDGE_OUTBOX_MAX_BYTES.div_ceil(BRIDGE_` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:80 |  |
| `BRIDGE_BROADCAST_MAX_PENDING` | `64` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:82 |  |
| `BRIDGE_RETIREMENT_MAX_PENDING` | `256` | mcp/🧵️bridge/🪢️session/🆔️connection-identity-and-limits:84 |  |
| `BRIDGE_INBOUND_PAGE_BYTES` | `16_384` | mcp/🧵️bridge/🔍️shell-decode-cursor:7 |  |
| `BRIDGE_INBOUND_MAX_BYTES` | `1_048_576` | mcp/🧵️bridge/🔍️shell-decode-cursor:9 |  |
| `BRIDGE_INBOUND_MAX_PAGES` | `BRIDGE_INBOUND_MAX_BYTES.div_ceil(BRIDGE` | mcp/🧵️bridge/🔍️shell-decode-cursor:11 |  |
| `BRIDGE_INBOUND_MAX_ITEMS` | `256` | mcp/🧵️bridge/🔍️shell-decode-cursor:13 |  |
| `BRIDGE_INBOUND_MAX_RANGES` | `1_280` | mcp/🧵️bridge/🔍️shell-decode-cursor:15 |  |
| `BRIDGE_INBOUND_MAX_FIELD_BYTES` | `BRIDGE_INBOUND_MAX_BYTES` | mcp/🧵️bridge/🔍️shell-decode-cursor:17 |  |
| `AGENT_CONVERSATION_MAX_TEXT` | `2_048` | mcp/🧵️bridge/📥️gateway-to-shell:55 |  |
| `DELEGATED_CREDENTIAL_MAX_BYTES` | `16 * 1024` | mcp/🤖️agent-credential:8 |  |
| `JOB_STEP_ATTEMPT_WALL_US` | `semio_framework_trace::INTERACTIVE_STEP_` | host/🧵️shard/🌀️shard-loop-registry-and-pump:363 |  |
| `JOB_STEP_MAXIMUM_CROSSINGS` | `64` | host/🧵️shard/🌀️shard-loop-registry-and-pump:366 |  |
| `WIRE_MAXIMUM_JOBS` | `4096` | host/🧵️shard/💼️spawned-job-ledger:177 |  |
| `WIRE_MAXIMUM_KIND_BYTES` | `256` | host/🧵️shard/💼️spawned-job-ledger:178 |  |
| `SHARD_TURN_ADMITTED_JOBS_MAXIMUM` | `1_024` | host/🧵️shard/📨️shard-frame-and-budget-bridge:233 |  |
| `PIPE_READ_BYTES_PER_POLL` | `64 * 1024` | host/🧵️shard/🚚️process-transport:31 |  |
| `MAX_FRAME_BYTES` | `16 * 1024 * 1024` | host/🧵️shard/🚚️process-transport:33 |  |
| `JOB_REPLAY_SEED_PAGE_BYTES` | `semio_framework_actor::JOB_REPLAY_PAGE_B` | host/🧵️shard/📄️fixed-replay-seed:6 |  |
| `JOB_REPLAY_KIND_PAGE_CAPACITY` | `16` | host/🧵️shard/📄️fixed-replay-seed:8 |  |
| `JOB_REPLAY_INPUT_PAGE_CAPACITY` | `semio_framework_actor::JOB_REPLAY_RECORD` | host/🧵️shard/📄️fixed-replay-seed:10 |  |
| `JOB_REPLAY_CHECKPOINT_PAGE_CAPACITY` | `semio_framework_actor::JOB_REPLAY_RECORD` | host/🧵️shard/📄️fixed-replay-seed:12 |  |
| `JOB_REPLAY_SEED_SLOT_CAPACITY` | `SHARD_DEFERRED_ITEMS` | host/🧵️shard/📄️fixed-replay-seed:14 |  |
| `JOB_REPLAY_REFUSAL_SLOT_CAPACITY` | `512` | host/🧵️shard/📄️fixed-replay-seed:41 |  |
| `JOB_REPLAY_SEED_PROCESS_PAGES` | `semio_framework_actor::JOB_REPLAY_PROCES` | host/🧵️shard/📄️fixed-replay-seed:43 |  |
| `SHARD_DEFERRED_ITEMS` | `256` | host/🧵️shard/🚦️deferred-owner-ring:13 |  |
| `SHARD_DEFERRED_BYTES` | `16 * 1024 * 1024` | host/🧵️shard/🚦️deferred-owner-ring:15 |  |
| `SHARD_FRAME_MAX_BYTES` | `SHARD_DEFERRED_BYTES` | host/🧵️shard/🚦️deferred-owner-ring:17 |  |
| `CAPACITY` | `64` | host/🔀️post-turn-relay/🏠️native/🗂️origin-registry.rs:7 |  |
| `STAGE_TURNS` | `1024` | host/🔀️post-turn-relay/🏠️native/🌱️projection.rs:35 |  |
| `MAXIMUM_SLICES` | `8` | host/🔀️post-turn-relay/🎟️unit/📄️byte-view.rs:3 |  |
| `MAXIMUM_GUEST_TABLE_ELEMENTS` | `1 << 18` | host/🔧️engine:75 |  |
| `MAXIMUM_GUEST_CORE_CONTEXT_BYTES` | `16 << 20` | host/🔧️engine:76 |  |
| `MAXIMUM_GUEST_COMPONENT_CONTEXT_BYTES` | `32 << 20` | host/🔧️engine:77 |  |
| `COMPILE_BASE_BYTES` | `256 * MIB` | host/🔧️engine/🔒️compile-admission/🔋️memory:6 |  |
| `ROUTER_EFFECT_ADMISSION_TURNS` | `4_096` | host/⚡️effects/🌉️router-effect-handler-and-jobs:300 |  |
| `ROUTER_EFFECT_CLOSE_TURNS` | `65_536` | host/⚡️effects/🌉️router-effect-handler-and-jobs:302 |  |
| `LANE_DEADLINE_CEILING_MS` | `[2_000, 5_000, 30_000, 120_000]` | host/⚡️effects/🆔️actor-registries-and-envelope-injector:134 |  |
| `COMPLETION_MAILBOX_MAX_BYTES` | `1_000_000` | host/⚡️effects/🆔️actor-registries-and-envelope-injector:195 |  |
| `CAPACITY` | `8` | host/🧭️routers/📮️plugin-call/🔒️recovery.rs:6 |  |
| `GUEST_CODEC_BUDGET` | `semio_framework::kernel::Budget { retain` | host/🧬️component-codec:15 | typed budget fault |
| `PENDING_PAGES` | `1024` | host/🎭️guest-runtime/💼️job-crossing:16 |  |
| `LANE_DEADLINE_CEILING_MS` | `[2_000, 5_000, 30_000, 120_000]` | host/📥️imports:268 |  |
| `CHUNKED_OUTPUT_MAXIMUM_BYTES` | `1<<30` | host/🔔️wake/📃️policy:35 | pieces dropped, decode fails later |
| `ESCROW_WORD_BYTES` | `48+32*23*8` | host/🔔️wake/📃️policy/📥️operation/🪙️guest/🌱️history.rs:16 |  |

To correct first (they end a call or lose the instance on size or slowness, not on a fault): `COMMAND_RESUME_WALL_BUDGET` (discards the instance), `INSTANCE_OPEN_WALL_BUDGET`, `EXPORT_CALL_WALL`, the `interpreted` codec class, `DOCUMENT_LOAD_WALL_BUDGET`; and the two silent ones, `DEFERRED_EFFECTS_CEILING` and `CHUNKED_OUTPUT_MAXIMUM_BYTES`.

## en1990: printing runs out of the codec budget

Measured: `artifact_state` of the EMPTY document takes 150 s and ends `BUDGET_EXCEEDED` (document-json, schema, action; undo blocked). Size is not the cause: the interpreted guest is that slow on a 1 KB document. That speed is the fault to fix (profile with `SEMIO_GUEST_PROFILE=1`); the budget change only stops the client limit from deciding it.
- `codec-deadline.py` (live and `gateway-src`, `--check`): `artifact_state` answers as a job after 20 s; a deferrable print gets the `job` class (600 s); a document above `maximumInputBytes` (4.5 MB) is refused at once with both numbers. NOT done: a no-progress stall check (the wall is still a fixed duration) and a law with three sizes on a guest; only the class arithmetic vectors cover it. Harnesses that read `artifact_state` must follow the job handle.
- Not compiled. It goes into the queued `history-listed` gateway build, which takes `gateway-src` when its turn comes.

## Design B, jobs part (state at start)

- Scope 1 (compile `store-b`: history, ledger, sync-tests-2): `store-b-check.sh <name>` (folders `t/night`, `b/night`), logs `🗑️generated/store-b/`.
- Scope 2 written, not applied, not compiled: `window-guest/apply.py` (`--root`, `--check`; 17 files): `HistoryHeadHorizon.omitted`, `HistoryHeadState::window()`, chain seeding through `open_from_head(covered, snapshot, window)`, a windowed store refuses history-moving commands and remote ingest with `history.windowed` (EN, DE), never re-derives from the partial log, writes no head. Apply it after scope 1 is green.
- Still open after it: the guest's `history_get`/history patch on a windowed store must also answer `history.windowed` (plugin); the load laws (equal state, ids, undo/redo/history_get; damaged head; units at 0/1/7/32/300).
- 06:xx Window rule changed by the store agent (coordinator): head v2 also carries `log_omitted` and `redo_chain`, a window may carry `except`/`then`/`redo`. NOT built yet. `window-guest/apply.py` implements the applied-only rule (window only for a history without except/then/redo); confirmed to store in that order: compile green, apply, then the extension with six laws (after undo; undo+new edit; undo+redo; undone edit before and one inside the window; reordered edit; alternative). Needs: redo seed/count in the ledger accumulator and the omitted `except`/`redo` ids kept by the store for the next head.
- Agreed with ac663bc46dc36ca87: jobs also writes "replacement takes over hydration's result" (snapshot + applied count in the Envelope output, used by 🚪️ingress when no persisted head; only when replay recorded no error message). After the head step is green.

## Replacement take-over: not written (premise withdrawn)
- ac663bc46dc36ca87 measured: Envelope hydration runs no replay, so there is no replayed snapshot to take over; the initializer's Fold is the only replay. Replacement units 1,014 / 7,707 / 57,638 for 0/1/7 edits. No per-phase split yet.
- Checks any later shortcut must keep (store agent): schema and document id bound; per-edit field bound and duplicate id; owners/catalog/genesis; causal DAG seeds with sequence/timestamp; supersession fold; applied/redo ids exist and checkpoint; messages, rebased inverses, unit flags; digests into the revision accumulator; generation+1.
- The path that already skips Fold is `open_from_head` (needs a saved head); it still computes the digests per edit.
- store-b and its 12 red tests: owned by the store agent (a6caca57115d75e5c).

## Digest correction (one unit = one buffer), 2026-12-24
- `digest-bulk/apply.py --root` (width 512; oracle `gen-fixture.py`, law `law.rs`): record digest and effective digest. In final-src and final-source.sh. Native: canonical-json 14/14 (`🗑️generated/digest-bulk/d2.log`); ledger 12/13, the red one (`original_edit_id_hash_obeys_one_unit_and_independent_corpus`) is also red in store-b without this change.
- Units over the law's whole fixture: width 64 → 4,048; 512 → 716; 4,096 → 308. Its elapsed times include per-unit test allocations and are not a CPU measurement. 512 kept: for a 3.3 KB edit 4096 would save about 12 more units for an 8x larger stack buffer.
- Expected per edit: the two passes of 3.3 KB drop from about 6,600 units to about 14. Not yet measured live or on a real note.
- Other one-byte-per-step loops, not changed: `🧩️composition/🚪️open/📜️history` (+ dictionary) retained input, `🧩️composition/🚪️open/🌱️genesis` frame hash (composed documents, load); `🧵️canonical-edit/🪪️source-identity` (group identity); `🧵️operation-wire` hex path and replacement pack-value; plugin genesis cursor (already batched per turn).
- Note build: `build-one.sh note <final-src> digest` queued with NATIVE_NEXT=0; model in `.cache/native-mcp/local-models-digest`.
