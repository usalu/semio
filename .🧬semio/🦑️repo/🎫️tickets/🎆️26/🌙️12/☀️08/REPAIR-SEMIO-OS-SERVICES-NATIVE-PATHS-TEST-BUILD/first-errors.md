# 🩹 First Errors of `semio-os-services-native-paths` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-08T23:19:44Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-instance-ladders -p semio-plugin-window-kits -p semio-plugin-window-kits-rich -p semio-plugin-window-config-contract -p semio-plugin-window-config -p semio-plugin-window-config-mutation -p semio-plugin-window-config-registry -p semio-plugin-window-config-replace -p semio-plugin-window-config-original -p semio-plugin-window-transient -p semio-plugin-identity -p semio-plugin-transient-publication -p semio-os-shell -p semio-os-kernel-dsl-derive -p semio-os-kernel-dsl-derive-expand -p semio-os-kernel-dsl-derive-tests -p semio-os-dsl -p semio-os-dsl-module-tests -p semio-os-dsl-tests -p semio-os-dsl-fixture-sweep-tests -p semio-os-io -p semio-os-services -p semio-os-services-native-paths -p semio-os-services-native-io`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📋️rows/📦️packages/🦀️rust/../../tests.rs:10)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📋️rows/📦️packages/🦀️rust/../../tests.rs:10:103
   |
10 | ... input,g));assert_eq!(turn.work,1);assert!(turn.work<=cpu);cpu-=turn.work;let p=turn.result.unwrap().progress();assert!(p.copied_...
   |                                               ---------  ^^^ expected `u128`, found `u64`
   |                                               |
   |                                               expected because this is `u128`
   |
help: you can convert a `u64` to a `u128`
   |
10 |    let(turn,heap)=observe(||paths.push_from(&mut input,g));assert_eq!(turn.work,1);assert!(turn.work<=cpu.into());cpu-=turn.work;let p=turn.result.unwrap().progress();assert!(p.copied_items<=items);items-=p.copied_items;assert!(p.copied_bytes<=copy);copy-=p.copied_bytes;assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(input.is_none());assert_eq!(paths.as_slice()[index].as_os_str().as_encoded_bytes().as_ptr(),pointer);assert_eq!(serde_json::to_value(paths.as_slice()[index].to_str().unwrap()).unwrap(),serde_json::json!(format!("original-path-{index}")));
   |                                                                                                          +++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📋️rows/📦️packages/🦀️rust/../../tests.rs:10)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📋️rows/📦️packages/🦀️rust/../../tests.rs:10:113
   |
10 | ...q!(turn.work,1);assert!(turn.work<=cpu);cpu-=turn.work;let p=turn.result.unwrap().progress();assert!(p.copied_items<=items);items...
   |                                                 ^^^^^^^^^ expected `u64`, found `u128`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📋️rows/📦️packages/🦀️rust/../../tests.rs:10)

```text
error[E0277]: cannot subtract-assign `u128` from `u64`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📋️rows/📦️packages/🦀️rust/../../tests.rs:10:111
    |
 10 | ..._eq!(turn.work,1);assert!(turn.work<=cpu);cpu-=turn.work;let p=turn.result.unwrap().progress();assert!(p.copied_items<=items);it...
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

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📋️rows/📦️packages/🦀️rust/../../tests.rs:15)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📋️rows/📦️packages/🦀️rust/../../tests.rs:15:93
   |
15 |    let(turn,heap)=observe(||paths.close_step(g));assert_eq!(turn.work,1);assert!(turn.work<=cpu);cpu-=turn.work;let p=turn.result.un...
   |                                                                                  ---------  ^^^ expected `u128`, found `u64`
   |                                                                                  |
   |                                                                                  expected because this is `u128`
   |
help: you can convert a `u64` to a `u128`
   |
15 |    let(turn,heap)=observe(||paths.close_step(g));assert_eq!(turn.work,1);assert!(turn.work<=cpu.into());cpu-=turn.work;let p=turn.result.unwrap().progress();assert!(p.copied_items<=items);items-=p.copied_items;assert!(p.released_bytes<=release);release-=p.released_bytes;assert_eq!((heap.requested_bytes,heap.released_bytes),(0,p.released_bytes));assert!(at<16383)
   |                                                                                                +++++++
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📋️rows/📦️packages/🦀️rust/../../tests.rs:15)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📋️rows/📦️packages/🦀️rust/../../tests.rs:15:103
   |
15 | ...q!(turn.work,1);assert!(turn.work<=cpu);cpu-=turn.work;let p=turn.result.unwrap().progress();assert!(p.copied_items<=items);items...
   |                                                 ^^^^^^^^^ expected `u64`, found `u128`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📋️rows/📦️packages/🦀️rust/../../tests.rs:15)

```text
error[E0277]: cannot subtract-assign `u128` from `u64`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🚪️native-io/📋️rows/📦️packages/🦀️rust/../../tests.rs:15:101
    |
 15 | ..._eq!(turn.work,1);assert!(turn.work<=cpu);cpu-=turn.work;let p=turn.result.unwrap().progress();assert!(p.copied_items<=items);it...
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
