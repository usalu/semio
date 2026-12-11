# 🩹 First Errors of `semio-s-artifact-writer-writer-operations` (tests)

Workspace `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T00:49:29Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml --jobs 1 -p semio-s-artifact-writer-writer-v1 -p semio-s-artifact-writer-writer-typing-fold -p semio-s-artifact-writer-writer-editor -p semio-s-artifact-writer-writer-operations -p semio-s-artifact-writer-writer-tests-2 -p semio-s-artifact-writer-writer-inferences -p semio-s-artifact-writer-writer-schema -p semio-s-artifact-writer-writer-tests -p semio-s-artifact-writer-writer-rename-writer -p semio-s-artifact-writer-writer`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🧬️mutations/🏷️rename-writer/🧪️tests/🏷️renames/🦀️.rs:102)

```text
error[E0609]: no field `artifact` on type `WriterDiff`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🧬️mutations/🏷️rename-writer/🧪️tests/🏷️renames/🦀️.rs:102:51
    |
102 |     assert!(decoded.document.is_none() && decoded.artifact.is_none(), "rename-writer/renames-the-document-to-mission-brief: a renam...
    |                                                   ^^^^^^^^ unknown field
    |
    = note: available fields are: `schema`, `id`, `language_id`, `uri`, `text`, `document`
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/📜️docx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs:19)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/📜️docx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs:19:19
   |
19 | ...et outcome = WriterIntoDocx::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty()).await.expect("ser...
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------- argument #3 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:33:8
   |
33 |     fn serialize(from: &S, children: &ArchiveChildren, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoR...
   |        ^^^^^^^^^
help: provide the argument
   |
19 |     let outcome = WriterIntoDocx::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), /* &mut IoRunControl<'_, '_> */).await.expect("serialize");
   |                                                                                                                    +++++++++++++++++++++++++++++++++
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🧪️tests/🔬️unit/🦀️.rs:18)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🧪️tests/🔬️unit/🦀️.rs:18:19
   |
18 | ...et outcome = WriterIntoMd::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty()).await.expect("seria...
   |                 ^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------- argument #3 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:33:8
   |
33 |     fn serialize(from: &S, children: &ArchiveChildren, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoR...
   |        ^^^^^^^^^
help: provide the argument
   |
18 |     let outcome = WriterIntoMd::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), /* &mut IoRunControl<'_, '_> */).await.expect("serialize");
   |                                                                                                                  +++++++++++++++++++++++++++++++++
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🧪️tests/🔬️unit/🦀️.rs:18)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🧪️tests/🔬️unit/🦀️.rs:18:19
   |
18 | ...et outcome = WriterIntoJson::serialize(&original, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty()).await.expect("ser...
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------- argument #3 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:33:8
   |
33 |     fn serialize(from: &S, children: &ArchiveChildren, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoR...
   |        ^^^^^^^^^
help: provide the argument
   |
18 |     let outcome = WriterIntoJson::serialize(&original, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), /* &mut IoRunControl<'_, '_> */).await.expect("serialize");
   |                                                                                                                    +++++++++++++++++++++++++++++++++
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🧪️tests/🔬️unit/🦀️.rs:24)

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🧪️tests/🔬️unit/🦀️.rs:24:16
   |
24 | ... = crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::JsonIntoWriter::deserialize(&outcome.value).aw...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^---------------- argument #2 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:51:8
   |
51 |     fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoResult<S>>;
   |        ^^^^^^^^^^^
help: provide the argument
   |
24 |     let back = crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::JsonIntoWriter::deserialize(&outcome.value, /* &mut IoRunControl<'_, '_> */).await.expect("deserialize");
   |                                                                                                                                                          +++++++++++++++++++++++++++++++++
```
