# 🩹 First Errors of `semio-os-kernel` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m03 at 2026-12-19T03:20:44Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-pixels-vp8l-entropy -p semio-framework-pixels-vp8l-huffman -p semio-framework-pixels-vp8l -p semio-framework-pixels-raster -p semio-framework-io-sqlite-snapshot-testing-backing -p semio-framework-test-transient-preparation-law -p semio-framework-test-typed-input-law -p semio-framework-test-original-snapshot-owners -p semio-framework-pets -p semio-framework-pets-kinematics -p semio-framework-pets-staging -p semio-framework-pets-character -p semio-framework-pets-contract -p semio-framework-pets-staging-draft -p semio-framework-pets-interaction -p semio-framework-pets-clearance -p semio-framework-pets-traversal -p semio-os-config -p semio-os-config-tests-1 -p semio-os-config-tests-2 -p semio-os-config-merge-policy -p semio-os-kernel -p semio-os-infinite-world-bridge -p semio-os-infinite-world-host`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-encoding/🧪️tests/🚪️public/../../../🧪️tests/🧰️native-support/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs:2)

```text
error[E0432]: unresolved import `semio_framework_value_native_decoding`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-encoding/🧪️tests/🚪️public/../../../🧪️tests/🧰️native-support/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs:2:5
  |
2 | use semio_framework_value_native_decoding::NativeDecodeWithRetirement;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_native_decoding`
  |
help: there is a crate or module with a similar name
  |
2 - use semio_framework_value_native_decoding::NativeDecodeWithRetirement;
2 + use semio_framework_value_native_owned::NativeDecodeWithRetirement;
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-encoding/🧪️tests/🚪️public/../../../🧪️tests/🧰️native-support/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs:26)

```text
error[E0599]: no method named `with_retirement` found for mutable reference `&mut MemberNativeDecodeControl<'_>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-encoding/🧪️tests/🚪️public/../../../🧪️tests/🧰️native-support/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs:26:60
   |
26 |  if grant.maximum_items!=0&&grant.maximum_depth!=0&&native.with_retirement::<_,semio_framework_value::ValueError>(grant,|original|Ok...
   |                                                            ^^^^^^^^^^^^^^^
   |
   = help: items from traits can only be used if the trait is in scope
help: there is a method `pause_with_retirement` with a similar name, but with different arguments
  --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️packages/🦀️rust/../../🫴️recipient/🔁️continuation/🦀️.rs:22:2
   |
22 |  fn pause_with_retirement(self)->Result<NativeRetirementDecodeContinuation<'control>,(ValueError,Self)>;
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `NativeDecodeWithRetirement` which provides `with_retirement` is implemented but not in scope; perhaps you want to import it
   |
 2 + use semio_framework_value::native_decoding::NativeDecodeWithRetirement;
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-encoding/🧪️tests/🚪️public/../../../🧪️tests/🧰️native-support/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs:27)

```text
error[E0599]: no method named `with_retirement` found for mutable reference `&mut MemberNativeDecodeControl<'_>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-encoding/🧪️tests/🚪️public/../../../🧪️tests/🧰️native-support/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs:27:23
   |
27 |   return match native.with_retirement::<_,semio_framework_value::ValueError>(grant,|original|Ok(original.close_original_birth_step(g...
   |                       ^^^^^^^^^^^^^^^
   |
   = help: items from traits can only be used if the trait is in scope
help: there is a method `pause_with_retirement` with a similar name, but with different arguments
  --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️packages/🦀️rust/../../🫴️recipient/🔁️continuation/🦀️.rs:22:2
   |
22 |  fn pause_with_retirement(self)->Result<NativeRetirementDecodeContinuation<'control>,(ValueError,Self)>;
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `NativeDecodeWithRetirement` which provides `with_retirement` is implemented but not in scope; perhaps you want to import it
   |
 2 + use semio_framework_value::native_decoding::NativeDecodeWithRetirement;
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🧪️tests/🧰️native-support/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs:2)

```text
error[E0432]: unresolved import `semio_framework_value_native_decoding`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🧪️tests/🧰️native-support/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs:2:5
  |
2 | use semio_framework_value_native_decoding::NativeDecodeWithRetirement;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_native_decoding`
  |
help: there is a crate or module with a similar name
  |
2 - use semio_framework_value_native_decoding::NativeDecodeWithRetirement;
2 + use semio_framework_value_native_owned::NativeDecodeWithRetirement;
  |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🧪️tests/🧰️native-support/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs:26)

```text
error[E0599]: no method named `with_retirement` found for mutable reference `&mut MemberNativeDecodeControl<'_>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🧪️tests/🧰️native-support/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs:26:60
   |
26 |  if grant.maximum_items!=0&&grant.maximum_depth!=0&&native.with_retirement::<_,semio_framework_value::ValueError>(grant,|original|Ok...
   |                                                            ^^^^^^^^^^^^^^^
   |
   = help: items from traits can only be used if the trait is in scope
help: there is a method `pause_with_retirement` with a similar name, but with different arguments
  --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️packages/🦀️rust/../../🫴️recipient/🔁️continuation/🦀️.rs:22:2
   |
22 |  fn pause_with_retirement(self)->Result<NativeRetirementDecodeContinuation<'control>,(ValueError,Self)>;
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `NativeDecodeWithRetirement` which provides `with_retirement` is implemented but not in scope; perhaps you want to import it
   |
 2 + use semio_framework_value::native_decoding::NativeDecodeWithRetirement;
   |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🧪️tests/🧰️native-support/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs:27)

```text
error[E0599]: no method named `with_retirement` found for mutable reference `&mut MemberNativeDecodeControl<'_>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🪶️snapshot-capability/🪶️native-decoding/🧪️tests/🚪️public/../../../🧪️tests/🧰️native-support/../../../../📜️space-history/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🪙️close/🦀️.rs:27:23
   |
27 |   return match native.with_retirement::<_,semio_framework_value::ValueError>(grant,|original|Ok(original.close_original_birth_step(g...
   |                       ^^^^^^^^^^^^^^^
   |
   = help: items from traits can only be used if the trait is in scope
help: there is a method `pause_with_retirement` with a similar name, but with different arguments
  --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️packages/🦀️rust/../../🫴️recipient/🔁️continuation/🦀️.rs:22:2
   |
22 |  fn pause_with_retirement(self)->Result<NativeRetirementDecodeContinuation<'control>,(ValueError,Self)>;
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `NativeDecodeWithRetirement` which provides `with_retirement` is implemented but not in scope; perhaps you want to import it
   |
 2 + use semio_framework_value::native_decoding::NativeDecodeWithRetirement;
   |
```
