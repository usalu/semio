# Native Hub owner provenance

The native shell plugin state now owns a source-qualified Hub ownership registry. A source is the exact Hub origin and space ID. Successful mounts record the selected native package and exact `ProgramBridgeEntry` tenure; recording rejects mismatched plugin ID, manifest version, package ID or component hash. Resident classification returns package metadata only when both the source and `same_native_identity` match. Equal paths or bytes on a separately created entry do not transfer ownership.

Suppression is keyed by source and plugin ID, independent of catalogue generation. Restore clears only the specified source's suppression. Retire removes only the source and exact entry it owns. Pruning removes owners whose exact entry no longer resides while retaining explicit suppressions. The caller publishes a batch first and then records its committed entries; the registry itself performs no install, retirement or UI action.

The neutral source/tenure matrix passed Ajv and SQLite in `20261227T162220747Z-8722-ah536b`. A Rust law uses real `ProgramBridgeEntry::from_wasm` values including a separately constructed entry with the same bytes and path, source switches, suppression, pruning, version refusal and retirement. Rust compilation and runtime publication are not yet verified; no duplicate managed build was started.

The ownership registry is cloneable for staged publication. `resident_source` returns a source only when the exact resident tenure matches; its Rust law also verifies a clone remains unchanged when the live registry is pruned or replaced. Rust execution remains pending managed admission.
