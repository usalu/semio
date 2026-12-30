# 🩹 First Errors of `semio-framework-pack-record-retained-tests` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:03:59Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-pack-http -p semio-framework-pack-intrinsic -p semio-framework-pack-schema-index -p semio-framework-pack-record -p semio-framework-pack-record-encode -p semio-framework-pack-record-encode-cursor -p semio-framework-pack-record-encode-cursor-tests -p semio-framework-pack-record-retained -p semio-framework-pack-record-retained-tests -p semio-framework-pack-intrinsic-media-laws -p semio-framework-pack-record-schema -p semio-framework-pack-record-preflight -p semio-framework-pack-format-retained -p semio-framework-pack-format -p semio-framework-pack-format-catalog -p semio-framework-pack -p semio-framework-pack-io -p semio-framework-pack-json-float -p semio-framework-pack-json-output-receiving -p semio-framework-pack-json-native-input -p semio-framework-pack-json-retained-schema -p semio-framework-pack-json -p semio-framework-pack-json-canonical -p semio-framework-pack-json-source-sink`

## Error 1 (🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:14)

```text
error[E0432]: unresolved import `original_record_source`
  --> 🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:14:9
   |
14 |     use original_record_source::{RetainedRecordBodySourceDecode,RetainedRecordBodyReadLimits,RetainedRecordBodySourceStep};
   |         ^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `original_record_source`
   |
   = help: if you wanted to use a crate named `original_record_source`, use `cargo add original_record_source` to add it to your `Cargo.toml`
```

## Error 2 (🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:15)

```text
error[E0432]: unresolved import `driver`
  --> 🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:15:9
   |
15 |     use driver::{RetainedValueDriver,retained_pack_close_progress};
   |         ^^^^^^ use of unresolved module or unlinked crate `driver`
   |
   = help: if you wanted to use a crate named `driver`, use `cargo add driver` to add it to your `Cargo.toml`
```

## Error 3 (🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:16)

```text
error[E0432]: unresolved import `document`
  --> 🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:16:9
   |
16 |     use document::{RetainedDocumentDriver,INTRINSIC_SCHEMA_GRAPH};
   |         ^^^^^^^^ use of unresolved module or unlinked crate `document`
   |
   = help: if you wanted to use a crate named `document`, use `cargo add document` to add it to your `Cargo.toml`
```

## Error 4 (🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:17)

```text
error[E0432]: unresolved import `original_record_receiving`
  --> 🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:17:9
   |
17 |     use original_record_receiving::RetainedRecordReceiving;
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `original_record_receiving`
   |
   = help: if you wanted to use a crate named `original_record_receiving`, use `cargo add original_record_receiving` to add it to your `Cargo.toml`
```

## Error 5 (🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:18)

```text
error[E0432]: unresolved import `value_tokens_and_parsers`
  --> 🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:18:9
   |
18 |     use value_tokens_and_parsers::*;
   |         ^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `value_tokens_and_parsers`
   |
   = help: if you wanted to use a crate named `value_tokens_and_parsers`, use `cargo add value_tokens_and_parsers` to add it to your `Cargo.toml`
```

## Error 6 (🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:19)

```text
error[E0432]: unresolved import `value_cursor`
  --> 🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:19:9
   |
19 |     use value_cursor::*;
   |         ^^^^^^^^^^^^ use of unresolved module or unlinked crate `value_cursor`
   |
   = help: if you wanted to use a crate named `value_cursor`, use `cargo add value_cursor` to add it to your `Cargo.toml`
```

## Error 7 (🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:20)

```text
error[E0432]: unresolved import `record_body_cursor`
  --> 🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:20:9
   |
20 |     use record_body_cursor::*;
   |         ^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `record_body_cursor`
   |
   = help: if you wanted to use a crate named `record_body_cursor`, use `cargo add record_body_cursor` to add it to your `Cargo.toml`
```

## Error 8 (🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:34)

```text
error[E0432]: unresolved import `document_cursor`
  --> 🔨️modules/🎒️pack/🌱️value/🛬️decode/🧪️tests/🥣️companion/📦️packages/🦀️rust/../../🦀️.rs:34:9
   |
34 |     use document_cursor::RecordCursor;
   |         ^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `document_cursor`
   |
   = help: if you wanted to use a crate named `document_cursor`, use `cargo add document_cursor` to add it to your `Cargo.toml`
```
