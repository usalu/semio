# Routed History Sender Audit

Static inspection only; no build or test was run.

## Findings

- `step_commit_routed` publishes before phase 3, donates FIFO child outbox rows to the parent Memory queue under the last `MemberPath` step, then advances the child outbound, takes the receipt and acknowledges. Reservation and delivery retain original page ownership and preserve queue order. `member_channel_demands` refuses atomic frames, so such a frame becomes a retained failure rather than a misrouted message.
- An attached `MemoryBackbone` whose `outbox` is `None` is selected as routed, but `send_original_routed` returns `Ok(None)` forever while a child outbox row remains. Queue-full and lock contention are intentionally retryable; absent queue needs an explicit policy if reachable. The route is selected only for Memory; Channel and Port still use the previous unrouted behavior.
- Cancellation or a send failure after lane allocation leaves `replay_outbound_lane` in the member subject during commit closure. It is not dropped: metadata handoff takes the lane into `TimeTravelMemberMetadata` and its `RetireOwned` controlled retirement. Check the lifecycle law for a cancelled/failed commit followed by another commit in the same session and for exact child outbox custody; commit closure itself does not retire the lane.
- `fold_member_inbound` drains the whole member inbox before synchronously applying entries. A missing declared live member or failed ingest returns early, dropping later drained messages; the receiver is not a retained bounded decode/retirement owner. The new `PagedBytes` type agrees across `take_member_inbound`, the fold call, and the `ReferenceSpaceMember` trait, implementations and macros inspected. It is not proof of a successful compile.
- No definite new type error was established by inspection. The child visitor takes a shared parent backbone reference and mutable member owners/lane from disjoint structures, but the async borrow and reexports require compilation. `TimeTravelMemberSubject` construction and metadata handoff include the new lane field.

## Validation

Run through repo admission: `repo tools exec --light cargo -- test -p semio-s-artifact-flow-flow-unit-tests-2 --lib mirror::editor::flow::commands::node_graph_edit::tests::a_member_finalize_reaches_the_other_replica_on_the_member_lane -- --exact` and verify one test actually executes. The law uses crossed Memory backbones and a neutral fixture; compare the complete canonical journal after alternative finalization and preserve the peer view. Add small grant and queue contention, one-below demand, cancellation after lane allocation, paid metadata close, multi-row order and absent-queue cases. This native Memory law does not establish worker, Hub or Channel delivery.
