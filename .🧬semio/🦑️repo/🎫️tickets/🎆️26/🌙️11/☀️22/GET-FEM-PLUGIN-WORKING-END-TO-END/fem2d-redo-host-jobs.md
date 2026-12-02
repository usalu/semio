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


## Update 03:30 (O2 build, `C:	edo-o2`, run script with `profile.*.package."*".opt-level=2`)
- Fix landed: `retire_unscheduled` (store replay cancel module) now carries the actual cause (`primary`/`work_refusal`/`receipt_refusal` message) in "unscheduled replay retirement was refused: <cause>" and refuses a non-admitted work quote typed (WorkLimit) instead of looping up to 2^20 identical fresh-wallet iterations. This removes the silent wedge but the cause itself has not been observed: with the current tree no refusal is raised any more.
- Laws at O2 on the current tree (log `🗑️generated/rh/run-o2d.log`): `a_display_only_edit_settles_the_results_without_a_new_job_2d` ok, `a_hidden_results_window_during_undo_and_redo_still_settles_2d` ok, `a_long_supersede_session_never_exhausts_the_snapshot_read_issuers_2d` ok, `a_refused_spawn_is_repeated_exactly_once_per_refusal_event_2d` ok (both refusal rounds, phases 1-8). `a_selection_after_two_consecutive_element_edits_settles_2d` FAILS (not mine): "original fixture settlement stopped after 4098 turns ... WorkLimit" (close-batching/retirement turn budget; same family as the items_left=2146286803 retirement loop the coordinator reports; likely owned by inspect2d/store-accounting). Its panic aborts the process (thread-local drop, ledger agent) and hides later tests.
- `edit_undo_redo_add_region_sequence_settles_2d` FAILS on its own assertion (run-o2f.log): after 12 edits, 6 undo/redo, AddRegion, undo, redo the results end "Failed 0 / 0 Residual 0" with 0 jobs left within 600 rounds. This is the original wedge (no usable solve after history verbs). Diagnostic build (test prints every `fem2d.` fault code from the tree) was compiling at 03:30 (`run-o2g.log`); the fault code decides between "real singular model (disconnected AddRegion without supports)" and "cancelled generation never respawned".
- Not yet run: `undo_and_redo_pressed_over...` natively at O2 (killed by the abort above), 3D counterparts. 3D wiring check by code: 3D has the same SpawnAck (snapshot-preflight), `SPAWN_REFUSED_CODE` notify (session-api) and refusal laws (results window tests), and shares the framework fix, so no separate 3D code change is needed.
- Diagnostics still in tree to remove: `[RHDBG]` eprintln! in the 2D results-settle test (phase prints plus the fem2d. fault dump in `assert_settles`).

NOT READY: edit_undo_redo_add_region law still red; fault cause pending

## Live 2D evidence (04:55, `🗑️generated/redo/live1.log`, vite 6086)
- `hist.redo-shift`: base 12 nodes, add -> 13, Ctrl+Z -> 12 after 7.2 s (correct, the row's "off by one" is not a harness counting error: the row expects base after undo and base+1 after redo), then Ctrl+Shift+Z leaves 12 for 40 s: the redo never lands. Product (the known wedge: redo pressed while the undo's re-solve is still in flight).
- `hist.redo-y`: Ctrl+Z -> stays 13 for 40 s: cascade, the session is already wedged by the previous row.
- `hist.buttons`: the `framework.panel.history` panel tab locator resolves; the Redo button is not found/enabled within 8 s: cascade (the redo stack is not offered after the wedge). No id/role change evidence.
- Verdict: all three are one product defect (history verb during an in-flight solve leaves no usable solve/redo), same family as the results agent's `a_second_analysis_edit_over_the_running_solve_settles_2d` latest-wins respawn. Spawn path is owned by the results agent; not edited here.
