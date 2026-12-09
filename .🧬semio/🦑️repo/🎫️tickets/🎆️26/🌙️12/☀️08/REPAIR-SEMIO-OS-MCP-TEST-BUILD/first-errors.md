# 🩹 First Errors of `semio-os-mcp` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m04 at 2026-12-08T17:51:23Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-infinite-board-normal-fill -p semio-os-infinite-board-dag-graph -p semio-os-infinite-board-dag-model -p semio-os-infinite-board-dag-host -p semio-os-infinite-directed-presentation -p semio-os-infinite-board-schema -p semio-os-infinite -p semio-framework-artifact-infinite-dag-vcs -p semio-framework-artifact-infinite-dag -p semio-os-mcp-plugin-runtime -p semio-os-mcp-hub-remote -p semio-os-mcp-inference-hub -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/../../🏠️workspace/🧪️tests/🔬️quick/🤖️headless-agent-and-pending-exchanges/🦀️.rs:104)

```text
error[E0433]: cannot find module or crate `semio_framework_diagnostic` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/../../🏠️workspace/🧪️tests/🔬️quick/🤖️headless-agent-and-pending-exchanges/🦀️.rs:104:64
    |
104 | ...e_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagno...
    |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_diagnostic`
    |
help: there is a crate or module with a similar name
    |
104 -     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
104 +     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_async::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
    |
help: consider importing one of these structs
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/../../🏠️workspace/🧪️tests/🔬️quick/🦀️.rs:3:1
    |
  3 + use crate::workspace_quick::Fault;
    |
  3 + use semio_framework::Fault;
    |
  3 + use semio_os_mcp_port::channel_port::Fault;
    |
  3 + use semio_plugin::Fault;
    |
help: if you import `Fault`, refer to it directly
    |
104 -     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
104 +     let wire = semio_framework_diagnostic::encode_fault_bytes(&Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/../../🏠️workspace/🧪️tests/🔬️quick/🤖️headless-agent-and-pending-exchanges/🦀️.rs:104)

```text
error[E0433]: cannot find module or crate `semio_framework_diagnostic` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/../../🏠️workspace/🧪️tests/🔬️quick/🤖️headless-agent-and-pending-exchanges/🦀️.rs:104:103
    |
104 | ...ic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
    |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_diagnostic`
    |
help: there is a crate or module with a similar name
    |
104 -     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
104 +     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_async::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
    |
help: consider importing one of these enums
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/../../🏠️workspace/🧪️tests/🔬️quick/🦀️.rs:3:1
    |
  3 + use semio_framework::FaultOrigin;
    |
  3 + use semio_plugin::FaultOrigin;
    |
help: if you import `FaultOrigin`, refer to it directly
    |
104 -     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
104 +     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/../../🏠️workspace/🧪️tests/🔬️quick/🤖️headless-agent-and-pending-exchanges/🦀️.rs:104)

```text
error[E0433]: cannot find module or crate `semio_framework_diagnostic` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/../../🏠️workspace/🧪️tests/🔬️quick/🤖️headless-agent-and-pending-exchanges/🦀️.rs:104:155
    |
104 | ...in::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
    |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_diagnostic`
    |
help: there is a crate or module with a similar name
    |
104 -     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
104 +     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_async::FaultCode::new(code), message));
    |
help: consider importing one of these structs
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/../../🏠️workspace/🧪️tests/🔬️quick/🦀️.rs:3:1
    |
  3 + use semio_framework::FaultCode;
    |
  3 + use semio_plugin::FaultCode;
    |
help: if you import `FaultCode`, refer to it directly
    |
104 -     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
104 +     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, FaultCode::new(code), message));
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/../../🏠️workspace/🧪️tests/🔬️quick/🤖️headless-agent-and-pending-exchanges/🦀️.rs:104)

```text
error[E0433]: cannot find module or crate `semio_framework_diagnostic` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/../../🏠️workspace/🧪️tests/🔬️quick/🤖️headless-agent-and-pending-exchanges/🦀️.rs:104:16
    |
104 |     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::F...
    |                ^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_diagnostic`
    |
help: there is a crate or module with a similar name
    |
104 -     let wire = semio_framework_diagnostic::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
104 +     let wire = semio_framework_async::encode_fault_bytes(&semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new(code), message));
    |
```
