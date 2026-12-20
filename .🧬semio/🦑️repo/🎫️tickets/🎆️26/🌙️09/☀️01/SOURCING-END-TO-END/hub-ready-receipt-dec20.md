# Retained Hub Readiness Receipt

The managed Sourcing watcher waits for the owned ready receipt. Cut 08077c24aa6131e1e1421941b07443bc4f05d81d320324ed8b072b101990c802 and its active overlay contain a development owner that emits only the retained session and generic ready lines. Its retained child entry imports that owner and invokes run for this non-matrix launch. Therefore the watcher cannot advance to catalog verification on that cut even if the child starts successfully.

The live owner now emits the existing schema-validated receipt inside the live broker and retained source scopes, after the readiness helper verifies the same host and run. It requires the receipt run, digest, origin, data root and binary path to match the broker and host before publication. No credentials are emitted. The existing receipt schema is checked by Ajv and SQLite. The focused ready suite failed its publication assertion before the change and passed all three tests with 28 assertions afterward.

The running immutable cut does not contain this repair; a new retained capture is necessary. No managed owner or browser was started or stopped for this repair. The separate Process matrix expects a missing scoped session API; Sourcing uses the non-matrix run path and does not call that API. End-to-end acceptance remains unverified.
