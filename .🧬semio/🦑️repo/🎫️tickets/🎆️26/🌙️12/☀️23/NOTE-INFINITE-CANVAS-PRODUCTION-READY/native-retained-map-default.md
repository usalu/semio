# Native retained map default

The WASI build reported that `RetainedOrderedMap<String, NoteImageAsset>` lacked `NativeDefault`, preventing `NoteSnapshot` native record receiving from compiling. The retained map already has a native receiver for present object values. Missing fields instead need the default cursor.

The framework now gives retained ordered maps the same funded, pure, empty default cursor as other empty owners. Its generic bounds match the map’s `RetireOwned` implementation. A language-neutral empty-object fixture and an actual cursor regression check empty pages, serde JSON equivalence, funded placement and cancellation cuts.

The dependency path was checked locally. The focused Rust test and coordinated WASI build have not been run by this worker; their results require the coordinator’s shared build.
