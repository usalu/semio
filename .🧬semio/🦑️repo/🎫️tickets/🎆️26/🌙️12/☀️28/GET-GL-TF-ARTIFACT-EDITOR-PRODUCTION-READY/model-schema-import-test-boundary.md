# Model-schema import test boundary

The existing neutral import suite is now the explicit `import-contract` integration target. It imports the shipped schema crate's public importer and snapshot types; the original fixture paths, assertions and independent `gltf` reader are unchanged. The importer no longer includes that suite in its lib-test unit. The existing `buffer-overlay` integration target and its dev dependency remain intact. No runtime API or behavior changed.

`repo limits --json` on the model-schema manifest reports no over-limit rows; its host lib-test peak is 3,916 active lines and 216,023 source bytes, near the 4,000-line and 262,144-byte limits. This is advisory and does not prove a frozen managed compiler graph. Cargo metadata accepted the workspace and manifest. Native compilation and execution of both the lib tests and `import-contract` target remain pending; do not infer test success from metadata or the limits result.
