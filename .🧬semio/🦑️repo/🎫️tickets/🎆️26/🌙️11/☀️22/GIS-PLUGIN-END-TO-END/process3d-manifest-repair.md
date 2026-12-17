# Process3D Workspace Manifest Repair

Warm host staging failed when Cargo loaded the Process3D play member: it inherited `process3d-edit-store`, which was absent from the workspace dependency table. Further Cargo metadata checks exposed additional missing inherited dependencies for recently split Process3D and framework crates. The workspace manifest now maps those dependencies to their existing crate manifests, including the cut-planning package alias.

Validation: `SEMIO_LANGUAGE=en repo <ticket>/validate-process3d-manifest.ts` successfully ran Cargo metadata without building and verified the play store dependency resolves to store-preparation. `inspect-process3d-dependencies.ts` independently enumerates missing direct workspace-inherited dependencies using Bun's TOML parser. No host build or end-to-end GIS execution was performed as part of this repair.
