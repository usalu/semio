# 🩹 First Errors of `semio-framework-pack-format-catalog` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:03:59Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-pack-http -p semio-framework-pack-intrinsic -p semio-framework-pack-schema-index -p semio-framework-pack-record -p semio-framework-pack-record-encode -p semio-framework-pack-record-encode-cursor -p semio-framework-pack-record-encode-cursor-tests -p semio-framework-pack-record-retained -p semio-framework-pack-record-retained-tests -p semio-framework-pack-intrinsic-media-laws -p semio-framework-pack-record-schema -p semio-framework-pack-record-preflight -p semio-framework-pack-format-retained -p semio-framework-pack-format -p semio-framework-pack-format-catalog -p semio-framework-pack -p semio-framework-pack-io -p semio-framework-pack-json-float -p semio-framework-pack-json-output-receiving -p semio-framework-pack-json-native-input -p semio-framework-pack-json-retained-schema -p semio-framework-pack-json -p semio-framework-pack-json-canonical -p semio-framework-pack-json-source-sink`

## Error 1 (🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🏷️symbols/🎮️decode/🧪️tests/🦀️.rs:16)

```text
error[E0432]: unresolved import `semio_framework_value::retained_clone::RetainedCloneSourceTake`
  --> 🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🏷️symbols/🎮️decode/🧪️tests/🦀️.rs:16:33
   |
16 |     use semio_framework_value::{retained_clone::RetainedCloneSourceTake,retirement::controlled::ControlledRetirement};
   |                                 ^^^^^^^^^^^^^^^^-----------------------
   |                                                 |
   |                                                 no `RetainedCloneSourceTake` in `retained_clone`
   |
help: a similar name exists in the module
   |
16 -     use semio_framework_value::{retained_clone::RetainedCloneSourceTake,retirement::controlled::ControlledRetirement};
16 +     use semio_framework_value::{retained_clone::RetainedCloneSource,retirement::controlled::ControlledRetirement};
   |
```

## Error 2 (🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🏷️symbols/🎮️decode/🧪️tests/🦀️.rs:13)

```text
error[E0599]: no associated function or constant named `admit_owned` found for struct `RetainedCloneSource<T, A>` in the current scope
   --> 🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🏷️symbols/🎮️decode/🧪️tests/🦀️.rs:13:82
    |
 13 | ...|RetainedCloneSource::admit_owned(wire,(),grant));let(source,p)=result.unwrap_or_else(|_|panic!("original wire capture"));assert...
    |                          ^^^^^^^^^^^ associated function or constant not found in `RetainedCloneSource<_, _>`
    |
help: there is an associated function `admission_owned` with a similar name
   --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🦀️.rs:199:2
    |
199 |  pub fn admission_owned<B:RetireOwned>(owner:A,authority:B)->RetainedCloneSourceAdmission<A,A,B>{RetainedCloneSourceAdmission::new(...
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 3 (🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🏷️symbols/🎮️decode/🧪️tests/🦀️.rs:24)

```text
error[E0599]: no method named `take_authority` found for mutable reference `&mut RetainedCloneSource<Vec<u8>>` in the current scope
   --> 🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🏷️symbols/🎮️decode/🧪️tests/🦀️.rs:24:73
    |
 24 | ...   let(step,heap)=observe_heap_allocations_on_this_thread(||source.take_authority(g).unwrap());let p=match step{RetainedCloneSou...
    |                                                                       ^^^^^^^^^^^^^^
    |
help: there is a method `take_authority_into` with a similar name, but with different arguments
   --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🦀️.rs:133:2
    |
133 |  pub fn take_authority_into<'r>(&mut self,out...rate::OriginalRetirementFailure>,ValueError>{se...
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^...^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 4 (🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🏷️symbols/🎮️decode/🧪️tests/🦀️.rs:35)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🏷️symbols/🎮️decode/🧪️tests/🦀️.rs:35:101
    |
 35 | ... closing { cursor.close_granted(grant) } else { cursor.advance(source.borrow(), grant) });
    |                      ------------- ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                      |
    |                      arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🏷️symbols/🎮️decode/🦀️.rs:131:12
    |
131 |     pub fn close_granted(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgre...
    |            ^^^^^^^^^^^^^            ----------------------------------------------------------------
```

## Error 5 (🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🏷️symbols/🎮️decode/🧪️tests/🦀️.rs:35)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🏷️symbols/🎮️decode/🧪️tests/🦀️.rs:35:149
   |
35 | ...lse { cursor.advance(source.borrow(), grant) });
   |                 -------                  ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                 |
   |                 arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🏷️symbols/🎮️decode/🦀️.rs:57:12
   |
57 | ...fn advance(&mut self, source: RetainedCloneRef<'_, Vec<u8>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) ->...
   |       ^^^^^^^                                                   ----------------------------------------------------------------
```

## Error 6 (🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-catalog-laws/🦀️.rs:16)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-catalog-laws/🦀️.rs:16:40
   |
16 |         let step = cursor.reserve_page(exact).expect("exact source allocation");
   |                           ------------ ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `usize`
   |                           |
   |                           arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../🚰️source-cursor/🦀️.rs:54:12
   |
54 |     pub fn reserve_page(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedPackSourceAll...
   |            ^^^^^^^^^^^^
```

## Error 7 (🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-catalog-laws/🦀️.rs:28)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-catalog-laws/🦀️.rs:28:36
    |
 28 |         match cursor.close_step(1, grant).expect("close") {
    |                      ----------    ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `usize`
    |                      |
    |                      arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../🚰️source-cursor/🦀️.rs:185:12
    |
185 |     pub fn close_step(&mut self, maximum_items: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<...
    |            ^^^^^^^^^^
```

## Error 8 (🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-catalog-laws/🦀️.rs:40)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-catalog-laws/🦀️.rs:40:36
    |
 40 |         match cursor.close_step(1, grant).expect("catalog close") {
    |                      ----------    ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `usize`
    |                      |
    |                      arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🎒️pack/📐️format/🗂️catalog/📦️packages/🦀️rust/../../🧭️catalog-cursor/🦀️.rs:584:12
    |
584 |     pub fn close_step(&mut self, maximum_items: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<...
    |            ^^^^^^^^^^                                  ----------------------------------------------------------------
```
