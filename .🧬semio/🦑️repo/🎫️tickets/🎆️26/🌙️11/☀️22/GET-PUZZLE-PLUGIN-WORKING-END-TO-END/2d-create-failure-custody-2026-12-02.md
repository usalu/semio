# Create Node Native Failure Custody

The kit now has a case-local resident owner for the exact `NativeReceivingFailure`. Its paid claim leaves the original failure in the source slot until admission succeeds; it offers borrowed full inspection and borrowed-kind reporting, paid exact handback, and controlled `RetainedCloneClose` admission, original Birth, original loan, and recovery. It holds an original Work binding until paid handback or cleanup. No failure domain is flattened.

The neutral JSON fixture and independent SQLite model pass one test with 14 assertions for denial, claim, handback and recovery. The Rust file parses, but has not been typechecked or tested through a real native decoder; its admission, receipt, interruption and retirement semantics remain unproven. This is a primitive only: no final Create Node Store driver is installed or wired to it, and callers must retain the unclaimed failure slot until claim succeeds. The model tests ownership conservation and is not native execution evidence.

## Native funded handback

`check-current-failure-custody-native.py` built and ran the actual custody module against the completed native testkit graph: one Rust test passed. It verifies denied claim and denied handback consume zero Work and preserve ownership, funded claim and exact handback retain the original owned failure string pointer and kind, and the returned failure retires through the real controlled retirement driver. This proves that specific primary-failure path; it does not yet test independent nested causes, interrupted custody cleanup, or final Store integration.

The older native cursor harness fails E0463 for its stale mutation/snapshot/records graph; the inverse receiving module therefore remains unverified against the current domain until a coherent graph or current WASIp2 diagnostics are available.
