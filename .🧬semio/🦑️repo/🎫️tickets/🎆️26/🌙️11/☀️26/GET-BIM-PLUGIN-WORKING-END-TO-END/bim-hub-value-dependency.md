# BIM Hub Value Dependency

The WASM build failed with E0433 from `dyn_enum_close!` expanding `__semio_dispatch_PluginApp`: the generated code references `semio_framework_value`, but the BIM hub crate did not declare that dependency. The hub workspace already supplies the dependency; peer compositions such as energy and DAG declare it directly. Added the workspace dependency to the BIM hub manifest and its dependency to the existing hub lockfile entry.

`repo limits` passed for both changed files. A Rust build is pending the coordinated cached retry; the prior 1607 MB library measurement was a warning, not the terminal error.
