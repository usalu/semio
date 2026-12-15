# GIS hydration Fold stall: findings (partial, root cause not yet proven)

## What is established

- Item 24 of the trail is maintenance stage 24, the document-archive unit (`MaintenanceUnit::Stage(24)`, the `🪜️maintenance-ladder` archive driver). `24p` means it returned non-empty progress, `24S` means the gate starved it (fewer than `DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS` = 16 loan items left), `D` means another unit was deferred for it.
- Each turn the unit runs about 5 times (loan items 26, 24, 22, 20, 18), then starves. Each run costs 2 items and about 43 fuel. This is the cost of opening one native receiving scope, so the Fold step enters its scope each time and then does no fold work: `fold_job completed=1` never advances.
- The `p` is misleading. In the HydrateParent branch of `advance_document_archive_load` (`🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs`) a hydration `Pending` is always returned as `Progress(copied_items: spent.max(1))`. A step that did nothing therefore looks like progress, burns the item loan and defeats the stall witness.
- `advance_original_fold` (`🏪️store/🧾️document/📜️history/💧️hydration/📥️fold/🦀️.rs`) has three silent non-admission exits that all return `Pending` and charge nothing visible:
  1. `fold_step_quote` returns `Ok(None)`.
  2. `with_native_receiving_quoted` returns `Ok(false)` (about a dozen named `receiving:*` refusals in `🧵️job/⏱️context/🛬️owned/🦀️.rs`).
  3. The scope runs but `HistoryFoldJob::step_original` returns `result: None` (construction quote not admitted, or the work quote of 4097 units, `ORIGINAL_STEP_WORK`, is not admitted; see the `originalStepWork` fixture, where 4096 units perform nothing).
  The observed per-step cost shows exit 2 or 3 is taken, exit 1 is not.
- The `artifact_validate` BUDGET_EXCEEDED is a separate, already-fixed defect: see `native-codec-clock.md`. The codec helper put a 150 s duration into an absolute `deadline_us`. The source is fixed (`guest-document-codec`, `self_issued_budget`), but the running binary predates it.
- Not caused by the Map `ArtifactViewer` cold-replay change: that only affects Map, the trait defaults exist, and Terrain stalls identically.
- The hydration, fold, job-context and receiving code is unchanged versus HEAD; the defect is latent and shows only under the production guest host. Native plugin tests (test app) use large budgets and pass.

## Reproduction harness (no cargo needed)

`/private/tmp/claude-501/s/132346624487/scratchpad/probe/run.py` starts a private copy of the built `semio-os-mcp` (the one in `/var/folders/.../semio-mcp-h40W8k/s-uq6H2a/`), with the same catalog and component-model env as the launcher, then runs `artifact_create s.gis.gisterrain` and `artifact_export`. It reproduces the INTERNAL stall after about 30 s. Only the gis and stdio component models exist, so no non-GIS plugin can be compared.

## Change made (diagnostic, so the next probe names the cause)

- `hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs`: new field `fold_wait: &'static str`; `diagnostic()` now also prints `fold_wait`, the fold job's `original_step_demand(4096)` and `original_step_items()`.
- `hydration/📥️fold/🦀️.rs` (`advance_original_fold`): records which of the three exits was taken and the first `receiving:*` gate name; clears the thread-local silent gate before the scope.
- `🧵️job/⏱️context/🦀️.rs`: new `StepContext::silent_gate_name()`.
- `cargo check -p semio-os-store-document --lib` (prototype, shared, 3 jobs): exit 0 (run `20261214T002039141Z-80520-vgaidb`, 4m21s compile after a long queue behind other agents). It checked the job crate edit too.

## What remains

1. The GIS component (wasm) must be rebuilt from these sources (the launcher hot-swap), then `artifact_export` re-run (use the harness). The error text will carry `fold_wait=...`, which selects the fix:
   - `receiving:quantum-clipped-by-turn-limit`, `receiving:plan-not-ready` and similar mean the fold quote exceeds the scope quantum while the Unfundable check compares only against the turn ceiling; switch the fold to `with_native_receiving_exact` (the plugin job steps already do) and widen the quote with `invocation_extent`.
   - `fold step was not admitted ...` means the 4097-unit work quote loses units to the construction quote (`receive_construction_step_typed`); price those units into `ORIGINAL_STEP_WORK` / `fold_step_quote`.
2. Independently, hydration `Pending` without any real retained progress should not be reported as `copied_items.max(1)` progress, and a silent non-admission that repeats should become a typed refusal once its cause is known.
3. A language-agnostic regression test (fixture next to `🧫️fixtures/🪙️fold-quote/🔣️.json`) driving `advance_original_fold` through a real `StepContext` with production-like quanta is still to be written once the failing axis is known.


## Update: proven axis, fix, tests (this pass)

### Measurement
Rebuilt GIS component (generation `ddf56811747a6e36985e8274`) with the typed `fold_wait` readout, probed `artifact_create` then `artifact_export` for `s.gis.gisterrain` (private server, pre-fix):
`HydrateParent ... fold_job=completed=1 output_ready=false rejection_ready=false step_demand=Ok(copy 4096, depth 5) step_items=1 fold_wait=Ran`, trail `24p` with the item loan falling one per turn.
`fold_wait=Ran` means the receiving scope was admitted and `step_original` returned a result, yet `completed` never advanced: the fold step performed zero work (`with_effect` returned `None`, which `step_original` maps to an empty `Pending`).

### Root cause
`advance_original_fold` opened its receiving scope with `with_native_receiving_quoted` (a soft quote). With a held scope credit the soft quote clamps the scope work to the work on hand (`quote_mode`: `quantum_work.min(body_work)`, pinned by the existing law `a_loaned_scope_clamps_work_...`). The original fold step is indivisible: its body needs the whole `ORIGINAL_STEP_WORK` (4097, the fixture `originalStepWork`: 4096 available performs nothing, 4097 performs). Served less, `OriginalEffectRun::begin` declines, the step is a silent empty `Pending`, and each turn only burns scope setup (items, fuel). The archive ladder then reported that empty turn as progress through `copied_items.max(1)`, which hid the stall until the 30 s ceiling, and the same defect starves every capability that loads a document (`artifact_export`, `action_invoke`, `inference_run`).

### Fix
- `hydration/📥️fold/🦀️.rs`: the fold step, output and rejection receiving scopes use `with_native_receiving_exact` (the whole indivisible need, topped up from fresh stock or waited on); the step quote also carries the reply handoff copy and depth (`invocation_extent`) as the plugin job steps do; typed `FoldWait` (`Ran`, `TurnStock`, `ScopeDeclined`, `StepDeclined`) is kept as a permanent diagnostic; a funded quote that its scope or step declines `FOLD_DECLINE_LIMIT` (3) turns in a row is refused with the typed `fold_declined_error` (`OwnershipLimit`) through the pure `fold_decline_step`.
- `🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs`: a hydration `Pending` now reports its actual spend, no fake `copied_items.max(1)`.
- Removed the provisional string diagnostic and `StepContext::silent_gate_name`.

### Tests
- New test target `fold-law` (`hydration/🧪️tests/🪙️fold-law/🦀️.rs`, registered in the `semio-os-store-document` manifest): the fold quote verdict law (moved here from an unwired file) and `a_funded_fold_quote_declined_by_its_scope_is_refused_after_the_limit_instead_of_retried_forever` over the fixture `🧫️fixtures/🚧️fold-decline/🔣️.json`.
- Third-party validation: `🧪️tests/fold-decline.test.ts` validates the fixture with Ajv (strict, 2020-12 schema) and replays the sequences with an independent reducer.
- Scope law: `the_fold_step_quote_is_served_whole_by_an_exact_scope_and_shrunk_to_nothing_by_a_soft_one` in the job return-budget scope-quote tests (fixture keys `foldStepWork`, `foldHeldWork`, `foldFreshWork`, `foldCopy`).

### Verification
- `repo test-rust semio-os-store-document::fold-law::*` (2 tests): ok.
- `repo test-file fold-decline.test.ts`: 1 pass, 0 fail.
- The scope-quote law lives in `semio-framework-job-return-budget`, which is not a workspace member, so `repo test-rust` refuses it ("requires dev-dependencies and is not a member of the workspace"); it is written but not yet executed.


### Post-fix probe (component generation `aebccfff7ca3876bcd9c9d0c`, build 85 m 27 s, exit 0)
`s.gis.gisterrain`: `artifact_create` SUCCEEDED (3138 bytes); `artifact_export` still ends in the 30 s archive stall, but the fold stage is now passed:
`hydration[phase=AdmitEnvelope ... fold_completed=1 ... fold_job=none fold_wait=Ran]` (before the fix: `phase=Fold fold_completed=0 fold_job=completed=1 output_ready=false`).
The stall is therefore a second, separate defect after the fold: `HydrateParent` runs `24p` passes whose item loan falls by one per pass (21, 20, ... 16) until the archive unit is starved below `DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS` (16, `24S`), and the 30 s wall ceiling expires while the load's reported `completed` (1 of 2) does not move through the envelope admission steps. Hypotheses to settle next: (a) the status `completed` of a pending hydration does not count admission steps, so the status-poll ceiling (`observe_poll`, keyed on `completed`) fires during a legitimately working phase; (b) the turn keeps re-running passes on an unrefilled item loan after it is starved instead of ending so the next turn is granted a fresh loan. Neither is proven yet; each needs a diagnostic build (about 85 minutes).

## Update: second stall (envelope admission) judged by code reading

Hypothesis (a), confirmed as a real defect. Hydration `progress()` counted only `fold_completed + record_index`. During `Phase::AdmitEnvelope` (the open-ended body admission, one `admit_document_next` step per pass) neither moves, so the status `completed` stayed at 1 of 2 while every pass made real admission progress. `ArchiveStallTracker::observe_poll` keys on `completed` and expires after 30 s or 64 polls of an unchanged value, which contradicts its own law ("real progress of any kind restarts the wait"). Fix: `admit_steps` counter on the hydration, `hydration_progress(high_water, fold, record, admit_steps, history_total, admitting)` as a pure monotone law (completed counts admission steps; total stays above completed while admitting). Law test `fold-law::envelope_admission_steps_move_the_reported_progress_and_never_read_as_finished` (passes) over the fixture `🧫️fixtures/📈️hydration-progress/🔣️.json`, validated by an independent Ajv-schema plus reimplemented-reducer oracle `🧪️tests/hydration-progress.test.ts` (passes).

Hypothesis (b), not a defect. The trail of the post-fix probe shows one turn: loan 21 items, six archive passes of 41 fuel each (each `24p`, one item per pass), then at 15 items `24S`. `maintenance_ladder_unit_step` returns no item progress on the starved pass, and `maintenance_ladder_step` returns `Progress(spent)` on that, so the turn does end; the next turn gets a fresh loan and its first archive progress clears the turn wait. The loan drain 21 to 16 is the designed per-turn step budget, not a spin. No change made.

gismap (post-fold-fix generation aebccfff...): create ok, export reached `Running 118/120` and then `BUDGET_EXCEEDED: the document load did not settle its cancel within its wall budget (348 polls in 199 s)`. The 118/120 is the same shape (records done, admission remaining, reported flat), so it is expected to be covered by the same progress fix; verified by the rebuild below.

## Probe on generation e456e332bbb7069aa70ca90c (admission-step progress fix)

- s.gis.gisterrain: create SUCCEEDED. export INTERNAL "document archive load made no progress for 30045917us ... starved on items": `phase=Fold`, `fold_job=completed=1 output_ready=false`, `fold_wait=Ran`, progress 1/2. Trail: six archive passes of 43 fuel, loan 26 down to 14 (2 items per pass), each `24p`, then `24S`. So the fold step does run (exact scope admitted, work done) but the reported `completed` stays flat, and the status-poll ceiling fires.
- s.gis.gismap: create SUCCEEDED. export BUDGET_EXCEEDED "document load did not settle its cancel within its wall budget (342 polls in 195 s, last status Running 118/120)".
- action_invoke/undo/redo/validate/inference: not reached (export fails).
- Cause of the new stall: the same defect class as before, in the Fold phase. A fold unit is many turns; `job.completed()` counts finished units only, so turns that ran are invisible in the status `completed`.
- Fix: the hydration counter is generalized to `open_steps` (fold turns that ran plus envelope admission steps); `hydration_progress(...)` takes `open_ended = phase in {Fold, AdmitEnvelope}` so `total` stays above `completed` while either runs. Fixture renamed (`steps`, `openEnded`); tests `fold-law::open_phase_steps_move_the_reported_progress_and_never_read_as_finished` and `hydration-progress.test.ts` pass. A fold that keeps running without ever finishing is still bounded by the host's load wall, and a fold that stops running is refused after `FOLD_DECLINE_LIMIT`.

## Code-reading pass over the load path after the fold (no compiler used; build6 cancelled and restarted as build7 to include it)

(i) Progress that does not move the reported `completed`. Every phase after Fold (AdmitInitializationCatalog, BindGenesis, AdmitEnvelope, cursor builds, edit decode, change/checkpoint/alternative/pin hydration, replay, targets, seeds, retirement, close) returned `Pending(self.progress())` with only `record_index` and the fold unit count feeding `completed`. Fix, general instead of per site: `RetainedPersistedDocumentHydration::step` now wraps the phase dispatch (`step_phase`) and counts the step in `open_steps` when it consumed retained items or fuel (`hydration_step_ran`, fixture rows `ran` in `📈️hydration-progress`, Rust law `fold-law::open_phase_steps_move_...`, oracle `hydration-progress.test.ts`). `total` stays above `completed` until Finish or Rejected. The per-site increments for the fold turn and the envelope admission remain (harmless double counting; only monotonic movement matters).

(ii) Soft quotes on indivisible steps. `with_native_receiving_quoted` remains at the supersession replay receive, the initialization registry birth, the pack receive and the child-operation unit. Each posts a work of 1 or its own quoted demand; none is the 4097-work fold step, and none could be proven to clamp below its own need by reading, so they are left unchanged. The general step counter above makes a silently non-running step visible in `open_steps` (flat while the status poll still sees no movement), which the next probe trace shows.

(iii) Per-turn loans. The mounted policy grants 64 one-item units per maintenance turn (`MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`); the probe turn started the ladder with 21 to 26 left, and the archive gate needs 16, so a turn runs five or six archive passes (one or two items each). That is by design; the throughput is bounded by turns, not by fuel (fuel stays near 99.6 M).

(iv) Cancel settlement (gismap). The host loop (`load_archive_carrier`) cancels at the 150 s `DOCUMENT_LOAD_WALL_BUDGET`, then allows `COMMAND_RESUME_WALL_BUDGET` = 60 s to settle. The 195 s reading means the load itself did not finish within 150 s (118/120 flat, i.e. before this fix progress inside a phase was invisible), then the cancel (guest rejects at `check_authority` with `Cancelled`, then retires the partially admitted envelope through the same 64-item turns) did not settle in the remaining time. Whether the load is legitimately slow (about 0.57 s per poll with five or six steps each) or spinning cannot be separated from the existing probe output; the next probe sets `SEMIO_LOAD_TRACE`, which prints per poll the status plus the hydration diagnostic including the new `open_steps`, so completed versus steps per second can be read directly.

Estimate from the trail: about 0.57 s per host poll, five or six archive passes per poll, so roughly ten steps per second. Whether that suffices depends on the step count, which `open_steps` will report; if a 3 KB terrain needs thousands of fold steps, that is a throughput defect to fix next (candidate: let a funded archive pass keep running while items remain above the per-step minimum instead of ending the turn at 16).

## Probe on the build7 generation (open_steps progress, load trace on)

- s.gis.gisterrain: create ok. export BUDGET_EXCEEDED "the document load reached its wall budget before it settled (233 polls in 144 s, last status Running 2333/2336)". Reported progress now moves; the load was three steps from done when the 150 s wall hit.
- s.gis.gismap: create ok. export BUDGET_EXCEEDED "did not settle its cancel within its wall budget (315 polls in 193 s, last status Running 3390/3398)". Same shape: 8 steps short at the 150 s cancel.
- Throughput (SEMIO_LOAD_TRACE): about 0.6 s per host poll; completed rises 6.7 steps per poll early and about 13 later (about 17 steps/s); about 16.5 M interpreter fuel per poll (5.2 G over 315 polls). The turn ends by the item gate (`24S`), never by fuel or time, so the cap is the number of archive passes that fit in the turn's item loan above the 16-item floor.
- Defect: `DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS`=16 idles most of a 26 item loan, since one archive pass posts one or two items and the heaviest step (history decoder admission) posts 6. Fix: floor 8 (6 plus two margin), gate fixture rows moved to 7/8/9; this roughly doubles the passes per turn (about 5 to about 9 at a 26 item loan) and puts the 2336 and 3398 step loads at about 80 s and about 110 s.
- Not yet proven: why a 3 KB terrain needs 2336 steps (about one step per pack byte). If the next probe still ends at the wall, that step count is the next defect to profile.

## Step granularity and poll cost (profile, generation de549191, floor 8)

Probe of `s.gis.gisterrain` (3138 B): BUDGET_EXCEEDED after 264 polls in 145 s, last status Running 2690/2691. The reported `completed` moves every poll, so this is slowness, not a stall: about 0.55 s per poll and about 10 hydration steps per poll (steps per 5 polls: 48-50 early, 70-75 around polls 165-225, 64 at the end), roughly 0.8 steps per pack byte.

Findings from the load trace and code reading:
- Step count: `step_scan_pack` is bounded by `OWNED_SCHEMA_DECODE_PAGE_BYTES` (4096) and fuel, so the pack scan is one step; the bulk is the fold and edit admission phases (trace: `phase7` about 500 steps and `s4` about 800-1800 steps per 100 polls, `ack:frozen-or-next-loan` about 1 per step). One admitted item costs one hydration step plus one frozen-or-next-loan acknowledgement.
- Poll cost: every turn pays the full guest setup (`poll-turn drive_steps` 2800-28000 per turn, about 16.5 M interpreter fuel per poll) for only about 10 hydration steps; the ladder starts with 21-26 of the 64-item loan and each pass consumes 1-2 items, so the turn ends when the loan falls below the archive minimum.
- Change made (not yet built or run: host volume has 6.4 GiB free, below the 8 GiB cargo gate): `RetainedPersistedDocumentHydration::step` now runs steps back to back inside one turn while `hydration_batch_continues` holds (the last step did work, no yield or cancel, fuel left, remaining item grant at least `HYDRATION_STEP_MAXIMUM_ITEMS`=6, the heaviest step's demand). `DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS` is now 6, pinned to the same value by fixture key `heaviestStepItems` (stall policy) and `maximumItems` (hydration progress).
- Law tests added: `batch` rows in `hydration-progress` fixture (checked by Rust `open_phase_steps_move_the_reported_progress_and_never_read_as_finished` and the Ajv-validated TS oracle `hydration-progress.test.ts`); stall-policy fixture rows now at 5/6/7 items.
- Open: the per-poll fixed cost (guest setup of about 0.5 s) is not yet profiled below the stage level; if batching does not bring a small document well under 1 s, the next step is to measure setup cost per `poll-turn`.

## Per-turn setup investigation and batching revert

- Caller check: `step` is called once per ladder pass (`InitialMemberStoreOpen::step_store` via the HydrateParent arm of `maintenance_ladder_unit_step`), and `maintenance_ladder_step` already loops passes while each returns Progress with copied items. The in-`step` batching loop therefore duplicated the ladder pass loop, gated by the same item floor, and bypassed the ladder's per-pass starvation and stall observation. It is reverted; `hydration_batch_continues` and its fixture rows are removed. `HYDRATION_STEP_MAXIMUM_ITEMS`=6 stays and pins `DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS`=6 (fixture keys `maximumItems`, `heaviestStepItems`).
- What the trace shows (no per-turn re-instantiation found by reading): the guest runs at stage 4 in about 100 tiny slices per hydration step (982 stage-4 steps and 4.4 M fuel per ~10 steps, about 4.5 K fuel per slice), each followed by acknowledgement drive steps (stage 0, 10); the cost is about 94 us per drive step, so the poll time is the number of guest-host round trips, not setup. The clock is already amortised by `ClockStride`. Which guest-to-host call ends each slice is NOT yet identified; measuring it needs a trace of the stage-4 exit reason, which is the next profiling step.
- Not run: no cargo (disk 6.6 GiB, below the 8 GiB gate).

## What ends a guest slice (code reading)

Guest slices are the stage-4 drive steps: `GuestPollSession::advance_native` (host/poll/session) calls `poll.advance_step` which runs `CoreInstanceOpening::advance_scalar` (`🧠️interpreter/🏗️instance/▶️invocation/🦀️.rs`, loop at lines 127-151). That loop returns to the host on:
1. every import call: `host::admit` then `self.host_call=Some(..); return Host` (the `Action::Call` arm on `FunctionDecl::Import`); the next drive step only answers the reply (`semio_plugin_interpreter_imports::advance`, see `🏃️runtime/🏗️startup/🦀️.rs:57` and `🏃️runtime/🎟️call/🦀️.rs:114`), followed by acknowledgement steps (stage 0, 10). So an import call costs at least two drive steps plus an acknowledgement;
2. `Pending` whenever a frame birth, control plan or memory admission is not funded by the retained loan left in the turn (`admit_defined_frame`, `control::admit`, `memory::admit`);
3. `cx.should_yield()` or cancellation, checked every `SCALAR_WINDOW`=1024 instructions.
`OWNED_STEP_FUEL`=4096 is NOT the cause: it only slices the separate owned-operation path (`operation-begin-resume-and-cancel`), which loops in-process.
Which of 1 and 2 dominates is not provable by reading. Added a counter of exit kinds with instructions per kind to the existing `SEMIO_GUEST_PROFILE` line (`exits host=n/instr pending=n/instr other=.. error=..`), so the next probe answers it. No behavioural change was made: making import calls complete synchronously would change retained-loan accounting and needs that evidence first. Not compiled (disk 6.8 GiB).

## Native harness run attempts (blocked by host memory)

Run 20261215T111703754Z-82059-rnrksc and 20261215T112919817Z-94536-84pet7 of `semio-os-mcp-workspace::gis_native_load::a_gis_terrain_genesis_document_loads_within_the_native_load_budget`: the `.cache/b/r/m` disk gate passed (31 GiB), but cargo waited for memory and was refused: "cargo needs at least 2112 MB of free memory, but even if every run of ours ended this machine could give out only 1380 MB above its 3276 MB floor (16384 MB, 11728 MB of it held by other applications), and that did not change for 180 s, so waiting longer cannot help." The capacity line asks for 6516 MB for this test build. Nothing compiled, no measurement yet. Largest resident process seen: fseventsd about 3 GB; no process of mine held memory.

Third attempt (`repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-os-mcp-workspace --test gis_native_load ...`): still "need 6516 MB" at admission (the flag did not lower the request), waited about 1200 s, then refused: "cargo needs at least 2112 MB of free memory, but even if every run of ours ended this machine could give out only 1398 MB above its 3276 MB floor (16384 MB, 11710 MB of it held by other applications)". Memory available during the wait: 3.8 to 4.3 GB. Needs about 0.7 GB more than the host can give at the 2112 MB minimum, about 5.1 GB more for the 6516 MB request.

## Offload attempt (SEMIO_OFFLOAD=pin:g1-server, --parallelism=1)

Run 20261215T123052131Z-58788-vvtayw ended with exit 101 / "NOT RUN (capacity, retry later) cargo test: 1 unit(s) were refused for lack of memory and not compiled". The door admitted the build at 1660 MB (the pin and parallelism lowered the 6516 MB request). Unit `semio_os_mcp_plugin_runtime (host)` was NOT offloaded: it waited 900 s for grant growth (needs about 3379 MB, grant 2048 MB, host 3.4 to 4.4 GB available, 3276 MB floor) and the broker then refused: "compiler broker refused admission: [parent-memory] compiler needs an estimated 3379 MiB but its parent memory grant allows 2048 MiB; retry with a larger active grant, a fleet worker, or a smaller compiler unit". No offload/remote line appears in the run log. `repo remote-execution status`: gRPC probe `Unauthorized` (reachable: false); the 4 workers advertise semio-pin g1-m12, g1-m15, g1-m20, g1-server, all with headroom. Gap: the per-unit offload gate (`offloadGateV1` in `unit-cache/📜️script.ts`) did not choose offload for a unit whose estimate exceeds the local grant, with pin mode set; the reason is not logged for non-final units. Not fixed.

## Native harness measurement (terrain genesis, 2898 pack bytes, 80-turn limit)

Run via `repo cargo ... --parallelism=1 -- test -p semio-os-mcp-workspace --test gis_native_load ...` with `SEMIO_PLUGIN_CATALOG` and `SEMIO_MCP_COMPONENT_MODELS` set (without them the test prints `skipped: gis not in the plugin registry` and passes vacuously; that first run passed in 0.04 s without measuring). Unfinished at the turn limit: 717 of 719 steps, 80 turns (0.25 steps per pack byte; 9 steps per turn). Drive steps 390189 (544 per step), slices 30562 (42.6 per step), execution fuel 2.124 G (733 K per pack byte; about 2.96 M per step), retained items booked 143455, copy bytes booked 168 MB. Slice exits (count, instructions): host 21155 / 308 M (14.5 K each), pending 8336 / 1783 M (214 K each, the per-call execution fuel quantum), other 1071 / 45.5 M, error 0. Reading: (1) 84 percent of the instructions run in pending slices, so the cost is guest compute of about 3 M instructions per hydration step, constant over the load, not slice overhead; (2) host-call slices are about 29 per step and give the 544 drive steps per step through acknowledgement machinery. `SEMIO_GUEST_PROFILE` names only function indices (f448565..f448609 early, f454362..f454408, f454794..f454809, f457410, f458545, f458597 later; the component's name section is stripped, `names.py` found none), so which guest functions burn the 3 M instructions per step is still unmapped. Next: build the gis component with function names kept (or add a name map to the profile line), then fix the dominant function; the budgets in `gis-native-load.json` fail on every metric today. No offload-decision lines appeared in the logs.

## Per-step cost is fixed, not O(pack); the guest is built at opt-level 0

Map genesis (31267 pack bytes, 120-turn limit, unfinished at 1195/1197 steps): fuel 3.787 G, 3.17 M instructions per step; slices 51338 (43 per step); drive steps 814943 (682 per step); pending slices 14677 / 3144 M instructions (214 K each), host-call slices 34103 / 494 M, other 2558. Terrain (2898 bytes): 2.96 M per step. The pack is 10.8 times larger and the per-step cost 1.07 times: the work per step does not scale with the pack, so no O(archive) redo per step. Both kinds run about 10 steps per turn at about 31 M instructions per turn, which is the 0.4 to 0.55 s per poll at the interpreter's roughly 30 M instructions per second.

Name resolution: no unstripped module exists (the component, the pre-componentize `modules/gis/semio_hub_gis_component.core.wasm` and the transpile stages carry no `name` section); only the 105 exports are named (74 imported functions precede the defined ones, 459069 defined functions). Hot self functions of the profile sit at the tail of the function index space (f454362 to f458597, f448565 to f448609): after the workspace crates, i.e. std/core/alloc and generic instances. Body shapes: f448577 has a 24480-byte stack frame, f454362 divides by 216 (a `Vec` of 216-byte elements), f454809 is a byte-copy loop. Hypothesis: the prototype guest is compiled with the dev profile (opt-level 0, see `.cargo/config.toml` comment on the `wasm-prototype` component: "At opt-level = 0 that tape runs out ... UiPatchApplyArena::default alone spends ~654 KiB"), so by-value moves of large structs and unoptimised std generics dominate. The config already sets per-package opt-levels for hot native crates (`semio-plugin-host-poll`, `semio-framework-hash`, serde); the guest-hot crates (store-document hydration, plugin ladders, value/retained-clone) have none. Proposed experiment (needs one component build): opt-level 1 or 2 for those packages under `[profile.dev.package.<crate>]`, measured by the harness; and a durable name map at componentize time for the profile line. Not done yet.
