# 🩹 First Errors of `semio-os-flow-host-laws` (tests)

Workspace `Cargo.toml`, revision `tree-20261218T1200`, checked on g1-m14 at 2026-12-18T19:55:09Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-invocation -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring -p semio-os-flow-host-read -p semio-os-flow-host-receiving -p semio-os-flow-host -p semio-os-flow-host-preview-status -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../📤️publication/📡️invocation/📥️origin-work/🧪️laws/🦀️.rs:19)

```text
error[E0599]: no method named `test_diagnostic` found for struct `semio_os_flow_host_invocation::FlowInvocationOriginWork` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../📤️publication/📡️invocation/📥️origin-work/🧪️laws/🦀️.rs:19:134
   |
19 | ...d);let phase=work.test_diagnostic();assert!(fx(RetainedCloneGrant{maximum_items:0,..original_grant},|effect|work.advance(&source,...
   |                      ^^^^^^^^^^^^^^^ method not found in `semio_os_flow_host_invocation::FlowInvocationOriginWork`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../📤️publication/📡️invocation/📥️origin-work/🧪️laws/🦀️.rs:19)

```text
error[E0599]: no method named `test_diagnostic` found for struct `semio_os_flow_host_invocation::FlowInvocationOriginWork` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/../📤️publication/📡️invocation/📥️origin-work/🧪️laws/🦀️.rs:19:302
   |
19 | ...);assert_eq!(work.test_diagnostic(),phase);
   |                      ^^^^^^^^^^^^^^^ method not found in `semio_os_flow_host_invocation::FlowInvocationOriginWork`
```
