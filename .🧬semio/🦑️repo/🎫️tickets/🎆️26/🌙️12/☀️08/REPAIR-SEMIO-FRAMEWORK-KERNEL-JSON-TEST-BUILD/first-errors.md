# 🩹 First Errors of `semio-framework-kernel-json` (tests)

Workspace `Cargo.toml`, revision `FS1b-20261208T045100-bbe733`, checked on g1-m01 at 2026-12-08T05:46:05Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-framework-runtime-language -p semio-framework-pack-json-source -p semio-framework-kernel-json -p semio-framework-capacity-growth-client -p semio-framework-capacity-ledger -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-child -p semio-framework-capacity-decision -p semio-framework-capacity-run-request -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-capacity-lanes -p semio-framework-host-capacity-growth-tests -p semio-framework-host-capacity-tests -p semio-framework-capacity-schema -p semio-framework-process-machine-state -p semio-framework-process-metrics -p semio-framework-native-image-grow -p semio-framework-native-image-shard-growth -p semio-framework-native-directory-grow -p semio-framework-native-storage-contract -p semio-framework-process-stdio -p semio-framework-physical-lock`

## Error 1 (🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:56)

```text
error[E0425]: cannot find type `Effect` in this scope
  --> 🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:56:36
   |
56 |   "openPluginInstance"=>{let value:Effect=serde_json::from_str(&text).unwrap();assert_eq!(serde_json::to_string(&value).unwrap(),exp...
   |                                    ^^^^^^ not found in this scope
   |
help: consider importing one of these items
   |
 1 + use semio_framework_kernel::Effect;
   |
 1 + use semio_framework_pack_json::native_decoding::owned::machine::Effect;
   |
 1 + use semio_framework_value::native_decoding::owned::machine::Effect;
   |
```

## Error 2 (🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:8)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:8:234
   |
 8 | ..._this_thread(||cursor.close_step(g));let p=step.result.unwrap().progress();assert!(p.fits(g));assert_eq!((heap.requested_bytes,he...
   |                          ---------- ^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                          |
   |                          arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🎒️pack/🔤️json/🧱️core/📦️packages/🦀️rust/../../../🎛️controlled-and-borrowed-bridge/🫗️sink/🦀️.rs:94:9
   |
94 |  pub fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetire...
   |         ^^^^^^^^^^
```

## Error 3 (🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:8)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
 --> 🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:8:249
  |
8 | ...ions_on_this_thread(||cursor.close_step(g));let p=step.result.unwrap().progress();assert!(p.fits(g));assert_eq!((heap.requested_by...
  |                                                           ^^^^^^ unknown field
```
