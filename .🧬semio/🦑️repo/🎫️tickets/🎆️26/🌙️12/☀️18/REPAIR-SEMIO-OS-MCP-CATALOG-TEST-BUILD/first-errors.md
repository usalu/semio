# 🩹 First Errors of `semio-os-mcp-catalog` (tests)

Workspace `Cargo.toml`, revision `tree-20261218T1200`, checked on g1-m11 at 2026-12-18T18:13:43Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-compiled-components -p semio-os-mcp-frame-projection -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📚️catalog-compiler/../🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs:288)

```text
error[E0433]: cannot find type `Path` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📚️catalog-compiler/../🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs:288:24
    |
288 |         let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    |                        ^^^^ use of undeclared type `Path`
    |
help: consider importing one of these structs
    |
293 +     use crate::plugin_paths_and_descriptor::Path;
    |
293 +     use std::path::Path;
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📚️catalog-compiler/../🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs:289)

```text
error[E0425]: cannot find function `find_repo_root_with_override` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📚️catalog-compiler/../🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs:289:17
    |
289 |         assert!(find_repo_root_with_override(Some(manifest)).is_err());
    |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing this function
    |
293 +     use crate::plugin_paths_and_descriptor::find_repo_root_with_override;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📚️catalog-compiler/../🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs:290)

```text
error[E0425]: cannot find function `find_repo_root_with_override` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📚️catalog-compiler/../🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs:290:17
    |
290 |         assert!(find_repo_root_with_override(Some(PathBuf::new())).is_err());
    |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing this function
    |
293 +     use crate::plugin_paths_and_descriptor::find_repo_root_with_override;
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📚️catalog-compiler/../🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs:290)

```text
error[E0433]: cannot find type `PathBuf` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📚️catalog-compiler/../🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs:290:51
    |
290 |         assert!(find_repo_root_with_override(Some(PathBuf::new())).is_err());
    |                                                   ^^^^^^^ use of undeclared type `PathBuf`
    |
help: consider importing one of these structs
    |
293 +     use crate::plugin_paths_and_descriptor::PathBuf;
    |
293 +     use std::path::PathBuf;
    |
```
