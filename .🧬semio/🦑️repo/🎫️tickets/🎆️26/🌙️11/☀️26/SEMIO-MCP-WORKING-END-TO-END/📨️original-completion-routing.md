# Original Completion Routing

The reactor admits `DocumentOriginalCompleted` through the retained completion receiver while preserving its event variant. Its registry path selects only original shared slots and never takes a continuation or a generic pending partial. Generic completion lookup, partial transfer, resolution and release exclude original slots. A mismatched event has no live instance and its donated input is retired without resolving either kind of slot.

The retained completion test now exercises successful and failed outcomes for both event variants with bounded work and paid source retirement. `repo test-file` on the including reactor-turn unit-3 host skipped the test because no fleet machine has the managed Rust tool; no test result was obtained from that run.
