# VDI 3805 Workspace Manifest Repair

Warm host staging failed because sheet checks inherited the check-evidence crate from the VDI 3805 workspace without a corresponding workspace dependency. The workspace manifest now points to the existing check-evidence crate.

Validation: `validate-vdi3805-manifest.ts` invokes Cargo metadata without building and verifies the dependency resolves; `inspect-vdi3805-dependencies.ts` independently parses all listed member manifests with Bun's TOML parser and reports no missing direct inherited workspace dependencies. No host build or GIS end-to-end execution was performed for this repair.
