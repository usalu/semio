# Cargo Catalogue Manifest

The test-file planner depends on `semio-framework-repo-build-catalogue` at the operations package path. The path lacked its Cargo manifest; the existing operations Rust source exposes the authored catalogue JSON. Added the package manifest pointing directly to that source, without duplicating it. Cargo workspace membership includes local path dependencies.

Offline `cargo metadata --no-deps` through `repo tools exec cargo` succeeded for the planner manifest. Full offline locked metadata could not run through that route because compiler ingress requires `repo cargo`; that launcher waited on unrelated edit-health failures. The canonical run should verify lock refresh and full compilation.
