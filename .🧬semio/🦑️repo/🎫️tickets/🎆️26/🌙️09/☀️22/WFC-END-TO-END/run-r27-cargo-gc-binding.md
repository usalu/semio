# Cargo GC Shared Image Lease Binding

The safe Cargo cache dry-run 20261220T204542113Z-29402-j1hbtl returned a delegated ReferenceError for withNativeDirectorySharedReadV1. The collector called it without importing the existing directory shared-read port. Added the public port import to the collector without changing the enclosing lease. A focused unleased Bun test uses the TypeScript parser to inspect the binding and imports the actual exported function (20261220T204801728Z-34518-xzju9j passed). This proves source binding, not a complete collection.

A normal dry-run after the source change (20261220T204637196Z-31392-sr26po) still returned the old ReferenceError; its selected implementation was not proved current. No actual collection, resizing, or cleanup was performed.

The browser component driver wraps the settled attempt in retryNativeBuildLaneStorageV1 (OS plugin driver-stages line 331), which only invokes lane.recoverStorage when the failure carries the matching lane device. The watchdog constructs its reserve error with a device only when the lane is uniquely constrained and no stage/replay effects have begun, among other checks. The captured error does not print that device, so the record does not establish whether attribution failed or recovery declined.
