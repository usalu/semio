# Outbox retained envelope ownership type

The worker’s `ArtifactState.exactLocalEnvelopes` now holds a local `OwnedExactEnvelopeV1`: its exact wire envelope, byte and message amounts stay readonly, while the shared charge’s remaining-row count and the capture permit, deferred retirement action and draining flag reflect the existing mutable custody lifecycle. The persisted and wire envelope types are unchanged.

An isolated TypeScript compiler test, extracted from the actual state declaration, failed on the missing charge and capture fields before the change and passed afterward. It also checks that the exact envelope and original charge cannot be assigned and that the retirement action remains a closed union. Two focused Bun tests execute the real outbox admission, release, withhold and capture retirement functions with isolated transport ports: shared atomic charges survive a captured row, only the matching permit retires it, withholding defers the charge, and persisted rows contain no capture metadata.

The existing broader outbox suites could not start because the shared checkout is missing the `afterFolderCaptureRetirementV1` export imported by folder/session code. The focused runtime tests use isolated ports and do not claim those broader integrations passed. No global typecheck or native build was run.
