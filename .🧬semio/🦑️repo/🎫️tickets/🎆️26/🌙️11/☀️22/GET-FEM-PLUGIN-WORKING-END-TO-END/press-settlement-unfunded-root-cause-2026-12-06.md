# Press settlement starved of its indivisible quote (2026-12-06)

## What the r10 trace proves

- `silent.txt` gate `tool-settlement:press-phase-unfunded` with `grant.maximum_items: 19, maximum_copy_bytes: 1011471, maximum_capacity_bytes: 16770594, maximum_depth: 64` is the INNER loaned grant, not the exchange's. `StepContext::note_silent_gate` is first-wins and `clear_silent_gate` only runs in `drive_worker_step` (`retained-command/full-operation`), so the gate is the first unfunded attempt after the worker, never refreshed.
- Copy 1,011,471 = 1,048,576 (INTERACTIVE_COMPONENT) - 37,105 and capacity 16,770,594 = 16,777,216 - 6,622: both are `remaining_plugin_turn_grant(turn, spent)` after the same pump spent 45 items. So the 45 items are spent by earlier iterations of ONE pump (`publish_mounted_typed_operation_pump`, `mounted-run-and-pump`), not by sibling owners: the outer exchange grant printed by the stall witness is 2.14e9 items and each host continuation (`poll-kernel-turn:103`) enters with ~2.14e9. Every other owner in `advance_typed_operation_publication` (plugin-app-impl) returns after one unit, so none shares the pump's turn.
- Each press phase runs through `unit()` -> `settle_original_construction` (`🧵️job/🏭️construction:374`), which reserves the whole settled quote (21 = reserve 6 + settle overhead 5 + receiving-scope headroom 10) before charging anything, and spends 15. 64 -> 49 -> 34 -> 19: three phases fit, the fourth sees 19 < 21 and returns `Ok(false)` without a charge.

## Cause

The pump loans `remaining_plugin_turn_grant(turn, spent)` to each unit and has no notion of the unit's indivisible quote, so it starts a unit it cannot fund whole. That unfunded attempt (a) is counted as an attempt (`attempted = true`), and (b) the stall witness (`stall-witness-and-unit-advance`, `publication_witness`) sees only stage, ownership flags and `publication_progress`; the three settlement phases that DID run change none of them, so every unit reads as "no change" and the streak climbs 64 -> 128 -> 256 toward `TYPED_OPERATION_STALL_FAULT_CEILING` (4096) while the host's 5000 ms lane alarm fires.

## Not proven

Whether, in steady state, units after the first spend nothing at all (fuel falls by exactly 1 per attempted unit in the witness lines: 49999577 -> 513 -> 385) or whether phase work is simply not reflected in `fuel_remaining`. The fix below holds under both readings; the next browser run names which, through the new pump wait `handed back to the next turn (remaining items, quote items, fuel)`.

## Fix

- `mounted-run-and-pump/🦀️.rs`: `publication_turn_funds_quote` law. While `tool_stage` is Scrub/Typing the pump hands the turn back once less than `unit_settled_items()` remains (next exchange funds it whole, no wasted attempt, no fuel burn); a quote above `mounted_policy.preparation.maximum_items` is a typed fault instead of an endless retry.
- `stall-witness-and-unit-advance/🦀️.rs`: the witness treats a moved press settlement (`OriginalPressSettlement::progress_witness`: phase, lane, index) as progress.
- `tool-machine`: re-exports `unit_settled_items`, adds `progress_witness`.
- Typing and gesture settlements run in the same pump under the same `tool_stage` law, so the handback covers them; the typing settlement has no own `funding` wrapper (its progress witness is not added).

## Tests

`an_indivisible_quote_is_handed_back_and_funded_whole_by_the_next_turn` (mounted-run-and-pump) plus the existing `settled_quote_tests` (tool-machine).

## Second freeze (r11): Commit waits for the tool follow, which spends nothing

State: Commit (op 576) at Scrub stage, press settlement phase 3 (`awaits_writer`), `original_tool_follow` Some; `settle_press` -> `follow_before_writer` (`🧵️instance/🖼️render/📥️staging/🛠️tool-machine/🦀️.rs`, ~line 272) -> `tool_overlay_retirement_step` -> follow `advance`.

Findings:
- The 50-item gate grant is first-wins again (`note_silent_gate`), so it records only the first unfunded attempt of the unit: 64 - 14, where 14 is one earlier press phase of the same pump (copy 7,348 B, capacity 0: a `unit` phase, not a sibling owner). Every later turn starts the pump with the full 64, so the follow is not starved by a leftover and 50 vs 64 does not explain a permanent no-spend. The quote of any follow step that settles through `paid`/`built` is 21, below both.
- `follow_before_writer` returned `Unit::Advanced` after a step that charged nothing; `settle_tool_operation` turned that into the generic `scrub-unspent` gate, hiding which follow step stood still. That is the bug fixed here.
- NOT proven: which follow step charges nothing. The follow has no native test harness; its silent-return candidates are the steps that end in `Ok(false)`/`Ok(())` when unfunded (`paid`, `paid_effect` via `retained_work_can_enter`, `receive` via `with_native_receiving_work` in `⏯️tool-run/🎞️tick/🎮️operations`), a ledger read held by another owner, or an open receiving scope left by the settlement's earlier phase (the pump settles the scope only when a unit returned no receipt). The new wait names the follow's phase (as demand) and lane (as grant) on the next run.

Changes: `follow_before_writer` returns `Unit::Waiting(follow_unspent_wait(..))` plus gate `tool-settlement:press-follow-unspent` when the step charged nothing; the stall witness (`settlement_witness`) now also watches the follow's `progress()`; test `an_unspent_follow_step_names_its_phase_and_lane_instead_of_advancing`.
