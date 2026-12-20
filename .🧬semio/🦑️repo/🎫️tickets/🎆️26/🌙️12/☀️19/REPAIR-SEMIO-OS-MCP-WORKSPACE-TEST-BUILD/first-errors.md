# 🩹 First Errors of `semio-os-mcp-workspace` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m10 at 2026-12-19T04:48:06Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-compiled-components -p semio-os-mcp-frame-projection -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/../🏠️workspace/🪪️headless-workspace-state/🦀️.rs:15)

```text
error[E0432]: unresolved import `semio_os_mcp_schema::schema::untrusted_content_sha256_cancellable`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/../🏠️workspace/🪪️headless-workspace-state/🦀️.rs:15:129
   |
15 | ...untrusted_content, untrusted_content_sha256_cancellable};
   |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no `untrusted_content_sha256_cancellable` in `schema`
   |
help: a similar name exists in the module
   |
15 - use semio_os_mcp_schema::schema::{UntrustedAuthors, UntrustedProvenance, UntrustedRevision, UntrustedSource, untrusted_content, untrusted_content_sha256_cancellable};
15 + use semio_os_mcp_schema::schema::{UntrustedAuthors, UntrustedProvenance, UntrustedRevision, UntrustedSource, untrusted_content, untrusted_content_sha256};
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/../🏠️workspace/🪪️headless-workspace-state/🦀️.rs:15)

```text
error[E0432]: unresolved import `semio_os_mcp_schema::schema::untrusted_content_sha256_cancellable`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/../🏠️workspace/🪪️headless-workspace-state/🦀️.rs:15:129
   |
15 | ...untrusted_content, untrusted_content_sha256_cancellable};
   |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no `untrusted_content_sha256_cancellable` in `schema`
   |
help: a similar name exists in the module
   |
15 - use semio_os_mcp_schema::schema::{UntrustedAuthors, UntrustedProvenance, UntrustedRevision, UntrustedSource, untrusted_content, untrusted_content_sha256_cancellable};
15 + use semio_os_mcp_schema::schema::{UntrustedAuthors, UntrustedProvenance, UntrustedRevision, UntrustedSource, untrusted_content, untrusted_content_sha256};
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/../🏠️workspace/🪪️headless-workspace-state/🦀️.rs:63)

```text
error[E0425]: cannot find type `RetainedGuestInferences` in module `crate::inference_facade`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/../🏠️workspace/🪪️headless-workspace-state/🦀️.rs:63:61
   |
63 |     pub retained_guest_inferences: crate::inference_facade::RetainedGuestInferences,
   |                                                             ^^^^^^^^^^^^^^^^^^^^^^^ not found in `crate::inference_facade`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/../🏠️workspace/🪪️headless-workspace-state/🦀️.rs:63)

```text
error[E0425]: cannot find type `RetainedGuestInferences` in module `crate::inference_facade`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/../🏠️workspace/🪪️headless-workspace-state/🦀️.rs:63:61
   |
63 |     pub retained_guest_inferences: crate::inference_facade::RetainedGuestInferences,
   |                                                             ^^^^^^^^^^^^^^^^^^^^^^^ not found in `crate::inference_facade`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/../🏠️workspace/🛂️gateway-backend/🏗️open-and-discovery/🦀️.rs:9)

```text
error[E0063]: missing field `retained_guest_inferences` in initializer of `headless_workspace_state::HeadlessWorkspace`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/../🏠️workspace/🛂️gateway-backend/🏗️open-and-discovery/🦀️.rs:9:9
  |
9 |         Self {
  |         ^^^^ missing `retained_guest_inferences`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/../🏠️workspace/🛂️gateway-backend/🏗️open-and-discovery/🦀️.rs:9)

```text
error[E0063]: missing field `retained_guest_inferences` in initializer of `headless_workspace_state::HeadlessWorkspace`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪟️workspace-host/../🏠️workspace/🛂️gateway-backend/🏗️open-and-discovery/🦀️.rs:9:9
  |
9 |         Self {
  |         ^^^^ missing `retained_guest_inferences`
```
