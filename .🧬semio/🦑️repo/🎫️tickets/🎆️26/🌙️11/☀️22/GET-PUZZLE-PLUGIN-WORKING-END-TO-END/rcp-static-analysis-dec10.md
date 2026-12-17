# Receipt Regression, Static Analysis (2026-12-10)

## Cause (confidence about 75 percent)
The Dec 9 07:00 "worker carry" in the publication turn loop.
`advance_typed_operation_publication_turn` (`🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs`) used to break as soon as `tool_operations` was non-empty. The new `publication_turn_admits_next(no_operation_mounted, selected_unchanged, worker_next_without_receipt)` also continues when the mounted operation's first Worker unit is next.

Consequence: on the dispatch turn of an edit, one window contains
1. the mounting unit (`advance_latest_wins_command_one`, `start_typed_command_operation`): posts the operation construction directly into the recipient context, no family receipt (`bind_window_posting` docs: a window with no pending receipt owes no receiving, direct and uncounted);
2. the worker unit (`drive_typed_operation_worker`, 🧵️instance/👷️jobs/📥️staging/🧾️typed-operations): its `spent` becomes `publication_ownership_progress` (Preparation family).

`bind_window_posting` (`⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs:43`) measures the whole `advance_typed_operation_publication` call: after - (before + reserved) = mounting posts + worker posts. The Preparation full receipt is only the worker's `spent`. `collect_original_publication_receipts` then fails the subtract (`full < received`). Before Dec 9 the loop ended after the mounting unit and the worker ran in the next window, so each window had exactly one producer.
This also explains why only editors fail (they mount an operation on their first edit; viewers and cancel scenarios do not run mount plus worker in one window) and why the first edit is the one refused.

## Excluded
- Pump quote gate (`publish_mounted_typed_operation_pump`, Dec 9): returns before spending, adds nothing to either side.
- Receiving-admission floors and `reserve_turn_floor` (job context): policy only, no recipient charge. `with_native_retirement_receiving` floor change is retirement-only.
- `spent` accumulation in the pump (staged: producer receipt `unit`; unstaged: window delta) is consistent with the window.
- Retained-clone engine refactor: no evidence on either side of the equation (low confidence it matters, not read in depth).
- The native test law red at HEAD (unfunded 2D preparation, heap observer) is a separate, older defect.

## Fix (implemented)
At the producer: the turn never runs a receipt-bearing unit after a direct-posting unit in one window. `publication_turn_admits_next(no_operation_mounted, selected_unchanged)` is again the pre-Dec-9 predicate; the worker-carry branch is removed. Unit law renamed `a_dispatch_turn_that_mounted_its_operation_ends_before_the_worker_receipt_unit`.
Cost: the first worker unit runs one host turn later (the perf ticket's goal of carrying it). A later lawful variant: fold the mounting unit's direct delta into the worker's receipt (`spent`) and grant before setting `publication_ownership_progress`; not done, since the grant check `progress.fits(grant)` must also admit it.

## Regression test (proposed, not written; no build possible)
Native reactor-level law: drive one editor-style typed command through `advance_typed_operation_output_with_leftover` (reactor `ops/🧪️tests/🦀️.rs` has the window helpers) from dispatch to first receipt, and assert for every returned output that `original_receiving.posted` is `<=` the family receipt per axis, then run `collect_original_publication_receipts` on it. It fails on the carry (mount + worker in one window) and passes after the fix.

## Verification path
Rebuild WASIp2 guest and rerun `claude-rerun-scenario.sh ... 's.puzzle.puzzle2d@1/*#editor' --genesis --add-node`; the Dec 10 diagnostic message prints family, full and received. If the refusal remains with received > full by a constant equal to the mounting construction, the cause is confirmed with a different window; otherwise next suspect is `revalidate_mounted_publication` and Worker/Retiring units sharing the window.

## Files
- Changed: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs`
- Created: this file.
