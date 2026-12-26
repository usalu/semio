# 🩹 First Errors of `semio-plugin-tests-08` (tests)

Workspace `Cargo.toml`, revision `tree-20261225T1200`, checked on g1-m17 at 2026-12-25T16:52:34Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-tests-mounted-fixtures -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍓️tests-08/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-1/../🔬️plugin-runtime-plugin-builder-contract-part-1-x/🏁️replacement-close-cancellation-and-nested-window/🦀️.rs:123)

```text
error[E0369]: binary operation `!=` cannot be applied to type `semio_plugin_document_media::StallWait<()>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍓️tests-08/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-1/../🔬️plugin-runtime-plugin-builder-contract-part-1-x/🏁️replacement-close-cancellation-and-nested-window/🦀️.rs:123:112
    |
123 | ...peration.0).is_some_and(|active| active.worker_idle != Default::default()), "the unbroken wait is clocked");
    |                                     ------------------ ^^ ------------------ _
    |                                     |
    |                                     semio_plugin_document_media::StallWait<()>
    |
note: `semio_plugin_document_media::StallWait<()>` does not implement `PartialEq<_>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs:282:0
    |
    = note: `semio_plugin_document_media::StallWait<()>` is defined in another crate
```

## Error 2 (/rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/core/src/macros/mod.rs:60)

```text
error[E0369]: binary operation `==` cannot be applied to type `semio_plugin_document_media::StallWait<()>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍓️tests-08/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-1/../🔬️plugin-runtime-plugin-builder-contract-part-1-x/🏁️replacement-close-cancellation-and-nested-window/🦀️.rs:161:5
    |
161 |     assert_eq!(active.worker_idle, Default::default(), "a completed admission leaves no wait clock");
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |     |
    |     semio_plugin_document_media::StallWait<()>
    |     _
    |
note: `semio_plugin_document_media::StallWait<()>` does not implement `PartialEq<_>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs:282:0
    |
    = note: `semio_plugin_document_media::StallWait<()>` is defined in another crate
```
