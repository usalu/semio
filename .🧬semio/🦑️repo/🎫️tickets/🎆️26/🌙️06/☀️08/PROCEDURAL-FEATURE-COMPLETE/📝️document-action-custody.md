# Document preview action custody boundary

The new document evaluation and scene-page dispatches are not safely converted by replacing dispatch with admit_original_dispatch. No production edit was made in this investigation.

## Applicability

In 🧵️preview-eval/⏯️tool-run/🦀️.rs, the document-evaluation branch arms its latch before constructing the action, while the page branch marks the page dispatched before constructing it. Both constructors in 🧵️preview-eval/🦀️.rs allocate an action string, object backing, object keys, and decimal demand ID; a page also allocates the content ID. These allocations currently precede any construction receipt. The page-slot quote covers the fixed page record, not these children.

ToolRunJobPort::admit_original_dispatch in 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/⏯️tool-run/🦀️.rs accepts an already-owned Option<Effect>. It can spend a turn growing the queue and leave the exact source in the caller, then move it on a later turn. It accounts for queue backing, not effect construction. A job that calls it must own the staged source through grant denial, owner contention, fault and cancellation and explicitly retire that source under paid turns. Marking the latch/page before an eventually denied or canceled admission would otherwise strand the request.

The queue has a controlled final-port retirement cursor that can retire retained effects; this does not establish cancellation while another port alias remains live. The current driver drain_tool_run_port in 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🧵️instance/🚀️action-dispatch-and-start/🦀️.rs moves every popped effect into the fixed typed outbox as OwnedHostEffect::independent(effect). The fixed outbox backing is admitted, and a full outbox restores the effect to the port, but the transfer carries no originating run identity or cancellation authority. Queue admission alone does not prove that a canceled or replaced run can revoke an already moved document effect or retire it under its original owner. The document receiver stale-demand checks can suppress a stale response; they do not prove construction and transfer custody or paid retirement.

## Required design

1. Introduce a bounded original-action construction owner with explicit birth quotes and progress for the exact DslValue::Object backing, strings, decimal conversion and action. Preserve each admitted partial child and provide paid cancellation retirement. Use fixed stack decimal encoding or an equivalently accounted conversion; never cold-build the full effect to measure it.
2. Retain one pending action and its document demand/page identity in the run across turns. Revalidate run identity, demand and page before committing the latch or page state and before handing off. Handle denial, cancellation, stale demand, replaced run, and owner contention without losing or duplicating a request. Queue admission progress must be charged to the current grant and source retained until actual transfer.
3. Extend the port-to-outbox transfer with originating run identity and authority, and define cancellation/revision behavior for effects resident in either queue or already handed to the host. Transfer ownership and retirement receipts across that boundary; a stale queued action must be retired on paid turns, not dropped. Ensure unrelated existing window actions keep their existing behavior unless separately converted.
4. Add schema-first neutral scenarios and an independent oracle for denied construction and queue capacity, queue-full restore, cancellation at every intermediate frontier, replacement and stale demand, exactly-once delivery, and multi-page progression; add native heap/retirement and mounted host tests. Run scoped limits and Rust and browser acceptance before claiming completion.

This is a cross-framework lifecycle change, rather than a local substitution: the existing queue admission API covers only queue allocation and the driver deliberately discards producer identity. The native test/build was not run; the coordinator requested no concurrent Cargo job. No whole-ticket generated folder was touched.

## Reactor publication follow-up

The transfer gap extends beyond the typed outbox. PluginApp::take_typed_operation_effect returns Option<Effect>, and the instance implementation removes the OwnedHostEffect wrapper. In ⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs, advance_typed_operation_output immediately calls encode_wire_serialized on the returned value. That encoder calls to_value, recursively orders objects into new vectors, and encodes to a Vec<u8>; the source is then dropped. This path has no run-owned receipt, incremental cancellation, or paid output/source retirement. Merely adding a run identity to the outbox or a port-level single slot would leave this downstream loss unchanged.

A retained building block does exist: OwnedProjectedPackWireCursor in 🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/📨️wire/🦀️.rs owns a FieldProjectionSource through measured, paged Pack encoding, grants, cancellation and source return. No FieldProjectionSource implementation for Effect was found. Adopting it requires an exact Effect projection and reactor publication path that transfers its paged wire and original source under run authority; the current PluginApp return type and exchange output cannot express that ownership.

## Neutral cases for the future contract

| Case | Expected custody and observation |
| --- | --- |
| Construction grant denied | No allocation or latch/page commit; original inline request remains retryable. |
| Queue allocation denied | Original staged effect remains with the run; no effect is delivered. |
| Outbox full | The same effect and run identity remain in port custody; FIFO order is unchanged. |
| Cancel before transfer | The pending original is retired under paid turns; no publication occurs. |
| Cancel after port transfer but before wire handoff | The same run owner withdraws and retires the effect and any partial wire; no publication occurs. |
| Cancel after final wire handoff | Handoff receipt establishes recipient custody; a late receiver must reject a stale demand. |
| Replaced or foreign run | Identity mismatch cannot consume or publish the pending effect. |
| Multiple pages | Each page is delivered at most once in order, and the next page waits on its own acknowledged predecessor. |

No production prerequisite was added in this follow-up: a port-only slot would be independently incomplete for the requested host custody, while introducing only a projection without a proven effect wire schema or an executable native validation would not establish an independently usable codec. Native builds remained prohibited by the coordinator.
