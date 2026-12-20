# 🩹 First Errors of `semio-os-store-testing-prelude` (tests)

Workspace `Cargo.toml`, revision `tree-20261220T0000`, checked on g1-m10 at 2026-12-20T10:26:21Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-store-durable-group-testing -p semio-os-store-durable-group-tests -p semio-os-store-member-open-store -p semio-os-store-member-open -p semio-os-store-member-open-tests -p semio-os-store-testing-doubles -p semio-os-store-testing-fixtures -p semio-os-store-testing-prelude -p semio-os-store-tests-05 -p semio-os-store-tests-02 -p semio-os-store-tests-03 -p semio-os-store-tests-04 -p semio-os-store-tests-07 -p semio-os-store-tests-06 -p semio-os-store-tests-08 -p semio-os-store-tests-09 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema -p semio-os-store-snapshot-clone -p semio-os-store-cursor -p semio-os-store-test-support -p semio-os-store-canonical-json`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/../../🦀️.rs:5)

```text
error[E0432]: unresolved import `semio_framework_value_native_decoding_continuation`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/../../🦀️.rs:5:5
  |
5 | use semio_framework_value_native_decoding_continuation::NativeDecodePauseWithRetirement;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_native_decoding_continuation`
  |
help: there is a crate or module with a similar name
  |
5 - use semio_framework_value_native_decoding_continuation::NativeDecodePauseWithRetirement;
5 + use semio_framework_value_native_decoding::NativeDecodePauseWithRetirement;
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/../../🦀️.rs:181)

```text
error[E0599]: no method named `pause_with_retirement` found for struct `MemberNativeDecodeControl<'a>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/../../🦀️.rs:181:383
    |
181 | ...ient(&mut recipient).unwrap();let(receipt,_)=control.pause_with_retirement().unwrap().detach();let turn=semio_framework_value::r...
    |                                                         ^^^^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🔨️modules/🌱️value/🛬️decode/🫴️recipient/🔁️continuation/📦️packages/🦀️rust/../../🦀️.rs:22:5
    |
 22 |  fn pause_with_retirement(self)->Result<NativeRetirementDecodeContinuation<'control>,(ValueError,Self)>;
    |     --------------------- the method is available for `MemberNativeDecodeControl<'_>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: there is a method `with_retirement` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🔁️loan/📦️packages/🦀️rust/../../../🦀️.rs:339:2
    |
339 |  fn with_retirement<T,E:From<ValueError>>(&mut self,grant:RetainedCloneGrant,operation:impl FnOnce(&mut NativeRetirementDecodeControl<'_, 'decode>)->Result<T,E>)->Result<T,E>;
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `NativeDecodePauseWithRetirement` which provides `pause_with_retirement` is implemented but not in scope; perhaps you want to import it
    |
  5 + use semio_framework_value_native_decoding_continuation::NativeDecodePauseWithRetirement;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/../../🦀️.rs:142)

```text
error[E0433]: cannot find module or crate `semio_framework_value_native_decoding_continuation` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/../../🦀️.rs:142:20
    |
142 |     receipt:Option<semio_framework_value_native_decoding_continuation::NativeDetachedRetirementDecodeContinuation>,
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_native_decoding_continuation`
    |
help: there is a crate or module with a similar name
    |
142 -     receipt:Option<semio_framework_value_native_decoding_continuation::NativeDetachedRetirementDecodeContinuation>,
142 +     receipt:Option<semio_framework_value_native_decoding::NativeDetachedRetirementDecodeContinuation>,
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/../../🦀️.rs:5)

```text
error[E0432]: unresolved import `semio_framework_value_native_decoding_continuation`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/../../🦀️.rs:5:5
  |
5 | use semio_framework_value_native_decoding_continuation::NativeDecodePauseWithRetirement;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_native_decoding_continuation`
  |
help: there is a crate or module with a similar name
  |
5 - use semio_framework_value_native_decoding_continuation::NativeDecodePauseWithRetirement;
5 + use semio_framework_value_native_decoding::NativeDecodePauseWithRetirement;
  |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/../../🦀️.rs:181)

```text
error[E0599]: no method named `pause_with_retirement` found for struct `MemberNativeDecodeControl<'a>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/../../🦀️.rs:181:383
    |
181 | ...ient(&mut recipient).unwrap();let(receipt,_)=control.pause_with_retirement().unwrap().detach();let turn=semio_framework_value::r...
    |                                                         ^^^^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🔨️modules/🌱️value/🛬️decode/🫴️recipient/🔁️continuation/📦️packages/🦀️rust/../../🦀️.rs:22:5
    |
 22 |  fn pause_with_retirement(self)->Result<NativeRetirementDecodeContinuation<'control>,(ValueError,Self)>;
    |     --------------------- the method is available for `MemberNativeDecodeControl<'_>` here
    |
    = help: items from traits can only be used if the trait is in scope
help: there is a method `with_retirement` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🔁️loan/📦️packages/🦀️rust/../../../🦀️.rs:339:2
    |
339 |  fn with_retirement<T,E:From<ValueError>>(&mut self,grant:RetainedCloneGrant,operation:impl FnOnce(&mut NativeRetirementDecodeControl<'_, 'decode>)->Result<T,E>)->Result<T,E>;
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: trait `NativeDecodePauseWithRetirement` which provides `pause_with_retirement` is implemented but not in scope; perhaps you want to import it
    |
  5 + use semio_framework_value_native_decoding_continuation::NativeDecodePauseWithRetirement;
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/../../🦀️.rs:142)

```text
error[E0433]: cannot find module or crate `semio_framework_value_native_decoding_continuation` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🧭️prelude/📦️packages/🦀️rust/../../🦀️.rs:142:20
    |
142 |     receipt:Option<semio_framework_value_native_decoding_continuation::NativeDetachedRetirementDecodeContinuation>,
    |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_native_decoding_continuation`
    |
help: there is a crate or module with a similar name
    |
142 -     receipt:Option<semio_framework_value_native_decoding_continuation::NativeDetachedRetirementDecodeContinuation>,
142 +     receipt:Option<semio_framework_value_native_decoding::NativeDetachedRetirementDecodeContinuation>,
    |
```
