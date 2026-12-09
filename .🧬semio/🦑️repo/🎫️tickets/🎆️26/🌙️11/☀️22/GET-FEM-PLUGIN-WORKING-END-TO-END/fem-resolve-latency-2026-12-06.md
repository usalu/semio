# FEM Re-Solve Latency After an Edit, Static Analysis, 2026-12-06

Read-only code reading, nothing was run or measured. Statements marked HYPOTHESIS are not confirmed by a trace.
Paths below are relative to `C:\semio\`; `S2D` = `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session`, `OSMOD` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

## Answer in short

1. The re-solve is a framework **job**, `FEM2D_MOUNTED_JOB_KIND` (`MountedBoundedJob`), spawned by the guest as `Effect::SpawnJob { placement: JobPlacement::Isolated }` and stepped from **host JS** via `stepJob` calls on the same actor wasm instance. It is cooperative (fuel, deadline, yields), not one long call. It is not the in-guest process worker pool and not a separate worker.
2. Bounded per step: 8 ms wall (`SESSION_STEP_CEILING_MS`), at most 65 536 session units per step, plus the host budget of 100 ms and 50 M fuel per `stepJob`. The job as a whole runs to completion over many steps.
3. HYPOTHESIS (best fit, not proven): the actor is not blocked. The UI is not refreshed because nothing asks the guest for a UI turn while the job runs. The FEM job never reports progress to the host, and the one UI refresh trigger left is the job terminal, which fires at about 22 s. That also explains why no `turn phase` lines print: `stepJob` is not a reactor `poll`.
4. Fix: make the job report progress and let the host refresh while it runs, move the job drive to a lower lane with lane hand-back points, shrink per-unit overhead (the numerics are only 24 PCG iterations), and long term make the job movable to its own shard through its existing checkpoint/replay seam.

## 1. Where the solve runs

Chain from document change to results:

- `S2D/💼️job-bridge-and-live-mount/🦀️.rs`:
  - `prepare_snapshot_admission` (line 220, called through `mounted_job_prepare_snapshot_read` from `OSMOD/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs:218`, `pending_effects`) runs a bounded census of the snapshot, reserves a shell and credit, and records a `PendingAdmission`.
  - `reconcile` (line 403) then emits `Effect::SpawnJob { job, kind: FEM2D_MOUNTED_JOB_KIND, input: encode_input(shell, identity), placement: JobPlacement::Isolated }` and cancels the superseded generation with `Effect::CancelJob`.
  - `initialize` (line 160) registers the kind through `register_bounded_job_kind`; `mounted_job_admit` (line 120) admits it.
- Host half: `OSMOD/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts`, `driveSpawnedJob` (line 229): `startJob` once, then loops `stepJob(actorId, job, jobStepBudget)` in batches of `PLUGIN_JOB_STEPS_PER_YIELD = 32` inside `serializeCommandIngressForActor(actorId, ...)`, until the guest answers `done` or `failed`.
  - Relayed through `🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/📨️message-handler/🟦️.ts` (`case "stepJob"`) to `actor.api.stepJob` in the component bridge, then `step_job_*` in `OSMOD/🔌️plugin/⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs`.
- Job body: `MountedBoundedJob::step` (`S2D/💼️job-bridge-and-live-mount/🦀️.rs:17`) calls `MountedState::step` (`S2D/🔁️mounted-state-step/🦀️.rs:11`), a stage machine:
  `PrepareGraph, Graph, PrepareDomain, Mesh, BuildModel, RetireRegion, PrepareAssembly, Assembly, BuildLoads, BuildCsr, PreparePcg, Pcg, RecoverReactions, SyncPcgVisual, (PrepareBuckling, Eigen), CommitReady, PublishFinalVisual`.
- The solver is `PcgJob` (symmetric Gauss-Seidel preconditioned CG) in `✏️s/🔨️modules/🏗️fem/⚙️engine/🔢️sparse/🔁️pcg/`, driven by `stage_pcg` (`S2D/🔁️mounted-state-step/🦀️.rs:404`). The caption `Converged · 24 / 512` is `PcgJob::visual_progress()` = (iteration, `max_iter`, residual, tol, converged). `max_iter = max(n, 512)` (`🌱️construction-and-restore/🦀️.rs:~221`). So the solve itself is 24 iterations of a system with at most a few hundred unknowns: the numerics are negligible, the wall time is orchestration cost.
- The in-guest process worker pool is a different mechanism: `pump_process_worker_pool` (`OSMOD/🔌️plugin/⚛️reactor/🔄️turn/🧊️cold-pair-loads-and-process-pool/🦀️.rs:169`, 2 ms wall and 64 pumps per turn on wasm) serves retained command steps, not this job.
- `JobPlacement::Isolated` is documented as "its own pooled actor" (`🧰️framework/🔨️modules/🎠️kernel/🦀️.rs:488`), but this job reads the thread-local `MOUNTED` registry of the spawning instance (`mounted_job_admit`) and `driveSpawnedJob` steps the SAME `actorId`. So it runs on the actor worker, interleaved with that actor's turns, and shares its command-ingress lane.

## 2. Bounded or run to completion

Cooperative at every level:

- `MountedBoundedJob::step` loops `state.step(cx)` for at most `SESSION_UNITS_PER_STEP = 65_536` units and until `SESSION_STEP_CEILING_MS = 8` ms elapsed or `cx.should_yield()` (`S2D/🪪️session-constants-and-owner-catalog/🦀️.rs:55-57`).
- `StepContext::should_yield` = `fuel_exhausted() || deadline_exceeded()` (`🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs:718`); `deadline_exceeded` is true when no clock is bound. `INTERACTIVE_STEP_CEILING_US = 8000` (`🧰️framework/🔨️modules/⏱️trace/📏️ceilings-and-diagnostics/🦀️.rs:9`).
- Every stage consumes fuel (`cx.consume_fuel`). `PcgJob::run` advances in chunks of at most `PCG_UNITS_PER_CHUNK = 1024` and re-reads clock, fuel and cancellation per chunk (`🏁️run-and-entry/🦀️.rs:43-52`). When the job publishes, `batch_units` is **1** (`🌱️construction-and-restore/🦀️.rs:222`), so each session unit advances one scalar op through the full job and ledger machinery. HYPOTHESIS: this per-unit overhead, times mesh, assembly and CSR stages, is what turns a 24-iteration solve into 13 to 20 s.
- Host budget per `stepJob`: `DEFAULT_SHARD_BUDGET = { fuel: 50_000_000, wallMs: 100, ... }` (`🧰️framework/🔨️modules/🎭️actor/🧵️shard-runtime/🟦️.ts:46`), i.e. the guest ceiling (8 ms) is the effective bound. One lane admission is 32 steps, roughly 260 ms of actor time.
- Cancellation exists: `step` cancels when `supersede_epoch` or `commit_authority_matches` no longer match (`S2D/🔁️mounted-state-step/🦀️.rs:12-16`), and the reconcile emits `Effect::CancelJob` for the replaced generation.
- No code path was found where the solve runs to completion in one synchronous call.

## 3. Why the panel changes only when the solve completes

Observed facts that constrain it: model slot rev3 acked at 7.7 s; zero guest `turn phase` lines from 7.7 s to 22.8 s; inspection value and results caption change in the same second; main thread responsive.

- No trace lines is expected while a job runs: `[TRACE] turn phase ...` is printed only by reactor turns (`trace_turn_phase_retention`, `OSMOD/🔌️plugin/⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs:36`, called from `🌀️poll-kernel-turn`). `stepJob` runs `BoundedJob::step`, not `poll`. So silence means "no UI/poll turn ran", not "the actor was blocked for 15 s". Each `stepJob` is at most 8 ms of guest work.
- HYPOTHESIS, fits the same-second change: nothing requests a UI turn while the job runs.
  - `MountedState::progress()` discards its label and always returns `JobStep::Running(None)` (`S2D/🗂️mounted-state-and-preparation/🦀️.rs:271`). Only the PCG preview and checkpoint pages could carry bytes, and with `batch_units = 1` and `publishes` they are rare.
  - In `driveSpawnedJob`, `progressed.value` is set only when `last.progress.byteLength > 0`. `publishSpawnedJobProgress`, the only trigger of `subscribeSpawnedJobProgress` listeners (the ShellHost refresh, `🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts:179`), therefore never fires (it is also throttled to `PLUGIN_JOB_PROGRESS_REFRESH_MS = 120` and held back by `4 x` lane wait).
  - `requestIsolatedJobUiPoll` every 128th step only increments a token. `takeIsolatedJobUiPoll` has no consumer in the framework or the FEM plugin (only re-exports in `PluginRuntime/🟦️.tsx:255-275`), so it is a no-op for FEM.
  - The first guaranteed refresh is `publishSpawnedJobTerminal` after `deliverJobCompletion`. That matches both the inspection field and the results caption updating at about 22.8 s.
- Secondary contributors, not proven to be dominant:
  - `driveSpawnedJob` enqueues on the default `Interactive` lane (`serializeCommandIngressForActor(actorId, run)` with no lane), the same lane as commands. UI refreshes (`serializeUiRefreshForActor`, `🧩️module-loader/🟦️.ts:281`) are `UserVisible`, strictly lower in `LANE_ORDER` (`🎭️actor/🧵️turn-scheduler/🟦️.ts:65`, `📬️mailbox`). A refresh that is waiting loses to every re-enqueued Interactive batch whenever both are queued at the same time.
  - `driveSpawnedJob` never calls `drainIngressBoundaryRunsV1` between steps, unlike `commitReservedToolJobWhileSerialized` (line ~313). Calls admitted "beside" the lane holder (`runBesideCommandIngressV1`) wait for the whole 32-step batch.
  - Guest side: whether `render_dirty_surfaces` defers the inspection surface until the mounted preparation is ready (`mounted_ui_refresh_pending`, `admit_mounted_refresh` in `projections/🦀️.rs:222-224`) was not established. The inspection panel itself reads only the document snapshot (`S2D/../📌️panels/🔍️inspection/🦀️.rs` has no mounted-state read), so it needs no solve result.
- How to confirm without code changes: the guest-trace recorder (`kind === "guest-trace"` in the shard worker, `FEM_GUEST_TRACE=1`) lists every export call. Expect hundreds of `stepJob` and no `poll` between 7.7 s and 22.8 s. If `poll` calls with `UserVisible` ingress appear but the panel still waits, the gating is guest-side.

## 4. Clean fix

Rules in play: progress and cancellation for every expensive operation, never freeze, ticket tooling and no compatibility layers.

1. Progress to the host (smallest change, highest value). Replace `MountedState::progress` with real progress output (stage, completed/total, residual) emitted at a throttled cadence as `JobStep::Running(Some(bytes))`, using the existing preview mechanism (`PcgPublicationKind::Preview`, `StepContext::next_preview_sequence`, `ProgressEvent::PreviewPatch`). The host side already turns that into `publishSpawnedJobProgress` and a ShellHost refresh. Additionally make `driveSpawnedJob` request a refresh on a wall cadence for any running job, independent of payload, so a job that forgets progress is still visible. Remove the dead `takeIsolatedJobUiPoll` token path or give it a consumer.
2. Decouple model publication and inspection from the solve. The model slot commit must render the model and inspection surfaces on its own turn (a `UserVisible` refresh requested by the commit, not by job completion). The solve then only publishes results surfaces. Add a law: edit, then the inspection value is visible in the DOM before the job reports `done` (browser: assert on the first refresh after `Commit` ack).
3. Lane and hand-back. Drive spawned FEM jobs on `Background` (or `UserVisible` at most, never above commands), shrink the batch so one lane admission is about one frame, and call `drainIngressBoundaryRunsV1` between steps so cancellation and refreshes are admitted beside the job. Keep the guest 8 ms ceiling.
4. Cheaper per unit, then chunk by work, not by count. With `publishes`, PCG uses `batch_units = 1`. Chunk the stage machine by measured work (rows of SpMV, element blocks of assembly, mesh refinement steps) so one unit amortises the retained-ledger accounting; keep the checkpoint pages for progress. Target: a 24-iteration solve of a few hundred unknowns in well under a second of guest time. Measure first with the existing `🐍️react-hop-cost-probe.mjs` style probe and `FEM_GUEST_TRACE` counts of `stepJob`.
5. Long term, off the actor thread. The framework already has the seams: `BoundedJob::checkpoint` and `replay_input` (`⚛️reactor/💼️jobs/🔀️migrate`), `JobPlacement::Isolated`/`Exclusive` (own pooled shard, `min(hardwareConcurrency - 1, 4)` shards in `🛰️runtime-singletons`), `PcgPublicationKind::Checkpoint` pages, and the owned worker job session (`🧰️framework/🔨️modules/🧵️job/👷️worker`). The FEM job currently cannot move: its input is only `(shell id, identity)` into a thread-local registry. To move it, the input must be the packed snapshot (`ArtifactPack::encode_pack`, already used by `reset_document_effect`), and the result pages must flow back as payload pages. That makes the solve physically parallel to the UI actor and lets the host cancel by tearing the job shard down.
6. Also remove the misleading doc: `Isolated` placement is documented as its own pooled actor while this job shares the spawning actor's lane.

## Not established

- Actual lane scheduling order during the 15 s window and whether any `poll` ran (needs the guest-trace recorder or `performance` marks around `driveSpawnedJob`).
- Which stage dominates the 13 to 20 s (mesh, assembly, CSR, or PCG unit overhead).
- Whether a guest-side gate (`mounted_ui_refresh_pending`) also delays the inspection surface after the commit.

## Fix applied (2026-12-06, main session)
- Confirmed: `serializeCommandIngressForActor` queues by lane priority (`Interactive` > `UserVisible` > `Background` > `Maintenance`, `🎭️actor/🧵️turn-scheduler`), and `driveSpawnedJob` queued every step batch on the default `Interactive` lane. So each next re-solve batch out-ranked the `UserVisible` drain that renders the committed edit.
- `ISOLATED_JOB_STEP_LANE = "Background"` (`🔌️PluginRuntime/🛰️runtime-singletons/🟦️.ts`). The batch admission in `🚚️handle-turn-drive/🟦️.ts` now passes it. It is wired into `pluginRuntimeTestDependenciesV1`, and the test `fails-before job step batches out-rank the UI drain; passes-after …` is in `🧪️tests/🏁️ui-close-and-job-admission`.
- Browser (`matrix-v3/edit-poll.mjs`, Node X 4 → 5.5, r13): the field shows 5.5 after 4.4 s (before: 18.6 s). The results caption reads `Pending · Previous Results` during the re-solve and converges after about 21 s.
- PluginRuntime suites (`vitest-plugin-runtime.config.mts`): 158/160 pass. The two failures (`hands unfinished actor work to the drain after projecting a retained refresh`, `publishes an asynchronous dispatch picked up by a local-interaction query`) live in suites untouched since 12-03 and do not involve the job drive.
- Still open: the Commit waits about 4 s in command ingress after the Tick, and the re-solve itself takes about 16 s of orchestration for 24 PCG iterations.
