# Cancellation lease close stall: root cause and fix (2026-11-29)

Paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/` unless noted. Plain cargo, `-j 2`, `CARGO_TARGET_DIR=/Users/ueli/t/src-pt15` (deleted), one test per process, runner `pt15-run.sh` in the ticket folder.

## Root cause (instrumented, three layers)
1. `ToolCancellationLeaseRetirement::close_step` (`♻️cancellation/📦️lease`): the operation token (index 1) was `Blocked(SharedAlias)` forever because `ToolLatestWinsRegistry` holds a clone of it in `ToolLatestWinsScope.token`. The registry only drops that clone after it scans the scope with `claim.is_finished()`, and the lease's first close step is what finishes the claim. The blocked arm reset the witness to `Select` and reported `copied_items: 1`, so Select -> Close -> Blocked -> Select cycled with non-empty progress each turn (about 1 million blocked turns in 60 s).
2. The maintenance ladder (`🧵️instance/📥️staging/🪜️maintenance-ladder`) walks units in order and returns at the first unit with non-empty progress. `GrantedMounted` (position 3) therefore starved the rotation stage 17 (`latest_wins_keys.advance`) that would have seen the finished claim: the logged `stage17` count stayed at 5. Progress was reported without state change, so the registry never got its turn (a livelock, not a missing wake).
3. Once the lease reported honest empty progress, the registry removed the scope and retired its `CancelToken` clone through `CancelTokenRetirementCursor`, which treats every token as the original node and failed with `UnsupportedOwner: original cancellation node retains a shared alias` (live cleanup fault). The scope's token is an alias, not an original.

## Product fixes
- `♻️cancellation/📦️lease/🦀️.rs`: new `token_blocked` flag per token. A `Blocked` close keeps the reselect behaviour but reports empty progress; the Select and FindKeyed lookups stay empty while blocked; the flag clears on any real progress. A blocked lease now idles and lets the ladder reach stage 17.
- `🧰️framework/🔨️modules/⏳️async/🛑️cancel/♻️retirement/🦀️.rs` and `⏳️async/🦀️.rs`: new `CancelTokenAlias` (+ `CancelTokenAliasCursor`, `RetireOwned`): an alias with another holder is returned in one unit (depth 1, no release); the last holder falls back to the full original-node retirement.
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs` and `🪟️facade/🦀️.rs`: re-export `CancelTokenAlias` explicitly through `semio_framework_job`.
- `🎮️command/📥️admission/🦀️.rs`: `ToolLatestWinsScope.token` is a `CancelTokenAlias`, created with `CancelTokenAlias::new(lease.cancel_token().clone())`.

## Tests
- New native test `acknowledged_keyed_lease_closes_after_a_late_registry_alias_returns` (`♻️cancellation/📦️lease/🧪️tests/🦀️.rs`): a keyed lease whose claim is finished while a registry-like alias is alive settles into 8+ turns of empty progress and does not complete; after the alias drops it closes to terminal empty and the issuer finishes. Updated `original_blocked_token_reselects_a_live_alias` (blocked step now work 1 and empty progress). `semio-plugin-operation` lease tests: 4/4 PASS.
- tests-10 `retained_child_group_publishes_one_acknowledged_parent_child_gesture_and_retires` (`🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-2/🦀️.rs`) now retires after 307 turns, then needed two fixture fixes: the undo/redo `handle_action` is a multi-turn dispatch, so it loops with `fixture_renew_turn`, a persistent source and metadata (was one-shot `&mut None`); and the gesture metadata actor is `protocol::LOCAL_ACTOR_ID` instead of `"fixture"` (a child edit authored by a foreign actor is correctly not undoable by the local actor: `NothingToUndo`).

## Results
- tests-10: 30/30 PASS (one per process).
- tests-14-2: 32 PASS, 2 FAIL, both host-event tests unrelated to cancellation or this change: `a_utility_switch_in_a_dispatch_view_delivers_one_host_event_to_its_window` (no UtilityChanged event) and `accepted_remote_prefix_notifies_before_later_refusal` (0 vs 2 notifications). The three composite tests (`a_child_survives...`, `group_undo_skips_a_foreign_tail_child...`, `the_child_content_view_never_goes_stale...`) PASS.
- tests-15 time-travel/part-2 filter: 38 PASS, 1 FAIL `time_travel_tests_2::replay_progress_rides_the_unsolicited_ui_frame_with_the_session_status` (assertion "progress is bounded": replay session total/processed are None); replay-progress code was not touched. Both groups of failures were not compared against a pre-change baseline (no git stash allowed).

## Product changes reaching the sourcing wasm
All four product edits above (lease, `CancelTokenAlias` in `framework-async`, job-context re-exports, `plugin-command` admission). Test-only: part-2 test and lease tests. No `[DEBUG]` left; target dir and pt15 logs deleted.
