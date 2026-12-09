# 🩹 First Errors of `semio-plugin-decl-app-tests` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:27:38Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-job-child-vcs -p semio-plugin-job -p semio-plugin-host-configuration -p semio-plugin-job-receiving -p semio-os-plugin-registry-schema -p semio-plugin-decl-media -p semio-plugin-decl-staged-form -p semio-plugin-decl-views -p semio-plugin-decl-tool-contract -p semio-plugin-original-job-ownership -p semio-plugin-decl-clipboard-staging -p semio-plugin-decl-registry -p semio-plugin-decl-emission -p semio-plugin-decl-app -p semio-plugin-decl-natural-file-media -p semio-plugin-decl-app-tests -p semio-plugin-decl-views-child-tests -p semio-plugin-decl-surface -p semio-plugin-decl-child-row -p semio-plugin -p semio-plugin-interaction -p semio-plugin-host-effects -p semio-plugin-host-guest-runtime -p semio-plugin-host-imports`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/🎬️media-export/📖️read/🧪️tests.rs:3)

```text
error[E0432]: unresolved import `store::os_store::snapshot_read::SnapshotReadRegistryHandle`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/🎬️media-export/📖️read/🧪️tests.rs:3:129
  |
3 | ...snapshot_read::{SnapshotReadRegistryHandle,ErasedSnapshotRead,SnapshotReadRegistryAliasRetirement,snapshot_registry_alias_close_st...
  |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^ no `SnapshotReadRegistryHandle` in `os_store::component::snapshot_read`
  |
  = help: consider importing one of these structs instead:
          crate::original_media_read_laws::store::SnapshotReadRegistryHandle
          semio_os_kernel::SnapshotReadRegistryHandle
help: a similar name exists in the module
  |
3 - #[test]fn actual_original_media_read_binds_pointer_and_current_issuer(){use std::sync::Arc;use store::os_store::snapshot_read::{SnapshotReadRegistryHandle,ErasedSnapshotRead,SnapshotReadRegistryAliasRetirement,snapshot_registry_alias_close_step};use semio_framework_value::RetainedCloneGrant;let grant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};let laws:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();for row in laws["cases"].as_array().unwrap(){let payload=Arc::new(7u64);let alias=Arc::new(7u64);let registry=SnapshotReadRegistryHandle::new();assert!(registry.publish_authority(4,[17;32]));let lease=registry.try_issue(Arc::clone(&payload)).unwrap_or_else(|_|panic!("original issuer"));let read=ErasedSnapshotRead::new(Arc::clone(&payload),lease).try_into_typed::<u64>().unwrap_or_else(|_|panic!("original typed source"));if !row["current"].as_bool().unwrap(){assert!(registry.publish_authority(5,[18;32]));}assert_eq!(media_original_read_matches(&read,if row["sameSnapshot"].as_bool().unwrap(){&payload}else{&alias},4,[17;32]),row["accept"].as_bool().unwrap());let mut source={let mut admission=read.source_admission().unwrap_or_else(|_|panic!("funded source"));for _ in 0..16{if admission.phase()=="ready"{break;}admission.advance(grant).result.expect("funded source stage");}let mut output=None;admission.take_output(&mut output,grant).result.expect("funded source publication");output.expect("funded source output")};while !source.terminal_is_empty(){source.close_step(grant).result.unwrap();}assert!(registry.terminal_is_empty());drop(payload);drop(alias);let mut close=Some(SnapshotReadRegistryAliasRetirement::new(registry));while close.is_some(){snapshot_registry_alias_close_step(&mut close,grant).unwrap();}}}
3 + #[test]fn actual_original_media_read_binds_pointer_and_current_issuer(){use std::sync::Arc;use store::os_store::snapshot_read::{snapshot_read_registry_handle,ErasedSnapshotRead,SnapshotReadRegistryAliasRetirement,snapshot_registry_alias_close_step};use semio_framework_value::RetainedCloneGrant;let grant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};let laws:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();for row in laws["cases"].as_array().unwrap(){let payload=Arc::new(7u64);let alias=Arc::new(7u64);let registry=SnapshotReadRegistryHandle::new();assert!(registry.publish_authority(4,[17;32]));let lease=registry.try_issue(Arc::clone(&payload)).unwrap_or_else(|_|panic!("original issuer"));let read=ErasedSnapshotRead::new(Arc::clone(&payload),lease).try_into_typed::<u64>().unwrap_or_else(|_|panic!("original typed source"));if !row["current"].as_bool().unwrap(){assert!(registry.publish_authority(5,[18;32]));}assert_eq!(media_original_read_matches(&read,if row["sameSnapshot"].as_bool().unwrap(){&payload}else{&alias},4,[17;32]),row["accept"].as_bool().unwrap());let mut source={let mut admission=read.source_admission().unwrap_or_else(|_|panic!("funded source"));for _ in 0..16{if admission.phase()=="ready"{break;}admission.advance(grant).result.expect("funded source stage");}let mut output=None;admission.take_output(&mut output,grant).result.expect("funded source publication");output.expect("funded source output")};while !source.terminal_is_empty(){source.close_step(grant).result.unwrap();}assert!(registry.terminal_is_empty());drop(payload);drop(alias);let mut close=Some(SnapshotReadRegistryAliasRetirement::new(registry));while close.is_some(){snapshot_registry_alias_close_step(&mut close,grant).unwrap();}}}
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/⚠️fault/🧪️tests/🦀️.rs:22)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/⚠️fault/🧪️tests/🦀️.rs:22:658
    |
 22 | ...s_on_this_thread(||owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!(event.requested_bytes,step.progre...
    |                             ^^^^-------
    |                                 ||
    |                                 |expected `usize`, found `RetainedCloneGrant`
    |                                 argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 22 -    let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new(original).unwrap_or_else(|_|panic!("original diagnostic declares exact retirement"));for _ in 0..100000{if owner.terminal_is_empty(){break;}let copy=owner.next_copy_byte_demand().unwrap();let grant=semio_framework_value::retained_clone::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:owner.next_release_byte_demand().unwrap(),maximum_depth:owner.next_depth_demand().unwrap()};let(step,event)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!(event.requested_bytes,step.progress().retained_capacity_bytes);assert_eq!(event.released_bytes,step.progress().released_bytes);}assert!(owner.terminal_is_empty());
 22 +    let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new(original).unwrap_or_else(|_|panic!("original diagnostic declares exact retirement"));for _ in 0..100000{if owner.terminal_is_empty(){break;}let copy=owner.next_copy_byte_demand().unwrap();let grant=semio_framework_value::retained_clone::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:owner.next_release_byte_demand().unwrap(),maximum_depth:owner.next_depth_demand().unwrap()};let(step,event)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap());assert!(step.progress().fits(grant));assert_eq!(event.requested_bytes,step.progress().retained_capacity_bytes);assert_eq!(event.released_bytes,step.progress().released_bytes);}assert!(owner.terminal_is_empty());
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/⚠️fault/🧪️tests/🦀️.rs:22)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/⚠️fault/🧪️tests/🦀️.rs:22:670
   |
22 | ...|owner.step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!(event.requested_bytes,step.progress().retained_capac...
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/🎬️media-export/📖️read/🧪️tests.rs:3)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/🎬️media-export/📖️read/🧪️tests.rs:3:1358
   |
 3 | ...dy"{break;}admission.advance(grant).result.expect("funded source stage");}let mut output=None;admission.take_output(&mut output,g...
   |                         ------- ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                         |
   |                         arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🎟️admission/🦀️.rs:53:9
   |
53 |  pub fn advance(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
   |         ^^^^^^^
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/🎬️media-export/📖️read/🧪️tests.rs:3)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/🎬️media-export/📖️read/🧪️tests.rs:3:1457
   |
 3 | ...ne;admission.take_output(&mut output,grant).result.expect("funded source publication");output.expect("funded source output")};whi...
   |                 -----------             ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                 |
   |                 arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🎟️admission/🦀️.rs:82:9
   |
82 |  pub fn take_output(&mut self,output:&mut Option<RetainedCloneSource<T,A>>,effect:&mut crate::RetainedAllocationEffect<'_>)->Retaine...
   |         ^^^^^^^^^^^
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/🎬️media-export/📖️read/🧪️tests.rs:3)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/🎬️media-export/📖️read/🧪️tests.rs:3:1587
    |
  3 | ...nal_is_empty(){source.close_step(grant).result.unwrap();}assert!(registry.terminal_is_empty());drop(payload);drop(alias);let mut...
    |                          ^^^^^^^^^^-------
    |                                    ||
    |                                    |expected `usize`, found `RetainedCloneGrant`
    |                                    argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🦀️.rs:105:9
    |
105 |  pub fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{let grant=e...
    |         ^^^^^^^^^^
help: provide the argument
    |
  3 - #[test]fn actual_original_media_read_binds_pointer_and_current_issuer(){use std::sync::Arc;use store::os_store::snapshot_read::{SnapshotReadRegistryHandle,ErasedSnapshotRead,SnapshotReadRegistryAliasRetirement,snapshot_registry_alias_close_step};use semio_framework_value::RetainedCloneGrant;let grant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};let laws:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();for row in laws["cases"].as_array().unwrap(){let payload=Arc::new(7u64);let alias=Arc::new(7u64);let registry=SnapshotReadRegistryHandle::new();assert!(registry.publish_authority(4,[17;32]));let lease=registry.try_issue(Arc::clone(&payload)).unwrap_or_else(|_|panic!("original issuer"));let read=ErasedSnapshotRead::new(Arc::clone(&payload),lease).try_into_typed::<u64>().unwrap_or_else(|_|panic!("original typed source"));if !row["current"].as_bool().unwrap(){assert!(registry.publish_authority(5,[18;32]));}assert_eq!(media_original_read_matches(&read,if row["sameSnapshot"].as_bool().unwrap(){&payload}else{&alias},4,[17;32]),row["accept"].as_bool().unwrap());let mut source={let mut admission=read.source_admission().unwrap_or_else(|_|panic!("funded source"));for _ in 0..16{if admission.phase()=="ready"{break;}admission.advance(grant).result.expect("funded source stage");}let mut output=None;admission.take_output(&mut output,grant).result.expect("funded source publication");output.expect("funded source output")};while !source.terminal_is_empty(){source.close_step(grant).result.unwrap();}assert!(registry.terminal_is_empty());drop(payload);drop(alias);let mut close=Some(SnapshotReadRegistryAliasRetirement::new(registry));while close.is_some(){snapshot_registry_alias_close_step(&mut close,grant).unwrap();}}}
  3 + #[test]fn actual_original_media_read_binds_pointer_and_current_issuer(){use std::sync::Arc;use store::os_store::snapshot_read::{SnapshotReadRegistryHandle,ErasedSnapshotRead,SnapshotReadRegistryAliasRetirement,snapshot_registry_alias_close_step};use semio_framework_value::RetainedCloneGrant;let grant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};let laws:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();for row in laws["cases"].as_array().unwrap(){let payload=Arc::new(7u64);let alias=Arc::new(7u64);let registry=SnapshotReadRegistryHandle::new();assert!(registry.publish_authority(4,[17;32]));let lease=registry.try_issue(Arc::clone(&payload)).unwrap_or_else(|_|panic!("original issuer"));let read=ErasedSnapshotRead::new(Arc::clone(&payload),lease).try_into_typed::<u64>().unwrap_or_else(|_|panic!("original typed source"));if !row["current"].as_bool().unwrap(){assert!(registry.publish_authority(5,[18;32]));}assert_eq!(media_original_read_matches(&read,if row["sameSnapshot"].as_bool().unwrap(){&payload}else{&alias},4,[17;32]),row["accept"].as_bool().unwrap());let mut source={let mut admission=read.source_admission().unwrap_or_else(|_|panic!("funded source"));for _ in 0..16{if admission.phase()=="ready"{break;}admission.advance(grant).result.expect("funded source stage");}let mut output=None;admission.take_output(&mut output,grant).result.expect("funded source publication");output.expect("funded source output")};while !source.terminal_is_empty(){source.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap();}assert!(registry.terminal_is_empty());drop(payload);drop(alias);let mut close=Some(SnapshotReadRegistryAliasRetirement::new(registry));while close.is_some(){snapshot_registry_alias_close_step(&mut close,grant).unwrap();}}}
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/🎬️media-export/📖️read/🧪️tests.rs:3)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/🎬️media-export/📖️read/🧪️tests.rs:3:1605
  |
3 | ...e !source.terminal_is_empty(){source.close_step(grant).result.unwrap();}assert!(registry.terminal_is_empty());drop(payload);drop(a...
  |                                                           ^^^^^^ unknown field
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/🎬️media-export/📖️read/🧪️tests.rs:3)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🧪️tests/🥣️companion/../../🛬️lifted/🎬️media-export/📖️read/🧪️tests.rs:3:1825
   |
 3 | ...gistry));while close.is_some(){snapshot_registry_alias_close_step(&mut close,grant).unwrap();}}}
   |                                   ----------------------------------            ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                                   |
   |                                   arguments to this function are incorrect
   |
note: function defined here
  --> 🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/../../../../🛍️products/💻️os/🔨️modules/🏪️store/🔗️read/🔒️registry/♻️retirement/🦀️.rs:61:8
   |
61 | pub fn snapshot_registry_alias_close_step(slot:&mut Option<SnapshotReadRegistryAliasRetirement>,effect:&mut RetainedAllocationEffect...
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
