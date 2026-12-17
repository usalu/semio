# flush report

## Finding (corrects the heap lane's attribution)
The 131072-byte allocations in publication turn 1 are not in `flush_announcements`. The trace (`heap2d/alloc2.log`) goes `deflate` (`let mut head = vec![u32::MAX; 1<<15]`, a fixed 128 KiB hash table) <- pack `encode_document` <- `InteractionConfigMutation::encode_op` <- `StoreLog::operation_envelopes` <- `StoreReplay::apply_command` for the **interaction store** (`revalidate_and_persist_interaction_state` -> `ApplyInLane`). `apply_command` (and `commit_open_transaction`) encoded every operation AND its inverse into wire envelopes (two deflates each) and queued them in `pending_report.outbound`, even when the store has no backbone. With no backbone `flush_outbound` returns without sending, the next command resets `pending_report`, and `attach_backbone` re-announces the whole event log from the edits, so those envelopes were never read.

## Fix
- `store-log-operations/🦀️.rs`: new `StoreLog::authored_operations(edit, from)` returns the operation identities plus envelopes only while a backbone is attached (no backbone: identities only, zero encoding).
- `replay-invalidation-announcements-and-transactions/🦀️.rs`: `announce_operations` takes that pair; it still seeds the causal DAG from identities, stamps `observed` and queues envelopes when present. `commit_open_transaction` uses it.
- `history-lane-commands-and-outbound/🦀️.rs`: `apply_command` and `flush_apply_outbound` use it.
With a backbone the cost stays proportional to the new announcements (only `from..` is encoded).

## Test
`outbound-announcement/🦀️.rs`: `a_detached_store_encodes_no_announcement_and_attach_announces_its_log_once` (no queued envelope after each detached apply; attach announces exactly the 6 ledger operations once). Passes (package `os-store-durable-group-tests`, filter `outbound_announcement`).
`every_locally_authored_operation_is_announced_exactly_once` in the same module FAILED at `flush_published_apply_batch` returning false (line 95). That path (`flush_apply_outbound` guard on `publication.phase/outbound`) is not touched by the change beyond the `authored_operations` call; I could not prove it was already red (no git revert allowed), so treat as needing a check.

## 2D law: not yet green
2D unit lib: 119 passed, 1 failed (`original_node_emission_...`). It now fails at **publication turn 0** (observed 87461/48384 vs paid 59607/34179), i.e. the unpaid kit preparation heap (`Puzzle2dArtifactStorePreparation::advance` reports default progress) that the rejected heap-lane observer used to cover, so turn 1 was never reached and the flush fix could not be measured against the law. Remaining: fund the kit preparation (inverse + `apply_diff_cold` + `prepare_one_item`) as a quoted retained effect, then re-measure turn 1. If the interaction store were backbone-attached in that law, the remaining per-envelope deflate head (128 KiB fixed) would need a payload-sized table in `deflate` (three encoders share `HASH_SIZE`); not done.

## Not run
typed-ops package tests, 3D `editor-gestures`, 5D unit-2 lib (ran out of budget on 2D builds of about 5 min each).
