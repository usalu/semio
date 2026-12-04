# Cold View Model Fixture

The native cold test compilation log reports that `ViewModel` does not implement `Default`. The live Process fixture had the same initializer. Existing framework fixtures use `ViewModel::new` with explicit locale and terminology; the framework reexports both enums. The Process fixture now uses English and native terminology and retains its explicit window fields. The unused `ArtifactPack` import was also removed.

The existing `component_cold_process_patch` target covers the fixture. Its runtime needs the receipt-bound Process component WASM and hash; no duplicate compilation or test was started because the parent task owns the cold retry.
