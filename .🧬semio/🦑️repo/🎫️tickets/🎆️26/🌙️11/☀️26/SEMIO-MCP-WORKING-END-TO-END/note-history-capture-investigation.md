# Note History Capture Investigation

The action fixture records successful Note creation and snapshot but no completed addBlock preparation. The sampled process contains two active capture observations: aggregate_origin_delta_step inside validation_pay and stage_claim_step inside copy_claim_fields_step. These are distinct stages and do not by themselves establish that either admission or retained progress is stuck. Other sampled workers are parked.

The capture implementation preserves claim draft field and aggregation row, scan, axis and phase across calls. It advances funded aggregation operations within a turn; the claim-copy routine also advances its saved field. To distinguish an unbounded retry from slow repeated captures, collect time-separated capture step, row, draft field, aggregation phase and grant/fuel counters at the operation boundary, alongside guest poll counts. A single stack sample cannot identify the exact obstruction or prove a code fix.

## Completed Run and Larger Sample

The operation was slow, not stalled: cold action_prepare completed in 145.39 seconds, action_invoke in 6.56 seconds, the next prepare in 26.89 seconds, and undo in 2.95 seconds. The larger sample has 80 observations in artifact-channel exchange and 72 in advance_native. Of those, 38 pass through OriginalJsonOutputReceiving and nested native record decoding; another branch runs the guest interpreter. Only one observation traverses GuestFrozenHistoryCapture, at claim field copying. These observations identify active paths in that sampling interval, not exact shares of total wall time or proof that a particular revision is reserialized.

The capture already batches funded aggregation and persists claim field and aggregation cursors. No evidence currently establishes a safe revision-keyed reuse boundary or shows that modifying capture batching would materially improve end-to-end time. Before changing custody or caching semantics, instrument per-operation guest poll count, decoded output bytes, capture count, per-stage time and revision identity; compare identical cold and warm runs. No performance code was changed.
