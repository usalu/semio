# Wall-clock ceiling turned machine load into `plugin.internal.zero-progress`

## Where it was enforced
- `🏃️runtime/📦️instances/🔁️cleanup-turns` : `runtime_close_stall_verdict` and `runtime_live_cleanup_nonterminal_status` faulted `ZeroProgress` only when the fruitless count reached its limit AND `now - stall_since >= 8000us` (`RUNTIME_CLOSE_STALL_CREDIT_US`, `RUNTIME_LIVE_STALL_CREDIT_US`). A loaded machine satisfies the time half by itself, so load decided between yield and fault. Without a clock the live verdict never faulted.
- `🏃️runtime/📥️staging/♻️reactor-lifecycle/🧯️cleanup-pumps` : `RuntimeCloseCleanupJob::advance` classified a zero-progress reading as "starved" with `cx.retirement_should_yield()`. Inside the retirement loan that ignores the deadline, so a close step that read empty because its clock ran out was judged a funded stall (the live job already used `should_yield`).
- Classification site of the fault: `runtime_cleanup_reading_is_starved` / `runtime_maintenance_reading` (`Fruitless` is the only reading that buys debt).

## Contract now
- Expired budget with zero progress = starved: yields, buys no debt, retries on a later turn (close job now uses `cx.should_yield()`, deadline or fuel).
- The only fault input is a progress witness: `RUNTIME_CLOSE_ZERO_PROGRESS_LIMIT` (8 -> 64) / `RUNTIME_MAINTENANCE_ZERO_PROGRESS_LIMIT` (256) consecutive funded fruitless turns with no progress receipt (live: and no instance-epoch advance). Count is per turn (close ladder steps once per reactor turn; live repeat pumps read as starved).
- Wall time is only measured for the fault message (`measured_stall_us`); the deadline stays a scheduling hint. `RUNTIME_*_STALL_CREDIT_US` are reporting references.

## Files
- `cleanup-turns/🦀️.rs`, `🚪️opening/🦀️.rs` (limit 64, docs), `cleanup-pumps/🦀️.rs` (starved witness).
- Laws: `📦️instances/🧪️tests/🦀️.rs` (`a_starved_clock_completes_the_cleanup_across_turns_without_a_fault`, `a_starved_clock_never_faults_the_live_pump_across_turns`, `a_funded_body_that_never_progresses_faults_after_the_deterministic_bound`); `🧪️tests/🔬️plugin-runtime-runtime-close-budget/🦀️.rs` (`structural_zero_progress_is_decided_by_the_count_whatever_the_clock_reads`, `live_zero_progress_is_decided_by_the_count_whatever_the_clock_reads`, `live_repeat_pumps_buy_no_stall_debt_under_any_clock`; the three wall-clock-credit laws replaced).
- Vector `🧫️fixtures/🩻️live-stall-reading/🔣️.json`: the "fruitless count reached inside one frame" row encoded the wall-clock fault (`faults:false`); now `faults:true`, plus a frozen-clock row and a below-limit long-span row; `stallCreditUs` dropped. This fixed `live_readings_are_judged_by_their_cause_over_language_agnostic_vectors` (coordinator item).

## Status
Native, private `C:	\zp` (detached, `-j 3`), all against the final tree:
- `semio-plugin-runtime-instances close_stall_laws`: 7/7.
- `semio-plugin-tests-01-2 runtime_close_budget_tests`: 20/20 (vector laws and the sticky prior-outcome vector law included).
- TS pin `🟦️.ts` ("live maintenance readings are judged by their cause"): updated (the model faults iff cause is fruitless and `count >= zeroProgressLimit`, no `stallCreditUs`); `bun test ./🟦️.ts -t "live maintenance readings"`: 1 pass.
- `semio-plugin-reactor-jobs --lib a_selection_or_tool_switch_reserved_job_settles_in_a_bounded_number_of_crossings` (the selection-turn-cost crossing law): ok.
- `fem2d_replacement_revokes_the_read_leases_of_the_displaced_store`: ok (4.69 s).
- `fem3d_replacement_revokes_the_read_leases_of_the_displaced_store`: ok (4.34 s).
- Not re-run: all of bin-05 (86) and the other reactor-jobs rows; neither depends on the edited crates.
- Peer breakage met on the way, one fix of mine: the 2D tree was mid-refactor (new `fem-2d-diff` and `fem-2d-guards` crates) and the `mesh-topology` and `mesh-regions` `Cargo.toml` files lacked the two dependency lines (workspace entries existed), blocking both 2D and 3D builds. I added both as `{ workspace = true }` to those two files. A later framework break (`retained_alias_work_demand`) cleared on its own; one Cargo.lock write hit os error 1224 (a peer held the file) and passed on retry.
- `C:	\zp*` deleted.

## Caveats
- I could not reproduce the browser fault; the starved-classification fix is the identified root cause, the count-only verdict is the structural guard.
- A wedged ladder under a permanently expired clock is "starved" and never faults (unfunded by definition); only funded turns count.
- Close limit raised to 64 because the time half no longer damps legitimately slow ladders. The TS pin is updated (see Status).
