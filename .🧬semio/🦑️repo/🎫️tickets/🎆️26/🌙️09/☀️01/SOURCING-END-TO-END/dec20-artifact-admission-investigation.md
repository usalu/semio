# Artifact Admission Investigation

The retained playground run `dec20-sourcing-06` failed in the descriptor emitter prerequisite: `proc-macro2`'s build script exited 78 because its compiler broker reported a zero-byte parent memory allowance and refused admission. The Rust compiler did not report a source error. The separate resident-server reservation activated at 3840 MB after the build began; that message alone does not establish that the compiler owns that reservation.

The observed admission messages come from the TypeScript artifact broker. `parentCompilerMemoryAllowanceBytesV1` derives the allowance from the live authenticated parent reservation and deliberately returns zero for a missing, lent, quiet, or mismatched grant. `awaitArtifactParentCompilerMemoryV1` requests an upgrade for a verified quiet grant and waits for a verified lent grant, but fails closed for a missing grant. Existing portable fixtures explicitly require that behavior. The native broker's launcher attaches its own verified allowance separately. No safe change can be inferred from this log without identifying which inherited grant the failing artifact carried and why its live receipt was unavailable. Do not copy the unrelated resident-server reservation or treat an unverified claim as capacity.

## Compiler Unit Reporting

The artifact admission callback now exposes the broker's completed unit records to the existing Cargo progress publisher. The diagnostic sink reports completed, reused and failed units with CPU time and peak resident memory; its bounded updates and final settlement use the bilingual schema. Existing artifact-record progress schema labels and cadence were restored. The diagnostics tests pass, including a SQLite aggregation oracle. The artifact broker test is blocked during module loading by the unrelated missing `createPressureCheckpointsV2` export in the live warden pressure-checkpoint module; it has not yet verified the callback end to end.

After the checkpoint export appeared, the focused broker test advanced to a second unrelated module-load failure: `warden/handover` expects `$defs.OwnerClaim`, which is absent from its schema. The warden owner has been notified.

With the warden exports and schema restored, the artifact admission suite passed all 15 tests, including the callback's empty initial state and its completed record received through the real broker socket. The diagnostics suite passed all 3 tests.

## Funded Retirement Authority

The persistent receiver now loads the protocol, funded retirement and intent implementations, child allocation authority, and recovered claim witnesses together before publishing any bindings. All imports are literal so sealed source capture follows the lazy closure. The focused loader and retirement tests passed 11 cases. Expanded cleanup tests exposed three incorrect fixture injections; these now exercise the real post-body recheck and both close and combined body/close errors, and all 10 recovered reader tests pass.

A separate completion test remains failing: it expects a fifth retirement argument that the actual reader deliberately rejects. Fixed currently issues a mapping-read token, not a retirement writer, and its backend does not advertise recovered mounted retirement. The test's mocked writer APIs are absent from the implementation. A valid implementation requires an actual issued exclusive mapping and cleanup writer, plus closure and release proof; a read token or a caller-provided object cannot stand in for that authority.
