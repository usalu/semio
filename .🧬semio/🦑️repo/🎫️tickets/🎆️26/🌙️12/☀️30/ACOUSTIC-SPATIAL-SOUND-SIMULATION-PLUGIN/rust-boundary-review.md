# Acoustic Rust boundary review

Reviewed room, specular, editor and Hub crate roots, manifests, module imports, exported room functions and literal Rust includes after the module split. All literal `include_str!` and `include_bytes!` paths in these crates resolve. Referenced room APIs are public, and each directly referenced `semio_*` crate is declared in the corresponding manifest. `semio_format` occurrences are module paths through `protocol` or `store`, not standalone crate references. No confirmed boundary mismatch was found.

This was a static review, not a Rust compilation or test run. Heavy Cargo checks were already queued by the coordinator.
