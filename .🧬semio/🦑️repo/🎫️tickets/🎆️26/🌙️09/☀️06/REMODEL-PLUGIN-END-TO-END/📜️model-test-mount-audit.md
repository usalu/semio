# Model test mount audit

The model manifest in live and frozen ddf3757dfb45 is byte-identical and declares neither serde_json nor semio-framework-test-original-snapshot-owners. This is the source of the managed lock refresh removing those direct dev edges; it does not prove an intentional test relocation.

The model library mounts snapshot/🦀️.rs, which in turn mounts buffers, reconstruction-results, thumbnails and mesh-handles. Their cfg(test) bodies directly use serde_json, for example buffers/🦀️.rs:186–225 and reconstruction-results/🦀️.rs:220–232. The model lib test target thus still requires a direct serde_json dev dependency; a transitive dependency is not a Rust extern prelude declaration.

The nonstandard model package 🧪️tests/📸️paged-snapshot/🦀️.rs directly imports semio_framework_test_original_snapshot_owners and serde_json, and 🧪️tests/📷️camera-capture/🦀️.rs directly uses serde_json. The model manifest explicitly mounts only region-corners and has no ordinary tests/ directory or references to those paths, so the two tests are not currently Cargo targets. No alternate mount was found within the Remodel tree. Restore their explicit test mounts and original-snapshot-owners plus serde_json dev declarations if retaining these intended fixtures; no evidence here shows their intentional relocation. This was source inspection only, no Cargo or edits to product files.
