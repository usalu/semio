# 🩹 First Errors of `semio-os-services-native-io` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-08T23:19:44Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-instance-ladders -p semio-plugin-window-kits -p semio-plugin-window-kits-rich -p semio-plugin-window-config-contract -p semio-plugin-window-config -p semio-plugin-window-config-mutation -p semio-plugin-window-config-registry -p semio-plugin-window-config-replace -p semio-plugin-window-config-original -p semio-plugin-window-transient -p semio-plugin-identity -p semio-plugin-transient-publication -p semio-os-shell -p semio-os-kernel-dsl-derive -p semio-os-kernel-dsl-derive-expand -p semio-os-kernel-dsl-derive-tests -p semio-os-dsl -p semio-os-dsl-module-tests -p semio-os-dsl-tests -p semio-os-dsl-fixture-sweep-tests -p semio-os-io -p semio-os-services -p semio-os-services-native-paths -p semio-os-services-native-io`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📦️payload/../../../../../../🔨️modules/🧵️job/📬️outcome/📦️builder/🧪️testing/🦀️.rs:5)

```text
error[E0432]: unresolved import `semio_framework_value_control_contract`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📦️payload/../../../../../../🔨️modules/🧵️job/📬️outcome/📦️builder/🧪️testing/🦀️.rs:5:5
  |
5 | use semio_framework_value_control_contract::RetainedAllocationEffect;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_control_contract`
  |
  = help: if you wanted to use a crate named `semio_framework_value_control_contract`, use `cargo add semio_framework_value_control_contract` to add it to your `Cargo.toml`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📦️payload/../../../../../../🔨️modules/🧵️job/📬️outcome/📦️builder/🧪️testing/🦀️.rs:6)

```text
error[E0432]: unresolved import `semio_framework_value_testing_effect_bank`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📦️payload/../../../../../../🔨️modules/🧵️job/📬️outcome/📦️builder/🧪️testing/🦀️.rs:6:5
  |
6 | use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_testing_effect_bank`
  |
help: there is a crate or module with a similar name
  |
6 - use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
6 + use semio_framework_value_retained_clone::{EffectBank,Wallet};
  |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📦️payload/tests.rs:8)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📦️payload/tests.rs:8:207
   |
 8 | ...p(g,|cx|pump.close_step(cx.retained_grant()));}panic!("finite native payload close did not settle")}
   |                 ---------- ^^^^^^^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                 |
   |                 arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📦️payload/🦀️.rs:43:16
   |
43 |  pub(super) fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
   |                ^^^^^^^^^^           ----------------------------------------
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📦️payload/tests.rs:15)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📦️payload/tests.rs:15:791
   |
15 | ...g,|cx|output.close_step(cx.retained_grant()));}assert!(output.terminal_is_empty());}
   |                 ---------- ^^^^^^^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                 |
   |                 arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🧵️job/📬️outcome/📦️builder/📦️packages/🦀️rust/../../../../♻️retirement/📄️payload/🧱️payload-owner/🦀️.rs:29:12
   |
29 |     pub fn close_step(&mut self,effect:&mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>)->RetainedWorkOutco...
   |            ^^^^^^^^^^
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📖️buffer/tests.rs:9)

```text
error[E0308]: mismatched types
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📖️buffer/tests.rs:9:210
  |
9 | ...bytes),(0,0));assert_eq!(result.work,1);cpu-=result.work;let p=result.result.unwrap().progress();assert!(p.fits(g));assert_eq!(p.r...
  |                                                 ^^^^^^^^^^^ expected `u64`, found `u128`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📖️buffer/tests.rs:9)

```text
error[E0277]: cannot subtract-assign `u128` from `u64`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📖️buffer/tests.rs:9:208
    |
  9 | ...d_bytes),(0,0));assert_eq!(result.work,1);cpu-=result.work;let p=result.result.unwrap().progress();assert!(p.fits(g));assert_eq!...
    |                                                 ^^ no implementation for `u64 -= u128`
    |
    = help: the trait `SubAssign<u128>` is not implemented for `u64`
help: `u64` implements trait `SubAssign<Rhs>`
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/ops/arith.rs:857:9
    |
857 |         const impl SubAssign for $t {
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^ `SubAssign`
...
870 | sub_assign_impl! { usize u8 u16 u32 u64 u128 isize i8 i16 i32 i64 i128 f16 f32 f64 f128 }
    | ----------------------------------------------------------------------------------------- in this macro invocation
    |
   ::: /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/internal_macros.rs:61:9
    |
 61 |         const impl $imp<&$u> for $t {
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^ `SubAssign<&u64>`
    = note: this error originates in the macro `sub_assign_impl` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📖️buffer/tests.rs:11)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📖️buffer/tests.rs:11:463
   |
11 | ...,(0,0));assert_eq!(cached.work,policy["cachedWork"].as_u64().unwrap());assert_eq!(cached.result.unwrap().progress(),Default::defa...
   |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u128`, found `u64`
   |
help: you can convert a `u64` to a `u128`
   |
11 |   assert_eq!(buffer.initialized_prefix(length).unwrap(),vec![0;length]);assert_eq!(serde_json::to_value(buffer.initialized_prefix(length).unwrap()).unwrap(),serde_json::json!(vec![0;length]));buffer.initialized_prefix_mut(length).unwrap().fill(7);let(cached,h)=semio_framework_trace::observe_heap_allocations_on_this_thread(||buffer.initialize_prefix(length,body,Default::default()));assert_eq!((h.requested_bytes,h.released_bytes),(0,0));assert_eq!(cached.work,policy["cachedWork"].as_u64().unwrap().into());assert_eq!(cached.result.unwrap().progress(),Default::default());assert_eq!(buffer.initialized_prefix(length).unwrap(),vec![7;length]);assert_eq!(initialized,length);
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     +++++++
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📖️buffer/tests.rs:19)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📦️packages/🦀️rust/../../📖️buffer/tests.rs:19:309
   |
19 | ...,denied));assert_eq!(turn.work,policy["deniedWork"].as_u64().unwrap());assert_eq!(turn.result.unwrap().progress(),Default::defaul...
   |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u128`, found `u64`
   |
help: you can convert a `u64` to a `u128`
   |
19 |  for denied in[RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes-1,..g},RetainedCloneGrant{maximum_depth:0,..g}]{let(turn,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||NativeReadBuffer::admit(&mut output,denied));assert_eq!(turn.work,policy["deniedWork"].as_u64().unwrap().into());assert_eq!(turn.result.unwrap().progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(output.is_none())}
   |                                                                                                                                                                                                                                                                                                                                                           +++++++
```
