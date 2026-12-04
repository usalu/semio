# Development Speed Roadmap

The Draw run exposed two distinct problems. End-to-end verification can stop at an operation that needs more physical memory than the available machine can provide. The ordinary edit loop also pays for unrelated compilation and repeated setup well before it reaches that operation. Improve placement and the edit loop in parallel. Keep the existing source, artifact and runtime acceptance checks as the comparison baseline.

## 1. Place work using the exact operation's memory and readiness requirements

Give the scheduler, linker broker and native Wasmtime runner one typed host observation contract. Record raw available memory, estimated reclaimable compressed memory, pressure, sample age, predicted peak, reserve and readiness age as distinct fields. Show which requirement withheld an operation. Keep the linker's raw-memory policy until measurements support an explicit policy change.

Reserve compile, link, browser and native AOT phases separately. Let the next phase release or acquire its own reservation through the existing managed invocation. Route a link or Wasmtime check to a worker that has both fresh readiness and the requisite physical headroom. The Draw link needed about 5,996 MiB including margin, and the final admission sample showed 4,156 MiB raw. The earlier Wasmtime cold plan requested 8,412 MiB. A large telemetry number did not establish either admission. [Linker measurements](strict-linker-memory-samples-dec04.md) · [Native admission](wasmtime-resource-route-dec01.md)

**Verification.** Reproduce the raw and reclaimable disagreement in a scheduler fixture. An operation that needs raw memory stays unadmitted with its exact reason. A Ready worker with enough raw memory takes the operation. Stale readiness, worker loss, cancellation and parent grant release each get a terminal result. Measure queue time separately from execution time.

## 2. Make exact build and test outputs reusable across workers

Build on the existing verified local and fleet caches. Treat an eligible worker as a normal producer of exact linker outputs and native test evidence. Declare the input closure, target, toolchain, profile and output contract before dispatch. Verify the input identity and produced bytes when adopting an output. A failed transfer should resume from retained, independently verified units. For Wasmtime AOT, key the compiled artifact by exact component bytes, Wasmtime and engine configuration, target and CPU compatibility, and verify producer trust before loading it. Keep the Editor and Viewer lifecycle assertions as the runtime gate.

For dev, serve the last verified generation while a new candidate builds. Use a short final freshness and identity check before promotion. Preserve the active serve owner's data directory and retain a previously verified generation for a tested rollback. This also gives agents a stable target while another agent edits shared sources. [Strict live flow](strict-live-flow-audit.md) · [Remote native limitations](native-execution-route-refresh-dec04.md)

**Verification.** Reproduce a cancelled build and adopt the same-key completed output on a retry. Change one input or engine option and require the expected cache miss. Test failed promotion and rollback with the same persisted drawing. Report exact cache reuse, bytes transferred, and time to the first painted frame.

## 3. Shorten the typical Draw edit loop with explicit package boundaries

Keep the fast Editor suite focused on interaction, mutation, selection and history. Put independent cross-format decode and round-trip assertions in registered interoperability companions. Retain all of them in the full owner test target. Draw's production Write path separately pulls in format implementations such as XML and DWG. Give those implementations explicit composition boundaries so focused Editor tests can use the contracts while the shipped plugin and full integration suite still exercise every declared format.

A partial reduction already moved the PDF assertion onto the graph-projection owner. The observed plans differed by 57 units across different source snapshots, so use a feature-resolved reverse graph and a controlled before-and-after run to measure the next change. The member decoder also exceeded its 1,536 MiB library budget repeatedly. If profiling justifies a split, separate genuinely non-generic parse or comparison work into its own compilation owner and preserve typed receiving, cancellation and retirement. Moving the existing wrapper alone leaves the expensive generic instantiation intact. [Native dependency audit](native-dependency-audit.md) · [Decoder audit](member-decode-carving-audit-dec04.md)

**Verification.** Compare warm and cold builds on the same source baseline and toolchain. Require fewer feature-resolved dependencies, less wall time, and lower peak memory where claimed. Run the full registered suites and independent format oracles after changing composition.

## 4. Remove repeated preparation work using verified receipts

Start with setup and artifact consumption. The strict descriptor emitter took 966.5 seconds, including 422.1 seconds in Cargo, 311.9 in setup, 111.8 in consumption and 64.7 in provenance. The native Editor path also recorded two registry scans taking about 30 to 33 seconds each, and a source snapshot took about 61 seconds. Instrument the expensive owner boundaries with elapsed time, verified bytes, cache hits and invalidation reason. If two scans have the same inventory and authority, reuse one receipt through the managed invocation with explicit invalidation. If they differ, keep each check and narrow the input set with evidence. Capture the affected source closure when the graph and receipt prove it, with a coherent fallback when the inventory is uncertain. [Measured development notes](progress-and-development-speed-dec03.md) · [Provenance audit](strict-provenance-audit-dec04.md)

**Verification.** Use the same source and toolchain to compare a clean build, a hot no-op, a one-file Draw edit and a shared framework edit. Insert an edit between verification and publication and require the correct recheck or refusal. Track the cost of the proof as a build phase.

## 5. Give every agent the same view of a running job

Make every long-running command return a durable job ID, accepted source generation, current phase, progress, last heartbeat, reservation, next admission condition and terminal receipt. Support reattaching and cancelling by job ID from another agent. Share a running job when its inputs and goal are identical. Keep its process ownership independent of any one chat. Expose one fast Editor target, one full Draw acceptance target, and a read-only status command that links directly to the latest receipt.

**Verification.** Start a job in one test session, observe it in another, then terminate the first test session. The second session can recover the same job status and its true terminal result without submitting a duplicate. Cover heartbeat loss, absent pause receipts and stale readiness with distinct diagnostics. Measure time to first useful status, duplicate work and lost-runner rate. [Scheduler custody findings](strict-runner-loss-diagnosis-dec04.md)

## Delivery order

- **First:** Show exact admission reasons, make job handles reattachable, and establish a verified placement route for heavy links and native AOT. This addresses the failure to finish the strict Draw run.
- **Next:** Own the fast Editor and full integration targets separately and measure their actual feature-resolved closures. In parallel, instrument setup and consumption and eliminate the largest verified duplicate work.
- **Then:** Add receipt-backed generation promotion and rollback. Extend the same interfaces to other plugin owners once Draw proves the cold, warm, edit, cancellation and worker-loss cases.

Use the Draw measurements as the starting baseline. Track median and tail latency for warm edits, cold acceptance, queue time by phase, raw peak memory, exact cache reuse and time to a terminal verdict. Compare every speed change with the same acceptance criteria, source conditions and toolchain.
