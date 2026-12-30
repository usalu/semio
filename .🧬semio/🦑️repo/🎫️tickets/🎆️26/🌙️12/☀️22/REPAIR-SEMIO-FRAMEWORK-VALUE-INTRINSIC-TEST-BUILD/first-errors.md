# 🩹 First Errors of `semio-framework-value-intrinsic` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:02:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-retirement-owner -p semio-framework-value-retirement -p semio-framework-value-shared-issuance -p semio-framework-value-retirement-frontier -p semio-framework-value-retirement-contract -p semio-framework-value-failure-tests -p semio-framework-value-retirement-recipient -p semio-framework-value-derive-expansion -p semio-framework-value-derive -p semio-framework-value-derive-resources -p semio-framework-value-intrinsic -p semio-framework-value-equality -p semio-framework-value-control-reply -p semio-framework-value-source-turn -p semio-framework-value-control-physical -p semio-framework-value-control-contract -p semio-framework-value-resident -p semio-framework-value-paged-list -p semio-framework-value-retained-work -p semio-framework-value-persistent -p semio-framework-value-edit -p semio-framework-value-native-slice-equality -p semio-framework-value-registry -p semio-framework-value-shared-utf8`

## Error 1 (🔨️modules/🌱️value/🌳️intrinsic/📦️packages/🦀️rust/../../../🔁️codec/🧪️tests/🛬️controlled/🦀️.rs:62)

```text
error[E0597]: `callback` does not live long enough
  --> 🔨️modules/🌱️value/🌳️intrinsic/📦️packages/🦀️rust/../../../🔁️codec/🧪️tests/🛬️controlled/🦀️.rs:62:185
   |
62 | ...et mut callback=|_|true;T::from_value_controlled(&DslValue::from(input),&mut NativeDecodeControl::new(1024*1024,&mut callback))}
   |       ------------                                                              -----------------------------------^^^^^^^^^^^^^- -
   |       |                                                                         |                                  |              |
   |       |                                                                         |                                  |              `callback` dropped here while still borrowed
   |       |                                                                         |                                  |              ... and the borrow might be used here, when that temporary is dropped and runs the `Drop` code for type `semio_framework_value_native_decoding::NativeDecodeControl`
   |       |                                                                         |                                  borrowed value does not live long enough
   |       binding `callback` declared here                                          a temporary with access to the borrow is created here ...
   |
   = note: the temporary is part of an expression at the end of a block;
           consider forcing this temporary to be dropped sooner, before the block's local variables are dropped
help: for example, you could save the expression's value in a new local variable `x` and then make `x` be the expression at the end of the block
   |
62 | fn decode<T:FromValue>(input:&serde_json::Value)->Result<T,ValueError>{let mut callback=|_|true;let x = T::from_value_controlled(&DslValue::from(input),&mut NativeDecodeControl::new(1024*1024,&mut callback)); x}
   |                                                                                                 +++++++                                                                                                        +++
```

## Error 2 (🔨️modules/🌱️value/🌳️intrinsic/📦️packages/🦀️rust/../../../🔁️codec/🧪️tests/🛬️controlled/🦀️.rs:216)

```text
error[E0502]: cannot borrow `observed` as immutable because it is also borrowed as mutable
   --> 🔨️modules/🌱️value/🌳️intrinsic/📦️packages/🦀️rust/../../../🔁️codec/🧪️tests/🛬️controlled/🦀️.rs:216:386
    |
216 |     let value=DslValue::Array((0..1000).map(DslValue::int).collect());let mut observed=Vec::new();let mut callback=|progress:crate::native_decoding::NativeDecodeProgress|{observed.push(progress);progress.total!=1000||progress.completed<256};let mut control=NativeDecodeControl::new(100000,&mut callback);assert!(Vec::<i64>::from_value_controlled(&value,&mut control).is_err());assert!(observed.it...
    |                                                                                                                    ------------------------------------------------------- -------- first borrow occurs due to use of `observed` in closure                                                                                                                                                      ^^^^^^^^ immutable borrow occurs here
    |                                                                                                                    |
    |                                                                                                                    mutable borrow occurs here
217 | }
    | - mutable borrow might be used here, when `control` is dropped and runs the `Drop` code for type `semio_framework_value_native_decoding::NativeDecodeControl`
```

## Error 3 (🔨️modules/🌱️value/🌳️intrinsic/📦️packages/🦀️rust/../../../🔁️codec/🧪️tests/🛬️controlled/🦀️.rs:452)

```text
error[E0503]: cannot use `reached` because it was mutably borrowed
   --> 🔨️modules/🌱️value/🌳️intrinsic/📦️packages/🦀️rust/../../../🔁️codec/🧪️tests/🛬️controlled/🦀️.rs:452:17
    |
444 |         let mut callback = |progress: crate::native_decoding::NativeDecodeProgress| {
    |                            -------------------------------------------------------- `reached` is borrowed here
445 |             if progress.total == key.len() && progress.completed == 0 { stages += 1; }
446 |             if stages == cancel_stage && progress.total == key.len() && progress.completed >= 65536 && progress.completed < progress.total { reached = ...
    |                                                                                                                                              ------- borrow occurs due to use of `reached` in closure
...
452 |         assert!(reached, "{}", case["id"]);
    |                 ^^^^^^^ use of borrowed `reached`
453 |     }
    |     - borrow might be used here, when `control` is dropped and runs the `Drop` code for type `semio_framework_value_native_decoding::NativeDecodeControl`
```
