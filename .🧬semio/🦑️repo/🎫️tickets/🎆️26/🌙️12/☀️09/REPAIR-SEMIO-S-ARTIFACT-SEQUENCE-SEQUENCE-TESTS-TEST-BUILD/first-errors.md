# 🩹 First Errors of `semio-s-artifact-sequence-sequence-tests` (tests)

Workspace `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T08:45:43Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.toml --jobs 1 -p semio-s-artifact-sequence-sequence-v1 -p semio-s-artifact-sequence-sequence-editor -p semio-s-artifact-sequence-sequence-inferences -p semio-s-artifact-sequence-sequence-tests -p semio-s-artifact-sequence-sequence-schema -p semio-s-artifact-sequence-sequence`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../🚪️io/🧪️tests/🔬️carrier-contract/🦀️.rs:11)

```text
error[E0433]: cannot find module or crate `json` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../🚪️io/🧪️tests/🔬️carrier-contract/🦀️.rs:11:5
   |
11 |     json::parse(text).expect("independent json-rust oracle")
   |     ^^^^ use of unresolved module or unlinked crate `json`
   |
   = help: if you wanted to use a crate named `json`, use `cargo add json` to add it to your `Cargo.toml`
   = note: crate `crate::editor::sequence::commands::node_graph::set_viewport::json` exists but is inaccessible
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../🚪️io/🧪️tests/🔬️carrier-contract/🦀️.rs:21)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../🚪️io/🧪️tests/🔬️carrier-contract/🦀️.rs:21:23
   |
21 | ... = export::md::v_commonmark::any::SequenceIntoMd::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty()).aw...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------- argument #3 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:33:8
   |
33 |     fn serialize(from: &S, children: &ArchiveChildren, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoR...
   |        ^^^^^^^^^
help: provide the argument
   |
21 |         let payload = export::md::v_commonmark::any::SequenceIntoMd::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), /* &mut IoRunControl<'_, '_> */).await.expect("markdown export").value;
   |                                                                                                                                                       +++++++++++++++++++++++++++++++++
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../🚪️io/🧪️tests/🔬️carrier-contract/🦀️.rs:27)

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../🚪️io/🧪️tests/🔬️carrier-contract/🦀️.rs:27:54
   |
27 | ...l_engine::ColdOwner::new(import::md::v_commonmark::any::MdIntoSequence::deserialize(&payload).await.expect("markdown import").val...
   |                             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^---------- argument #2 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:51:8
   |
51 |     fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoResult<S>>;
   |        ^^^^^^^^^^^
help: provide the argument
   |
27 |         let restored = neural_engine::ColdOwner::new(import::md::v_commonmark::any::MdIntoSequence::deserialize(&payload, /* &mut IoRunControl<'_, '_> */).await.expect("markdown import").value);
   |                                                                                                                         +++++++++++++++++++++++++++++++++
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../🚪️io/🧪️tests/🔬️carrier-contract/🦀️.rs:29)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../🚪️io/🧪️tests/🔬️carrier-contract/🦀️.rs:29:27
   |
29 | ... = export::csv::v_rfc4180::any::SequenceIntoCsv::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty()).aw...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------- argument #3 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:33:8
   |
33 |     fn serialize(from: &S, children: &ArchiveChildren, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoR...
   |        ^^^^^^^^^
help: provide the argument
   |
29 |         let csv_payload = export::csv::v_rfc4180::any::SequenceIntoCsv::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), /* &mut IoRunControl<'_, '_> */).await.expect("csv export").value;
   |                                                                                                                                                          +++++++++++++++++++++++++++++++++
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../🚪️io/🧪️tests/🔬️carrier-contract/🦀️.rs:10)

```text
error[E0433]: cannot find module or crate `json` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../../🚪️io/🧪️tests/🔬️carrier-contract/🦀️.rs:10:26
   |
10 | fn oracle(text: &str) -> json::JsonValue {
   |                          ^^^^ use of unresolved module or unlinked crate `json`
   |
   = help: if you wanted to use a crate named `json`, use `cargo add json` to add it to your `Cargo.toml`
```
