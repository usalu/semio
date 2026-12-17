# storeclone lane report

## 1. recursive_partial_copy_cancels_within_the_declared_depth_envelope
- Measured: 31 nested owners, depth 64, grant 4096: copy 1458 turns, **close 7 turns**, 3008 bytes released.
- The old bound ("at least one close turn per live nested owner") pinned the one-cursor-per-leaf cost. Inline small-leaf cloning and the single-pass Option/Box quote let one close turn retire several owners. The close is not underfunded: every turn already passed `progress().fits(grant)` and the exact receipts.
- Restated law (test only, no engine change): every close turn fits the grant, makes quoted progress (no idle turn), released bytes >= live owners x size_of record, turns > 1 and turns x max_release >= released. It is as strict as the real invariant: bounded per-turn close, full release, no stall.

## 2. production_snapshot_read_lease_survives_multiturn_copy_and_bounded_cancellation
- Not caused by clonecost. A probe with no cursor at all (seal source, close source) gives returned=1, occupied=1 and registry not empty, so cursors/paged/list/record changes are irrelevant.
- Cause: the source's read retires through the cold return (`store/🔗️read/🧾️return`, `cold_return_ready/release`: when the registry handle is shared it marks the exact generation returned and keeps the slot for the bounded registry pump). The String half asserted `registry.terminal_is_empty()` immediately, expecting direct vacancy. Those files are unchanged vs HEAD, so the assertion was stale relative to the cold return design; the NeutralSnapshot half already pumps.
- Fix (test only): after `close_source` assert `registry.has_returned()`, pump with `advance_returned_snapshot_read` (typed `OwnedValueRetirementFactory<String>`) until Complete under the physical grant, then assert `terminal_is_empty()`.

## 3. Coordinator finding: retained_row_patch_close_quote_visits_original_child_once
- Root cause: `factory_ticket_demands` (`🌱️value/♻️retirement/🎟️tickets/🦀️.rs`) queried the child twice for any body hint != 0: `next_demand(copy)` and then `next_depth_demand()` (an adapter default that calls `next_demand(0)` again), only to `max` the depth. Not the clonecost changes and not `♻️close/🦀️.rs` (unchanged in the tree).
- Fix: `factory_ticket_demands` now returns `ticket.next_demand(copy)` (one visit per quote).
- Gate not runnable: the retained crate `--lib` currently fails to compile (E0433 `crate::harness` in `🔺️diff/🧪️tests/🦀️.rs:104,112`, the retained2d lane's files, which I must not edit; log `🗑️generated/storeclone/d.log`). The retirement crate (37/37) still passes with the change. The test needs a re-run once retained2d fixes the harness path.

## Gates (logs in 🗑️generated/storeclone)
- Store `retained_clone_tests` minus depth-255: 13 passed, 0 failed (f.log).
- Derive crate: all test targets ok (derive.log).
- value-retirement: 37 passed (retirement.log).
- 2D unit lib: 119 passed, 1 failed (only the known `original_node_emission_publishes_and_undoes_with_exact_receipts`).

## Files changed
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧬️retained-clone/🦀️.rs` (both tests)
- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🎟️tickets/🦀️.rs` (single child quote)
Temporary traces added to the snapshot-read crate were removed again. Scratch logs: `🗑️generated/storeclone/` (delete at ticket close).
