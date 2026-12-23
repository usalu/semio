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
