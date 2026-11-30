# FEM 2D redo host jobs (agent redo) - PARTIAL, status 20:55

## Note for agent ledger (receipt/grant accounting)
I have NOT touched receipt or grant accounting. My only edits are temporary diagnostics (to be removed before READY):
- `🧰️framework/.../🏪️store/🔁️replay/🛑️cancel/🦀️.rs` `retire_unscheduled`: `eprintln!("[RHDBG]...")` on failure and on a not-admitted work quote (the latter returns early instead of `continue`).
- `2D .../🧪️tests/🔁️results-settle/🦀️.rs`: `eprintln!("[RHDBG] phase N")` in `a_refused_spawn_is_repeated_exactly_once_per_refusal_event_2d`.
The previous (dead) redo agent's spawn-ack / cancel / batched-fault edits are unknown to me; check them for the "semantic receipt differs" regression.

## Findings so far
- Message "unscheduled replay retirement was refused" has a single source: `retire_unscheduled` (store replay cancel module), which discards the cause (`failure` is dropped, only the retained progress is kept). It is reached from `StoreOwners::retire_replay_result` / `retire_raw_replay` when the displaced queue cannot reserve a slot or the replay has cold authority (no installed issuers). Redo's reserved-job commit hits this path.
- Candidate causes (not yet confirmed): `close_original_inner` refuses with "raw semantic retirement requires its original decoding custody" when `requires_original_control()` and the unscheduled path passes no `OriginalRetirementControl`; or the displaced queue is saturated by retirements of the cancelled in-flight job.
- Native runs are very slow now: the initial 2D solve in a debug test takes ~20 min under load, and peer edits force full rebuilds (~30-60 min per attempt). Latest run (log `🗑️generated/rh/run-d3.log`): phases 1-7 of the refused-spawn law passed (undo, redo, spawn repeat) with no refusal printed, i.e. with the current tree the redo no longer fails at this law; waiting for the settle at phase 8 / test result.
- Earlier hang (run d1/d2, >25 min no output) was the slow initial solve, not a loop.

## Remaining
1. Finish d3 (phase 8, pass/fail), remove diagnostics, make `retire_unscheduled` carry the typed cause instead of dropping it.
2. Run `results_settle` 2D (incl. `edit_undo_redo_add_region_sequence_settles_2d`, after the ledger thread-local lands), `refused undo_and_redo_pressed_over` laws, 3D counterparts; check 3D has the same path.

NOT READY: laws not yet green
