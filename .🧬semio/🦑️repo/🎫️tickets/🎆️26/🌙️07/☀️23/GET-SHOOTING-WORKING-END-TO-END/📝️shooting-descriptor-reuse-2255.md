# Descriptor emitter reuse under release capacity

The existing release component driver already calls ensureFreshDescriptorEmitterV1 against its selected source root before opening the component compiler store. Its managed inspection checks the published emitter and retained source/Cargo provenance; a fresh tool is reused, and a missing, stale or unreadable one is rebuilt by the normal owner. A retained release handoff is accepted only through the issued original and verified reply/lease path. The explicit descriptor emitter pin path in the driver is restricted to prototype, not a way to force an older release tool.

The supported direct owner command is repo dev browser-describe shooting --snapshot-root <held exact source root>; this invokes the same release ComponentsScript describe path and its warm component-product checks. It is not a separate lower-cost descriptor-only authority, and an older checked artifact has not been proven fresh for this exact held source and Cargo closure. Fleet run exposes finite declared operations and no supported in-place transfer of this running native producer was established. No build, artifact, receipt, lease or process was changed in this audit.


## Growth wait behavior

The observed serde_core line asks for 1,499 MB total against a 768 MB grant because the broker adds driver overhead to a 256 MB unit; 256 MB is the unit estimate in that line, not necessarily a growth increment. The native growth schema declares an overhead attempt of 30,000 ms and a 30,000 ms grace. The display rounds the attempt up to whole minutes, so “within 1 min” does not itself establish a 60-second timeout. The source falls back to running the unit alone after an unsuccessful overhead request and may repeat the overhead attempt for later units.

The growth client books an authenticated cargo-growth supplemental worker, with batch priority and unit-growth:<parent> label, and validates its exact live ledger reservation before use. Scheduler prioritize supports waiting capacity IDs or labels, but the inspected live ledger had no growth waiter to target and the descriptor parent was already running. A temporary priority mark cannot create missing host memory; no evidence established an in-place safe resize or faster transfer for the already-running process. No policy, priority, worker, or process was changed.
