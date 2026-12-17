# BIM projection reserved-job import

Retained source cut `a8d7a23cd064` failed `semio_plugin_decl_projection` E0432 because its standalone crate root imports `crate::ArtifactReservedJob`. The trait belongs to `semio_plugin_original_job_ownership`, which already is a direct dependency of the projection manifest and appears in both retained and current Cargo.lock. The parent job crate reexports the same trait, but cannot supply it through the projection crate root.

The current live projection file now imports `semio_plugin_original_job_ownership::ArtifactReservedJob` after the parent applied the fix. Its producer already implements `InteractiveJob` and `ArtifactReservedJob` with identical generic bounds. The projection root and four included implementation files have no remaining `crate::` references. This is a static audit only; the fixed cut has not been compiled here.
