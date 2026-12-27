# Block 5D viewer plan

The editor's 5D planar projection now lives once in the 5D snapshot model and takes an interaction flag. The editor enables its existing grip pick domain; the viewer uses the same authored geometry and camera with no pick metadata. The viewer registers Plan/Grundriss alongside World in a split layout. Both surfaces use the shared Canvas2d renderer and local camera gestures. Editor and viewer window labels are localized.

The existing language-neutral plan fixture moved to the Block shared fixture folder. The Rust editor test reads it using serde_json; the TypeScript test invokes the framework's pick implementation and independently calculates the grip bounds. A viewer regression checks the registered windows, absence of pick metadata, and mounted surface. The focused TypeScript test has been submitted through repo test-file and is awaiting the repository runner.

The 5D model's UI-contract dependency edge was added to six locks already containing that package. repo limits reports the same six preexisting missing IO/hub package graph edges documented in the IO lock report; no model dependency mismatch appeared. Rust compile and renderer journeys remain unverified.

A separate JavaScript check of the fixture's radius/angle-to-bounds formula passed. It does not execute the Rust projection or either renderer.

The viewer window declares no camera action. React's Canvas2d host only publishes setCamera when the window declares that view action, so viewer camera gestures remain local. The native renderer's dispatch behavior still needs a journey. A direct registered Bun test of the fixture oracle was submitted; it is also waiting for capacity.

The repository test-file request timed out after 300 seconds without a result. The direct registered Bun invocation remains queued for capacity; its run ID is 20261226T232326650Z-63500-gy3hy1.

The coordinator ran the focused fixture and site tests through the registered light Bun lane: receipt 20261226T232542646Z-72547-89oph5 finished with exit code 0, seven tests and 30 assertions, including both 5D fixture cases. The duplicate non-light Bun invocation was cancelled while unadmitted. Rust compilation and renderer journeys remain unverified.
