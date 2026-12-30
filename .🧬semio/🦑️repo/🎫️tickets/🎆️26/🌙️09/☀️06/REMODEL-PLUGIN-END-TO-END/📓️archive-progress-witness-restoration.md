# Archive progress witness restoration

The witness owner, actor activation binding in module-loader and drain baseline/revision check were still live. The channel adapter had lost the lease fields, status observation and retirement; those slices were restored for existing load, copy and merge callbacks. Actual statuses still pass to the caller unchanged after abort, but aborted callbacks do not update the witness; the observer ends in `finally` and instance retirement/disposal removes its owner. The `calmAfterLoad` timer already retained the `new Promise<void>` annotation. Mounted folder ingress was absent from the adapter and is separately owned by the coordinating worker.

Focused Bun tests for the existing witness and adapter passed: 4 tests, 24 assertions. No full typecheck or browser run was performed.

## Scoped compiler follow-up

The adapter lease now permits an unavailable activation witness, matching its guarded module-loader callback. A new focused test confirms normal progress forwarding when the callback returns undefined. The implemented addressed command adapter is now declared with its actual `unknown` invocation and existing view, dispatch and response types. Generated `ArtifactKindSpec` exposes `name`, not `label`; the renderer handle Pick and its artifact-request title consumer now use that generated field. Focused witness, copy and mounted-folder adapter tests pass: 7 tests, 33 assertions. The scoped TypeScript compiler rerun is owned by the coordinating worker; no full build or browser run was started.
