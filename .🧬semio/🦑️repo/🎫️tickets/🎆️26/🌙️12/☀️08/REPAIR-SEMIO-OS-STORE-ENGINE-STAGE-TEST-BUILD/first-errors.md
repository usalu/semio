# 🩹 First Errors of `semio-os-store-engine-stage` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:21:53Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-engine -p semio-os-store-engine-derived -p semio-os-store-engine-stage -p semio-os-store-engine-close -p semio-os-store-engine-core -p semio-os-store-engine-bundle -p semio-os-store-envelope -p semio-os-store-config -p semio-os-store-projection -p semio-os-store-one-item -p semio-os-store-one-item-publication -p semio-os-store-initialization-runtime -p semio-os-store-engine-owners -p semio-os-store-initialization-replay -p semio-os-store-presence -p semio-os-presence-native-snapshot -p semio-os-store-mutation-report -p semio-os-store-ledger -p semio-os-store-message-ledger -p semio-os-store-space -p semio-os-store-space-history -p semio-os-store-codec-factory -p semio-os-store-codec-registry -p semio-os-store-owned-schema-decode`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🗄️stage/📦️packages/🦀️rust/../../📥️lifted/🗄️durable-group/🧵️binding/🧪️tests/🦀️.rs:6)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🗄️stage/📦️packages/🦀️rust/../../📥️lifted/🗄️durable-group/🧵️binding/🧪️tests/🦀️.rs:6:202
    |
  6 | ...hread(||owner.retire_originals_step(grant));let done=result.unwrap();assert!(owner.retirement_progress.fits(grant));assert_eq!((...
    |                  --------------------- ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                  |
    |                  arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🗄️stage/📦️packages/🦀️rust/../../📥️lifted/🗄️durable-group/🧵️binding/🦀️.rs:251:12
    |
251 |     pub fn retire_originals_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,DurableOwnedGroupDecisionError>{
    |            ^^^^^^^^^^^^^^^^^^^^^           ----------------------------------------
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🗄️stage/📦️packages/🦀️rust/../../📥️lifted/🗄️durable-group/🧵️binding/🧪️tests/🦀️.rs:12)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🗄️stage/📦️packages/🦀️rust/../../📥️lifted/🗄️durable-group/🧵️binding/🧪️tests/🦀️.rs:12:15
   |
12 |     let actor=semio_framework_value::SharedUtf8::admit(fixture["actor"].as_str().unwrap().to_owned(),grant).result.unwrap_or_else(|_...
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^----------------------------------------------------- argument #3 of type `&mut std::option::Option<usize>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🔨️modules/🌱️value/📝️shared-utf8/📦️packages/🦀️rust/../../🦀️.rs:24:12
   |
24 |     pub fn admit(original:String,grant:RetainedCloneGrant,actual:&mut Option<usize>)->crate::RetainedWorkOutcome<(Self,RetainedClone...
   |            ^^^^^
help: provide the argument
   |
12 -     let actor=semio_framework_value::SharedUtf8::admit(fixture["actor"].as_str().unwrap().to_owned(),grant).result.unwrap_or_else(|_|panic!("funded fixture identity")).0;
12 +     let actor=semio_framework_value::SharedUtf8::admit(fixture["actor"].as_str().unwrap().to_owned(), grant, /* &mut std::option::Option<usize> */).result.unwrap_or_else(|_|panic!("funded fixture identity")).0;
   |
```
