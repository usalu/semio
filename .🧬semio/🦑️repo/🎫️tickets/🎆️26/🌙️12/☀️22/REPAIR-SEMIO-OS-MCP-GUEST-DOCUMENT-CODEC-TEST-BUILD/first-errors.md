# 🩹 First Errors of `semio-os-mcp-guest-document-codec` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T1200`, checked on g1-m10 at 2026-12-22T22:01:42Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-infinite -p semio-framework-artifact-infinite-dag-vcs -p semio-framework-artifact-infinite-dag -p semio-os-mcp-plugin-runtime -p semio-os-mcp-hub-remote -p semio-os-mcp-inference-hub -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-folder-pair -p semio-os-mcp-guest-document-codec -p semio-os-mcp-compiled-components -p semio-os-mcp-frame-projection -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs:275)

```text
error[E0425]: cannot find function `hub_socket_reactor` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs:275:28
    |
275 | ...   let _reactor = hub_socket_reactor().map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvariantViol...
    |                      ^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs:381)

```text
error[E0425]: cannot find function `hub_socket_reactor` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs:381:26
    |
381 | ...   let _reactor=hub_socket_reactor().map_err(|error|IoError::from_value_error(ValueError::new(ValueRefusalKind::InvariantViolate...
    |                    ^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🗂️guest-document-codec/../🪶️sqlite/🧪️tests/guest-input-slot.rs:21)

```text
error[E0432]: unresolved import `crate::guest_document_codec`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🗂️guest-document-codec/../🪶️sqlite/🧪️tests/guest-input-slot.rs:21:12
   |
21 | use crate::guest_document_codec::{guest_sqlite_import, guest_sqlite_import_coordinate};
   |            ^^^^^^^^^^^^^^^^^^^^ could not find `guest_document_codec` in the crate root
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs:275)

```text
error[E0425]: cannot find function `hub_socket_reactor` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs:275:28
    |
275 | ...   let _reactor = hub_socket_reactor().map_err(|error| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvariantViol...
    |                      ^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs:381)

```text
error[E0425]: cannot find function `hub_socket_reactor` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🗂️guest-document-codec/🦀️.rs:381:26
    |
381 | ...   let _reactor=hub_socket_reactor().map_err(|error|IoError::from_value_error(ValueError::new(ValueRefusalKind::InvariantViolate...
    |                    ^^^^^^^^^^^^^^^^^^ not found in this scope
```
