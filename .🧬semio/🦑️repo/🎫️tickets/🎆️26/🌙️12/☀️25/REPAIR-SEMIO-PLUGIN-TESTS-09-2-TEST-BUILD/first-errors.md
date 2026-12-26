# 🩹 First Errors of `semio-plugin-tests-09-2` (tests)

Workspace `Cargo.toml`, revision `tree-20261225T1200`, checked on g1-m17 at 2026-12-25T16:52:35Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-tests-mounted-fixtures -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪛️tests-09-2/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/📎️member-owners-media-edge-and-clipboard/🦀️.rs:1)

```text
error[E0432]: unresolved import `semio_framework_value_native_decoding_continuation`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪛️tests-09-2/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/📎️member-owners-media-edge-and-clipboard/🦀️.rs:1:5
  |
1 | use semio_framework_value_native_decoding_continuation::NativeDecodeContinuationWithRetirement;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_value_native_decoding_continuation`
  |
help: there is a crate or module with a similar name
  |
1 - use semio_framework_value_native_decoding_continuation::NativeDecodeContinuationWithRetirement;
1 + use semio_framework_value_native_decoding::NativeDecodeContinuationWithRetirement;
  |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪛️tests-09-2/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/🎡️maintenance-rotation-download-and-ingress/🦀️.rs:40)

```text
error[E0599]: the method `retire_segmented_download` exists for struct `Box<MediaTransfers<TestApp<false, 2>>>`, but its trait bounds were not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪛️tests-09-2/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/🎡️maintenance-rotation-download-and-ingress/🦀️.rs:40:19
    |
 40 |           app.media.retire_segmented_download(92).expect("exact producer transfers to retirement");
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/alloc/src/boxed.rs:236:1
    |
236 | / pub struct Box<
237 | |     T: ?Sized,
238 | |     #[unstable(feature = "allocator_api", issue = "32838")] A: Allocator = Global,
239 | | >(Unique<T>, A);
    | |_- doesn't satisfy `_: PluginAppDelegate` or `_: PluginApp`
    |
    = note: the following trait bounds were not satisfied:
            `std::boxed::Box<MediaTransfers<semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestApp<false, 2>>>: PluginAppDelegate`
            which is required by `std::boxed::Box<MediaTransfers<semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestApp<false, 2>>>: PluginApp`
            `MediaTransfers<semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestApp<false, 2>>: PluginAppDelegate`
            which is required by `MediaTransfers<semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestApp<false, 2>>: PluginApp`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pddd8b/debug/build/semio-plugin-tests-09-2/3b61319757b78d90/out/semio_plugin_tests_09_2-0779ebed59cc2610.long-type-5194457779750263788.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪛️tests-09-2/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/🎡️maintenance-rotation-download-and-ingress/🦀️.rs:44)

```text
error[E0599]: the method `retire_segmented_download` exists for struct `Box<MediaTransfers<TestApp<false, 2>>>`, but its trait bounds were not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪛️tests-09-2/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/🎡️maintenance-rotation-download-and-ingress/🦀️.rs:44:19
    |
 44 |           app.media.retire_segmented_download(92).expect("repeat retirement keeps the exact close owner");
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/alloc/src/boxed.rs:236:1
    |
236 | / pub struct Box<
237 | |     T: ?Sized,
238 | |     #[unstable(feature = "allocator_api", issue = "32838")] A: Allocator = Global,
239 | | >(Unique<T>, A);
    | |_- doesn't satisfy `_: PluginAppDelegate` or `_: PluginApp`
    |
    = note: the following trait bounds were not satisfied:
            `std::boxed::Box<MediaTransfers<semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestApp<false, 2>>>: PluginAppDelegate`
            which is required by `std::boxed::Box<MediaTransfers<semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestApp<false, 2>>>: PluginApp`
            `MediaTransfers<semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestApp<false, 2>>: PluginAppDelegate`
            which is required by `MediaTransfers<semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestApp<false, 2>>: PluginApp`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pddd8b/debug/build/semio-plugin-tests-09-2/3b61319757b78d90/out/semio_plugin_tests_09_2-0779ebed59cc2610.long-type-5194457779750263788.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪛️tests-09-2/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/🎡️maintenance-rotation-download-and-ingress/🦀️.rs:45)

```text
error[E0599]: the method `retire_segmented_download` exists for struct `Box<MediaTransfers<TestApp<false, 2>>>`, but its trait bounds were not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪛️tests-09-2/../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/🎡️maintenance-rotation-download-and-ingress/🦀️.rs:45:19
    |
 45 |           app.media.retire_segmented_download(93).expect("retire second producer");
    |                     ^^^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/alloc/src/boxed.rs:236:1
    |
236 | / pub struct Box<
237 | |     T: ?Sized,
238 | |     #[unstable(feature = "allocator_api", issue = "32838")] A: Allocator = Global,
239 | | >(Unique<T>, A);
    | |_- doesn't satisfy `_: PluginAppDelegate` or `_: PluginApp`
    |
    = note: the following trait bounds were not satisfied:
            `std::boxed::Box<MediaTransfers<semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestApp<false, 2>>>: PluginAppDelegate`
            which is required by `std::boxed::Box<MediaTransfers<semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestApp<false, 2>>>: PluginApp`
            `MediaTransfers<semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestApp<false, 2>>: PluginAppDelegate`
            which is required by `MediaTransfers<semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::TestApp<false, 2>>: PluginApp`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pddd8b/debug/build/semio-plugin-tests-09-2/3b61319757b78d90/out/semio_plugin_tests_09_2-0779ebed59cc2610.long-type-5194457779750263788.txt'
    = note: consider using `--verbose` to print the full type name to the console
```
