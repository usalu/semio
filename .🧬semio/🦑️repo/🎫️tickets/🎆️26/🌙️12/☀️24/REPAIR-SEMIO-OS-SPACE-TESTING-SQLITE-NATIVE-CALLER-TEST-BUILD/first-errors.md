# 🩹 First Errors of `semio-os-space-testing-sqlite-native-caller` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T11:30:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-db-artifact-contract -p semio-os-kernel-db-fault-testing -p semio-os-kernel-neural-engine-budgeted -p semio-os-kernel-neural-engine-registry -p semio-os-kernel-neural-engine -p semio-os-kernel-neural-engine-model -p semio-os-extension -p semio-os-semio -p semio-os-host-space -p semio-framework-artifact-space-collection -p semio-framework-artifact-space-space -p semio-os-space-testing-sqlite-preflight -p semio-os-space-testing-sqlite-oracle -p semio-os-space-testing-sqlite-native-caller -p semio-os-space-sqlite-cells -p semio-os-list-delta -p semio-os-identity -p semio-os-host-codec-abi -p semio-os -p semio-os-host-workflow -p semio-os-host-media-raster -p semio-os-host-registry -p semio-os-component -p semio-os-host-instance`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:2)

```text
error[E0432]: unresolved import `semio_framework_value_native_decoding_loan`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:2:5
  |
2 | use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_native_decoding_loan`
  |
help: there is a crate or module with a similar name
  |
2 - use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
2 + use semio_framework_value_native_decoding::NativeDecodeWithRetirement;
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:125)

```text
error[E0599]: no method named `close_retirement_recipient` found for mutable reference `&mut MemberNativeDecodeControl<'_>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:125:131
    |
125 | ...mut RetainedAllocationEffect<'_>) -> Step { native.close_retirement_recipient(body, effect) }
    |                                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: items from traits can only be used if the trait is in scope
help: there is a method `install_retirement_recipient` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️packages/🦀️rust/../../🦀️.rs:114:4
help: trait `NativeDecodeWithRetirement` which provides `close_retirement_recipient` is implemented but not in scope; perhaps you want to import it
    |
  2 + use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:132)

```text
error[E0599]: no method named `with_retirement` found for mutable reference `&mut MemberNativeDecodeControl<'_>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:132:117
    |
132 | ...&& birth_required(native, grant) { return settle(native.with_retirement::<_, semio_framework_value::ValueError>(grant, |original...
    |                                                            ^^^^^^^^^^^^^^^
    |
    = help: items from traits can only be used if the trait is in scope
help: there is a method `pause_with_retirement` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/🫴️recipient/🔁️continuation/🦀️.rs:22:1
help: trait `NativeDecodeWithRetirement` which provides `with_retirement` is implemented but not in scope; perhaps you want to import it
    |
  2 + use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:223)

```text
error[E0599]: no method named `with_retirement` found for mutable reference `&mut MemberNativeDecodeControl<'_>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:223:12
    |
223 |     native.with_retirement::<_, semio_framework_value::ValueError>(grant, |original| Ok(original.requires_original_birth())).unwrap...
    |            ^^^^^^^^^^^^^^^
    |
    = help: items from traits can only be used if the trait is in scope
help: there is a method `pause_with_retirement` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/🫴️recipient/🔁️continuation/🦀️.rs:22:1
help: trait `NativeDecodeWithRetirement` which provides `with_retirement` is implemented but not in scope; perhaps you want to import it
    |
  2 + use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:2)

```text
error[E0432]: unresolved import `semio_framework_value_native_decoding_loan`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:2:5
  |
2 | use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_native_decoding_loan`
  |
help: there is a crate or module with a similar name
  |
2 - use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
2 + use semio_framework_value_native_decoding::NativeDecodeWithRetirement;
  |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:125)

```text
error[E0599]: no method named `close_retirement_recipient` found for mutable reference `&mut MemberNativeDecodeControl<'_>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:125:131
    |
125 | ...mut RetainedAllocationEffect<'_>) -> Step { native.close_retirement_recipient(body, effect) }
    |                                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: items from traits can only be used if the trait is in scope
help: there is a method `install_retirement_recipient` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/📦️packages/🦀️rust/../../🦀️.rs:114:4
help: trait `NativeDecodeWithRetirement` which provides `close_retirement_recipient` is implemented but not in scope; perhaps you want to import it
    |
  2 + use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:132)

```text
error[E0599]: no method named `with_retirement` found for mutable reference `&mut MemberNativeDecodeControl<'_>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:132:117
    |
132 | ...&& birth_required(native, grant) { return settle(native.with_retirement::<_, semio_framework_value::ValueError>(grant, |original...
    |                                                            ^^^^^^^^^^^^^^^
    |
    = help: items from traits can only be used if the trait is in scope
help: there is a method `pause_with_retirement` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/🫴️recipient/🔁️continuation/🦀️.rs:22:1
help: trait `NativeDecodeWithRetirement` which provides `with_retirement` is implemented but not in scope; perhaps you want to import it
    |
  2 + use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:223)

```text
error[E0599]: no method named `with_retirement` found for mutable reference `&mut MemberNativeDecodeControl<'_>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🪐️space/🧪️tests/🪶️sqlite/🫴️native-caller/🦀️.rs:223:12
    |
223 |     native.with_retirement::<_, semio_framework_value::ValueError>(grant, |original| Ok(original.requires_original_birth())).unwrap...
    |            ^^^^^^^^^^^^^^^
    |
    = help: items from traits can only be used if the trait is in scope
help: there is a method `pause_with_retirement` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/🫴️recipient/🔁️continuation/🦀️.rs:22:1
help: trait `NativeDecodeWithRetirement` which provides `with_retirement` is implemented but not in scope; perhaps you want to import it
    |
  2 + use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
    |
```
