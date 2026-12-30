# 🩹 First Errors of `semio-framework-pack-format-retained` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:03:59Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-pack-http -p semio-framework-pack-intrinsic -p semio-framework-pack-schema-index -p semio-framework-pack-record -p semio-framework-pack-record-encode -p semio-framework-pack-record-encode-cursor -p semio-framework-pack-record-encode-cursor-tests -p semio-framework-pack-record-retained -p semio-framework-pack-record-retained-tests -p semio-framework-pack-intrinsic-media-laws -p semio-framework-pack-record-schema -p semio-framework-pack-record-preflight -p semio-framework-pack-format-retained -p semio-framework-pack-format -p semio-framework-pack-format-catalog -p semio-framework-pack -p semio-framework-pack-io -p semio-framework-pack-json-float -p semio-framework-pack-json-output-receiving -p semio-framework-pack-json-native-input -p semio-framework-pack-json-retained-schema -p semio-framework-pack-json -p semio-framework-pack-json-canonical -p semio-framework-pack-json-source-sink`

## Error 1 (🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:27)

```text
error[E0308]: mismatched types
  --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:27:40
   |
27 |         let step = cursor.reserve_page(exact).expect("exact source allocation");
   |                           ------------ ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `usize`
   |                           |
   |                           arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../🚰️source-cursor/🦀️.rs:54:12
   |
54 |     pub fn reserve_page(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedPackSourceAll...
   |            ^^^^^^^^^^^^            ----------------------------------------------------------------
```

## Error 2 (🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:39)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:39:36
    |
 39 |         match cursor.close_step(1, grant).expect("close") {
    |                      ----------    ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `usize`
    |                      |
    |                      arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../🚰️source-cursor/🦀️.rs:185:12
    |
185 |     pub fn close_step(&mut self, maximum_items: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<...
    |            ^^^^^^^^^^                                  ----------------------------------------------------------------
```

## Error 3 (🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:104)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:104:36
    |
104 |     assert_eq!(cursor.reserve_page(required - 1).expect("insufficient allocation grant"), RetainedPackSourceAllocationStep::default...
    |                       ------------ ^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `usize`
    |                       |
    |                       arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../🚰️source-cursor/🦀️.rs:54:12
    |
 54 |     pub fn reserve_page(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedPackSourceAl...
    |            ^^^^^^^^^^^^            ----------------------------------------------------------------
```

## Error 4 (🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:127)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:127:37
    |
127 |     assert_eq!(cursor.close_step(0, 0).expect("zero close grant"), RetainedPackCloseStep::Pending { released_items: 0, released_byt...
    |                       ----------    ^ expected `&mut RetainedAllocationEffect<'_>`, found integer
    |                       |
    |                       arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../🚰️source-cursor/🦀️.rs:185:12
    |
185 |     pub fn close_step(&mut self, maximum_items: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<...
    |            ^^^^^^^^^^                                  ----------------------------------------------------------------
```

## Error 5 (🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:132)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:132:37
    |
132 |     assert_eq!(cursor.close_step(1, 0).expect("logical close"), RetainedPackCloseStep::Pending { released_items: 1, released_bytes:...
    |                       ----------    ^ expected `&mut RetainedAllocationEffect<'_>`, found integer
    |                       |
    |                       arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../🚰️source-cursor/🦀️.rs:185:12
    |
185 |     pub fn close_step(&mut self, maximum_items: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<...
    |            ^^^^^^^^^^                                  ----------------------------------------------------------------
```

## Error 6 (🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:138)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:138:37
    |
138 |     assert_eq!(cursor.close_step(1, 0).expect("second logical close"), RetainedPackCloseStep::Pending { released_items: 1, released...
    |                       ----------    ^ expected `&mut RetainedAllocationEffect<'_>`, found integer
    |                       |
    |                       arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../🚰️source-cursor/🦀️.rs:185:12
    |
185 |     pub fn close_step(&mut self, maximum_items: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<...
    |            ^^^^^^^^^^                                  ----------------------------------------------------------------
```

## Error 7 (🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:142)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:142:37
    |
142 |     assert_eq!(cursor.close_step(1, exact - 1).expect("insufficient close"), RetainedPackCloseStep::Pending { released_items: 0, re...
    |                       ----------    ^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `usize`
    |                       |
    |                       arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../🚰️source-cursor/🦀️.rs:185:12
    |
185 |     pub fn close_step(&mut self, maximum_items: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<...
    |            ^^^^^^^^^^                                  ----------------------------------------------------------------
```

## Error 8 (🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:171)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../../🧪️tests/🔬️retained-pack-source-laws/🦀️.rs:171:37
    |
171 |     assert_eq!(cursor.close_step(1, 0).expect("empty close"), RetainedPackCloseStep::Complete);
    |                       ----------    ^ expected `&mut RetainedAllocationEffect<'_>`, found integer
    |                       |
    |                       arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🎒️pack/📐️format/🎮️retained/📦️packages/🦀️rust/../../🚰️source-cursor/🦀️.rs:185:12
    |
185 |     pub fn close_step(&mut self, maximum_items: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<...
    |            ^^^^^^^^^^                                  ----------------------------------------------------------------
```
