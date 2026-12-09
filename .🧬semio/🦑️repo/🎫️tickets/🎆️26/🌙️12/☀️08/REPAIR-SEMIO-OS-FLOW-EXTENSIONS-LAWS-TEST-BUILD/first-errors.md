# 🩹 First Errors of `semio-os-flow-extensions-laws` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:14:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-flow-host -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow -p semio-framework-artifact-flow-flow-snapshot-laws -p semio-framework-artifact-flow-flow-model -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document -p semio-os-flow-component -p semio-os-flow-extensions-laws -p semio-os-flow-extensions -p semio-os-vcs-history-page-stack -p semio-os-vcs -p semio-os-vcs-owned-apply -p semio-os-vcs-entity-identity -p semio-os-vcs-tests -p semio-os-pack-tools -p semio-os-pack -p semio-os-run -p semio-os-store-retirement -p semio-os-store-engine-checkpoint-graph -p semio-os-store-engine-branch -p semio-os-store-engine-live`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:167)

```text
error[E0433]: cannot find module or crate `semio_plugin_extension` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:167:54
    |
167 | ...rop(&mut self){use semio_plugin_extension::extension_runtime_lift::ExtensionResourceOwner;self.owner.begin_close();let caller=se...
    |                       ^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_extension`
    |
    = help: if you wanted to use a crate named `semio_plugin_extension`, use `cargo add semio_plugin_extension` to add it to your `Cargo.toml`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:7)

```text
error[E0433]: cannot find module or crate `semio_plugin_extension` in this scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:7:6
  |
7 |  use semio_plugin_extension::extension_runtime_lift::ExtensionResourceOwner;
  |      ^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_extension`
  |
  = help: if you wanted to use a crate named `semio_plugin_extension`, use `cargo add semio_plugin_extension` to add it to your `Cargo.toml`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:238)

```text
error[E0433]: cannot find module or crate `semio_plugin_extension` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:238:6
    |
238 |  use semio_plugin_extension::extension_runtime_lift::ExtensionResourceOwner;
    |      ^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_extension`
    |
    = help: if you wanted to use a crate named `semio_plugin_extension`, use `cargo add semio_plugin_extension` to add it to your `Cargo.toml`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:20)

```text
error[E0433]: cannot find module or crate `semio_plugin_extension` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:20:497
   |
20 | ...s_on_this_thread(||semio_plugin_extension::inference_gateway::ArtifactInferenceGateway::new(71,3,&request));assert_eq!((heap.requ...
   |                       ^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin_extension`
   |
   = help: if you wanted to use a crate named `semio_plugin_extension`, use `cargo add semio_plugin_extension` to add it to your `Cargo.toml`
help: consider importing this struct
   |
 2 + use semio_plugin::ArtifactInferenceGateway;
   |
help: if you import `ArtifactInferenceGateway`, refer to it directly
   |
20 -   let mut caller=sdk_fixture_caller();let grant=RetainedCloneGrant{maximum_copy_bytes:copy,..SDK_NORMAL_TEST_POLICY};let request=serde_json::to_vec(&serde_json::json!({"owner":"same source 雪".repeat(128),"canonicalPayload":[1,2,3]})).unwrap();let oracle:serde_json::Value=serde_json::from_slice(&request).unwrap();assert_eq!(oracle["canonicalPayload"],serde_json::json!([1,2,3]));let pointer=request.as_ptr();let(mut gateway,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_plugin_extension::inference_gateway::ArtifactInferenceGateway::new(71,3,&request));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
20 +   let mut caller=sdk_fixture_caller();let grant=RetainedCloneGrant{maximum_copy_bytes:copy,..SDK_NORMAL_TEST_POLICY};let request=serde_json::to_vec(&serde_json::json!({"owner":"same source 雪".repeat(128),"canonicalPayload":[1,2,3]})).unwrap();let oracle:serde_json::Value=serde_json::from_slice(&request).unwrap();assert_eq!(oracle["canonicalPayload"],serde_json::json!([1,2,3]));let pointer=request.as_ptr();let(mut gateway,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ArtifactInferenceGateway::new(71,3,&request));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
   |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:12)

```text
error[E0599]: no method named `begin_close` found for struct `semio_os_flow_extensions::ExtensionEvaluationResources` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:12:38
   |
12 |   caller.cancel().cancel_now();owner.begin_close();for turn in 0..65536{if owner.terminal_is_empty(){break}let(result,heap)=semio_fr...
   |                                      ^^^^^^^^^^^ method not found in `semio_os_flow_extensions::ExtensionEvaluationResources`
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️extension/📦️packages/🦀️rust/../../🛬️lifted/🏃️runtime/../../🚪️retirement/🦀️.rs:38:8
   |
38 |     fn begin_close(&mut self);
   |        ----------- the method is available for `semio_os_flow_extensions::ExtensionEvaluationResources` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `ExtensionResourceOwner` which provides `begin_close` is implemented but not in scope; perhaps you want to import it
   |
 2 + use semio_plugin::ExtensionResourceOwner;
   |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:12)

```text
error[E0599]: no method named `terminal_is_empty` found for struct `semio_os_flow_extensions::ExtensionEvaluationResources` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:12:82
   |
12 | .....65536{if owner.terminal_is_empty(){break}let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||call...
   |                     ^^^^^^^^^^^^^^^^^ method not found in `semio_os_flow_extensions::ExtensionEvaluationResources`
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️extension/📦️packages/🦀️rust/../../🛬️lifted/🏃️runtime/../../🚪️retirement/🦀️.rs:41:8
   |
41 |     fn terminal_is_empty(&self) -> bool;
   |        ----------------- the method is available for `semio_os_flow_extensions::ExtensionEvaluationResources` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `ExtensionResourceOwner` which provides `terminal_is_empty` is implemented but not in scope; perhaps you want to import it
   |
 2 + use semio_plugin::ExtensionResourceOwner;
   |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:12)

```text
error[E0599]: no method named `close_step` found for struct `semio_os_flow_extensions::ExtensionEvaluationResources` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:12:218
   |
12 | ...turn(grant,|cx|owner.close_step(cx)));result.unwrap();let receipt=caller.receipt();assert_eq!((receipt.retained_capacity_bytes,re...
   |                         ^^^^^^^^^^ method not found in `semio_os_flow_extensions::ExtensionEvaluationResources`
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️extension/📦️packages/🦀️rust/../../🛬️lifted/🏃️runtime/../../🚪️retirement/🦀️.rs:40:8
   |
40 |     fn close_step(&mut self, cx:&mut semio_framework_job::StepContext<'_>) -> Result<PluginLifecycleStep, semio_framework_job::Origi...
   |        ---------- the method is available for `semio_os_flow_extensions::ExtensionEvaluationResources` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `ExtensionResourceOwner` which provides `close_step` is implemented but not in scope; perhaps you want to import it
   |
 2 + use semio_plugin::ExtensionResourceOwner;
   |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:12)

```text
error[E0599]: no method named `terminal_is_empty` found for struct `semio_os_flow_extensions::ExtensionEvaluationResources` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/⚖️laws/📦️packages/🦀️rust/../../../🧪️tests/🔬️unit/🦀️.rs:12:426
   |
12 | ...5)}assert!(owner.terminal_is_empty());sdk_fixture_close_owned(&mut caller,request,copy);let(_,heap)=semio_framework_trace::observ...
   |                     ^^^^^^^^^^^^^^^^^ method not found in `semio_os_flow_extensions::ExtensionEvaluationResources`
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️extension/📦️packages/🦀️rust/../../🛬️lifted/🏃️runtime/../../🚪️retirement/🦀️.rs:41:8
   |
41 |     fn terminal_is_empty(&self) -> bool;
   |        ----------------- the method is available for `semio_os_flow_extensions::ExtensionEvaluationResources` here
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `ExtensionResourceOwner` which provides `terminal_is_empty` is implemented but not in scope; perhaps you want to import it
   |
 2 + use semio_plugin::ExtensionResourceOwner;
   |
```
