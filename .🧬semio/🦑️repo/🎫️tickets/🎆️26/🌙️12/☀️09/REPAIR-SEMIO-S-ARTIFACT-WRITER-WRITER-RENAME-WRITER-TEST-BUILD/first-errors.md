# 🩹 First Errors of `semio-s-artifact-writer-writer-rename-writer` (tests)

Workspace `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T00:49:29Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml --jobs 1 -p semio-s-artifact-writer-writer-v1 -p semio-s-artifact-writer-writer-typing-fold -p semio-s-artifact-writer-writer-editor -p semio-s-artifact-writer-writer-operations -p semio-s-artifact-writer-writer-tests-2 -p semio-s-artifact-writer-writer-inferences -p semio-s-artifact-writer-writer-schema -p semio-s-artifact-writer-writer-tests -p semio-s-artifact-writer-writer-rename-writer -p semio-s-artifact-writer-writer`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🧪️tests/🔬️unit/🦀️.rs:16)

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🧪️tests/🔬️unit/🦀️.rs:16:19
   |
16 |     let outcome = TxtIntoWriter::deserialize(&IoPayload::Text("hello\nworld".into())).await.expect("deserialize");
   |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^----------------------------------------- argument #2 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:51:8
   |
51 |     fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoResult<S>>;
   |        ^^^^^^^^^^^
help: provide the argument
   |
16 |     let outcome = TxtIntoWriter::deserialize(&IoPayload::Text("hello\nworld".into()), /* &mut IoRunControl<'_, '_> */).await.expect("deserialize");
   |                                                                                     +++++++++++++++++++++++++++++++++
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.4/🧱️pdf-page-text/🧪️tests/🔬️unit/🦀️.rs:20)

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.4/🧱️pdf-page-text/🧪️tests/🔬️unit/🦀️.rs:20:23
   |
20 |         let outcome = PdfIntoWriter::deserialize(&IoPayload::Binary(bytes)).await.expect("deserialize");
   |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^--------------------------- argument #2 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:51:8
   |
51 |     fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoResult<S>>;
   |        ^^^^^^^^^^^
help: provide the argument
   |
20 |         let outcome = PdfIntoWriter::deserialize(&IoPayload::Binary(bytes), /* &mut IoRunControl<'_, '_> */).await.expect("deserialize");
   |                                                                           +++++++++++++++++++++++++++++++++
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📜️docx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs:21)

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📜️docx/🔖️ecma-376/✳️any/🧪️tests/🔬️unit/🦀️.rs:21:19
   |
21 |     let outcome = DocxIntoWriter::deserialize(&IoPayload::Binary(bytes)).await.expect("deserialize");
   |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^--------------------------- argument #2 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:51:8
   |
51 |     fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoResult<S>>;
   |        ^^^^^^^^^^^
help: provide the argument
   |
21 |     let outcome = DocxIntoWriter::deserialize(&IoPayload::Binary(bytes), /* &mut IoRunControl<'_, '_> */).await.expect("deserialize");
   |                                                                        +++++++++++++++++++++++++++++++++
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🧪️tests/🔬️unit/🦀️.rs:15)

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🧪️tests/🔬️unit/🦀️.rs:15:19
   |
15 | ... = MdIntoWriter::deserialize(&IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&MdSnapshot::from_text("hello world")))).awa...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------------------------------- argument #2 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:51:8
   |
51 |     fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoResult<S>>;
   |        ^^^^^^^^^^^
help: provide the argument
   |
15 |     let outcome = MdIntoWriter::deserialize(&IoPayload::Text(pack::snapshot::ArtifactDsl::print_dsl(&MdSnapshot::from_text("hello world"))), /* &mut IoRunControl<'_, '_> */).await.expect("deserialize");
   |                                                                                                                                            +++++++++++++++++++++++++++++++++
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🧪️tests/🔬️unit/🦀️.rs:18)

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🧪️tests/🔬️unit/🦀️.rs:18:19
   |
18 |     let outcome = JsonIntoWriter::deserialize(&IoPayload::Text(text)).await.expect("deserialize");
   |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^------------------------ argument #2 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:51:8
   |
51 |     fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoResult<S>>;
   |        ^^^^^^^^^^^
help: provide the argument
   |
18 |     let outcome = JsonIntoWriter::deserialize(&IoPayload::Text(text), /* &mut IoRunControl<'_, '_> */).await.expect("deserialize");
   |                                                                     +++++++++++++++++++++++++++++++++
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🧪️tests/🔬️unit/🦀️.rs:16)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🧪️tests/🔬️unit/🦀️.rs:16:19
   |
16 | ...et outcome = WriterIntoTxt::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty()).await.expect("seri...
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------- argument #3 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:33:8
   |
33 |     fn serialize(from: &S, children: &ArchiveChildren, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoR...
   |        ^^^^^^^^^
help: provide the argument
   |
16 |     let outcome = WriterIntoTxt::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), /* &mut IoRunControl<'_, '_> */).await.expect("serialize");
   |                                                                                                                   +++++++++++++++++++++++++++++++++
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/🧱️pdf-page-text/🧪️tests/🔬️unit/🦀️.rs:20)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏷️rename-writer/📦️packages/🦀️rust/🪞️mirror/./././././././././././../../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/🧱️pdf-page-text/🧪️tests/🔬️unit/🦀️.rs:20:19
   |
20 | ...et outcome = WriterIntoPdf::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty()).await.expect("seri...
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------- argument #3 of type `&mut IoRunControl<'_, '_>` is missing
   |
note: associated function defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:33:8
   |
33 |     fn serialize(from: &S, children: &ArchiveChildren, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = IoR...
   |        ^^^^^^^^^
help: provide the argument
   |
20 |     let outcome = WriterIntoPdf::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), /* &mut IoRunControl<'_, '_> */).await.expect("serialize");
   |                                                                                                                   +++++++++++++++++++++++++++++++++
```
