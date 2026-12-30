# Descriptor batch admission

Run 20261226T213040659Z-77617-0ukx2y was running and unverified at the single status poll; its output tail showed 469 of 1575 graph owners taken, at handover 2 of 3.

The documented `repo components describe <plugin-id…> --profile prototype` accepts smaller ID sets. The producer resolves the exact selected component plan, performs the normal owner preparation (a witnessed current preparation receipt is reused), and invokes the same warm component driver in write mode. Each selected component is described and receipted as it links. Thus separate subset invocations are a legitimate way to complete remaining descriptors, with ordinary validation and receipts; they must cover every stale ID and the global descriptor check must still pass.

The observed invocation enters `workspace:components` before those arguments reach the producer. A smaller argument set is not established to reduce that graph target’s admission or solve the 1575-owner planning cost. No second planner was started and no guarantee of progress from batching is inferred.
