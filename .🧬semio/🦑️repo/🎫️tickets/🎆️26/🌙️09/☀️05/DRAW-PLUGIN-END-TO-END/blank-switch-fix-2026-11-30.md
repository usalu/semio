# Demo -> Blank switch stall: source analysis and fix attempt, 2026-11-30

Status: ROOT CAUSE NOT PROVEN from source. One production hardening applied (turns the silent endless stall into a bounded, named fault; does NOT make Blank load). No cargo, no build run.

## New facts read from the kept guest log (`🗑️generated/m-cell-base.log`, run of 2026-11-29 18:21)
Earlier notes read the `rej=true/true` lines as "the switch's typed operation never admitted". The log says otherwise:
- `rej=true/true` of `op 64 setActiveExample` is the BOOT Demo pick (t=770454), a normal birth admission in progress; it settles.
- The Blank pick is `op 768 setActiveExample` (t=787448/787499): `s=true rej=false/false` (session admitted), `shared pending=true`, `live=1/64`, more-work sources only `typed_operation`. It does settle: no further silent lines, and from t~787500 the more-work source `document_load` appears (streak 2572 at t=794400, ~2.7 ms per turn).
- So the Blank `LoadDocument` effect is produced and the host archive load starts; it is the SECOND archive load / store replacement that never finishes (matches the user-visible "never reaches Blank", Demo still shown, `Expected 0 layers, last read 1`).
- While that replacement is pending the next typed operation (`op 896 setCamera`, gesture) sits in Worker with `s=false rej=true/true` (birth admission pending) for ~4 s (units 64 -> 16384), is then cancelled (latest-wins), reaches `Retiring term=true s=false rej=false/false` and stays there silent for 100+ s (up to 524288 units). Everything it owns is empty, so the Retiring wait is on something outside the operation.
- Therefore two consumers of worker birth admission (the replacement's store-initializer session via `RefusedWorkerSource::admit_pending` in `drive_initializer`, and the typed operation via the ingress) are both silent at the same time, and Retiring of a cancelled op does not finish either. That is a shared-resource starvation shape, not a per-operation bug.
- The kept log predates the `gate=`/`claims=` fields of `silent_gate_text`, so it cannot name the failing gate.

## What I verified from current source (no change needed)
- Archive load `Ready` only when the replacement is `Complete` (`poll_artifact_store_replacement`, ingress file), i.e. after the displaced store disposer ran; so the second archive load also depends on the displaced Demo store retiring (`drive_retained_store` waits on `snapshot_read_leases_await_return`).
- The first replacement is not the blocker of the second admission: at t=787449 no `document_load` source exists.
- `drive_initializer` fault ceiling (`STORE_INITIALIZER_WORKER_IDLE_CEILING_US`, 30 s) never fired in a 120 s stall. Reason found in source: it resets `worker_idle_since_us` whenever the admission's retained-progress delta is non-default, and `WorkerJobSessionAdmission::advance` stage 3 (retirement-slot scan, `🧵️job/👷️worker/🚪️session-admission`) and the other metadata stages post one item per turn without admitting. A livelocked admission therefore never faults. (The same `Retiring` silence of op 896 has no ceiling at all.)
- Maintenance runs ONE live-cleanup stage per turn when ingress is not idle (`drive_turn_retirement`, `idle_ingress=false` while gestures stream `command_ingress`); stages 14 (replacement), 23 (worker retirement pump, ONE parked session per call, head-of-line on a Blocked head), 24 (archive load) therefore advance about every 27 turns. Admission of the store initializer needs ~20+ stage-14 visits (`advance` stages 0..8, slot scan one index per call), i.e. seconds (measured ~4.5 s in passing runs); an endless one needs a non-progressing head (candidates below).

## Candidates not excluded (need one run with `gate=`/`claims=` fields, which now exist in `silent_gate_text`)
1. `WORKER_JOB_RETIREMENT_SLOTS` (256 process-wide) occupied by parked/Blocked retirement nodes with `pump_worker_job_retirements(1, cx)` blocked on a head whose `is_unique()` fails or has a waker (`🕳️retirement-slots-and-nodes`): scan wraps forever posting metadata.
2. Source return-escrow rows (32) not acknowledged in CoreWire delivery (`local_ack` off): previous stall recorded 29 free rows, so only if rows leak per replacement.
3. Persistent window-reset loan (`DocumentWindowResetAdmission`, `🔁️document-replacement`): after the first commit it stays `committed` until ladder stage 26 returns it; the second commit (`commit_store_replacement_candidate`) returns `Ok(false)` silently while `committed`; the loan return needs `validates_clock` (binding, clock fn, absolute deadline identical to admission time). Only relevant after the Blank candidate is ready, and the log shows the replacement still `Initializing` (admission), so lower rank.
4. Unfunded capacity: `OriginalWorkerJobAdmission::enter` requires the REMAINING per-turn `maximum_capacity_bytes >= size_of NativeWorkerAuthorityState<J>`; a turn whose earlier phases (gesture ingress) spent the capacity ceiling starves the admission silently.

## Change applied (hardening, not the Blank fix)
`🗃️document` family under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`:
- `🧰️store-replacement-initializer-and-retirement/🦀️.rs`: new `store_initializer_admission_phase_moved`; `drive_initializer` now restarts the idle clock only when the pending admission enters a new retained phase (mounted/batch `admission_phases`), so a metadata-posting livelock reaches the 30 s ceiling and faults as `plugin.sdk` fault `store initializer worker admission made no progress within its idle ceiling; mounted phase X, batch phase Y` (the load then ends `Fault` with the stuck phase named instead of hanging). New law `worker_idle_laws::a_spinning_admission_is_declared_dead_but_a_moving_one_restarts_the_clock`.
- `🧾️store-replacement-vocabulary/🦀️.rs`: field `worker_admission_phase`.
- `🔁️store-replacement-admission-and-member-drive/🦀️.rs`: its initializer.

Risk: a legitimately slow single-phase admission (> 30 s real time in one phase) now faults instead of waiting; none observed (passing runs admit in ~4.5 s).

## Native law
Not added: the native law `demo_then_blank_example_load_settles_two_consecutive_replacements` passes because the native harness has none of the browser-only inputs (CoreWire return acknowledgement, jco clock, ~27-turn ladder cadence under continuous command ingress, nine live mounted slots, host snapshot leases). A faithful reproduction needs: a fixture whose Source acknowledges rows only through an explicit host hand-back, command ingress every turn (so `idle_ingress=false`) and held snapshot leases on the displaced store. I did not write it without being able to compile.

## Tests to run (coordinator)
- `cargo test -p semio-plugin-document worker_idle_laws` (package name of the `🗃️document` crate; confirm with `repo show_projects`)
- the existing `archive_load_tests::demo_then_blank_example_load_settles_two_consecutive_replacements` in the draw editor tests package.
- Browser: one Demo -> Blank run with guest diagnostics (`SEMIO_RUNTIME_DIAGNOSTICS=1`): expect either success or, after 30 s, a Fault naming the stuck phase; then read `gate=` / `claims=` of the `typed-operation silent` lines of op 896 (units >= 256) to pick among candidates 1-4.

## Files changed
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🧰️store-replacement-initializer-and-retirement/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🧾️store-replacement-vocabulary/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🔁️store-replacement-admission-and-member-drive/🦀️.rs`
- this note
