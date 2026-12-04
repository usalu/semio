# Cargo Warden Retry

The coherent Wasm log records a genuine host-danger cancellation of Cargo PID 94717, then admission of attempt 2, followed by the first cancellation as a terminal error. In the managed Cargo launcher, `requireNoHostWardenCancelBelowV1` threw from `consumeExecution` inside a requested tracked resource operation. Routing records a thrown child failure in its ancestor scopes even if an outer retry catches it, so subsequent admission encounters the retained first failure. This explains the observed sequence; it is not evidence that host capacity policy was wrong.

The Cargo launcher now reports only `HostWardenCancelledErrorV1` as a value through the tracked compiler and consumer scopes, waits for their normal settlement, and throws it into the existing warden retry loop outside those scopes. Ordinary errors still throw, cap and ceiling cancellations retain the existing non-retryable decision, failed capture consumers are not called for a cancelled execution, and cleanup failures are not suppressed. No capacity thresholds or policy changed.

The focused regression uses actual issued controls and tracked operations: a first danger cancellation is followed by a second successful child attempt; an independent SQLite JSON result checks the attempt trace. It also checks launcher wiring, unrecognized errors, no cancellation, and cap cancellation. Before the fix the targeted run failed because the new handoff was absent; afterward it passed (1 test, 8 assertions). The existing warden requeue tests passed (2 tests, 19 assertions). The managed `repo tools exec bun` test waited behind host capacity and was cancelled; the same pinned repository Bun executable was used directly for these small tests. No Cargo build was restarted, and no new physical warden cancellation or end-to-end retry was induced.

Files changed: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/🟦️.ts` and its `🧪️tests/🟦️.ts`.

## Hub Retry on 2026-12-04

At 11:41:22 CET the warden reported `semio_s_artifact_stdio_binary_mutations|host` at 1,566 MB against the 1,536 MB unlisted library ceiling. At 11:45:15 it cancelled the same local unit under danger from compressed memory at an observed 4,631 MB, with a recorded 768 MB grant; Cargo was also cancelled. The cancellation sample is not a proven lifetime peak.

The same-cut retry emitted the same unit key, a remote miss and a parked claim at 11:46, then reported waiting for broker headroom at 11:47. The available receipts do not yet establish that the retry received an adjusted grant.

### Frozen Binary Mutation Unit

In cut `41269d49705f`, the canceled `semio-s-artifact-stdio-binary-mutations` manifest declares 28 direct dependencies. Its Rust crate root mounts the mutation schema, binary and text mutation codecs, the editor and viewer, and invokes `dyn_enum_close!` for `VcsArtifactApp<EditorApp<BinaryEditor>>`. The mounted editor source is 504 lines and invokes `snapshot_details_editor_support!` and generic cold-replay document-store owner construction. The mutation enum has three variants, eight derives and two operation macro invocations; each of its three leaf records has nine derives. These are source-level expansion candidates, not measurements of compiler phases or proof of a particular allocation cause.

A focused source search found no editor or viewer references in the mutation schema and codec Rust files. A candidate boundary is therefore a mutation-and-codec crate consumed by a separate editor/viewer and application-dispatch crate, with the artifact composition depending on both. This separates heavy editor dispatch from mutation compilation; its sufficiency to reduce the observed peak remains to be measured.
