# Store engine source boundary

The protocol 28 joint component source admission rejected `semio-os-store-engine` at 266,061 of 262,144 source bytes. The compile had not started. The existing engine-close, engine-core and engine-bundle packages now own the corresponding close witnesses, the history finalization/supersession types, and persisted pair event preparation. The engine retains the identity check, the ingest loop, the Drop assertion and the original `ManuallyDrop::take` sequence. The engine's public reexports preserve the original entry points.

The measured current source boundary is 256,060 bytes for the host test closure and 3,489 active lines for the WebAssembly closure. `repo limits` reports zero violations for the engine, close and bundle package manifests. The bundle gained the existing `semio-framework-pack` path dependency, recorded in the root, framework and Hub lockfiles. Traversing the root lock graph from Pack found no dependency path back to the bundle.

A focused comparison against held snapshot `819616d6487f` verified the exact terminal-empty expression, the same teardown sequence, the same pair decoding and event preparation body, and unchanged history enum declarations. The sole expression qualification replaces the former forwarding method with the same `StoreOwners` call. The one-job managed native Cargo check waited for capacity for over 13 minutes and was cancelled before compilation so the release reservation can proceed. Compile-level validation and the release build remain necessary.

The scoped Git whitespace check for the changed engine tree and three lockfiles passed.
