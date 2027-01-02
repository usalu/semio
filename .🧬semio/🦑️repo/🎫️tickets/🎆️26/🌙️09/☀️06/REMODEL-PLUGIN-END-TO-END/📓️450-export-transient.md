# Export transient repair

450 failed because Export panel and setExportOption used three absent RemodelingTransient fields. Added export_unit, export_up and export_texture to both the derived transient and transient_root field inventory. Empty defaults retain the panel’s auto/original fallback; the writer still validates and preserves the other selections by cloning current state. ToValue, FromValue, SnapshotProjection, CanonicalJsonTree and NativeReceive are derived on the complete struct; the mutation canonical tree delegates to the snapshot.

A language-neutral fixture and focused Rust test cover successive choices, idempotence and invalid choices; Ajv validated the fixture. The Rust test and the next release compile remain pending. No heavy build was run.
