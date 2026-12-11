# 🩹 First Errors of `semio-os-dsl-tests` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-08T23:19:43Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-instance-ladders -p semio-plugin-window-kits -p semio-plugin-window-kits-rich -p semio-plugin-window-config-contract -p semio-plugin-window-config -p semio-plugin-window-config-mutation -p semio-plugin-window-config-registry -p semio-plugin-window-config-replace -p semio-plugin-window-config-original -p semio-plugin-window-transient -p semio-plugin-identity -p semio-plugin-transient-publication -p semio-os-shell -p semio-os-kernel-dsl-derive -p semio-os-kernel-dsl-derive-expand -p semio-os-kernel-dsl-derive-tests -p semio-os-dsl -p semio-os-dsl-module-tests -p semio-os-dsl-tests -p semio-os-dsl-fixture-sweep-tests -p semio-os-io -p semio-os-services -p semio-os-services-native-paths -p semio-os-services-native-io`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🧱️dsl-field-and-derived-document-laws/🦀️.rs:255)

```text
error[E0433]: cannot find module or crate `semio_os_store_test_support` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🧱️dsl-field-and-derived-document-laws/🦀️.rs:255:5
    |
255 |     semio_os_store_test_support::assert_dsl_round_trip(&doc);
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_store_test_support`
    |
    = help: if you wanted to use a crate named `semio_os_store_test_support`, use `cargo add semio_os_store_test_support` to add it to your `Cargo.toml`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🧱️dsl-field-and-derived-document-laws/🦀️.rs:256)

```text
error[E0433]: cannot find module or crate `semio_os_store_test_support` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🧱️dsl-field-and-derived-document-laws/🦀️.rs:256:5
    |
256 |     semio_os_store_test_support::assert_dsl_pack_equivalence(&doc);
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_store_test_support`
    |
    = help: if you wanted to use a crate named `semio_os_store_test_support`, use `cargo add semio_os_store_test_support` to add it to your `Cargo.toml`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🧱️dsl-field-and-derived-document-laws/🦀️.rs:261)

```text
error[E0433]: cannot find module or crate `semio_os_store_test_support` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🧱️dsl-field-and-derived-document-laws/🦀️.rs:261:5
    |
261 |     semio_os_store_test_support::assert_op_line_round_trip(&DerivedMutation::SetCategory { category: "wall".to_string() });
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_store_test_support`
    |
    = help: if you wanted to use a crate named `semio_os_store_test_support`, use `cargo add semio_os_store_test_support` to add it to your `Cargo.toml`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🧱️dsl-field-and-derived-document-laws/🦀️.rs:268)

```text
error[E0433]: cannot find module or crate `semio_os_store_test_support` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🧱️dsl-field-and-derived-document-laws/🦀️.rs:268:9
    |
268 |         semio_os_store_test_support::assert_op_text_binary_equivalence(&op);
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_store_test_support`
    |
    = help: if you wanted to use a crate named `semio_os_store_test_support`, use `cargo add semio_os_store_test_support` to add it to your `Cargo.toml`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🌳️scene-and-shape-laws/🦀️.rs:98)

```text
error[E0433]: cannot find module or crate `semio_os_store_test_support` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🌳️scene-and-shape-laws/🦀️.rs:98:5
   |
98 |     semio_os_store_test_support::assert_dsl_pack_equivalence(&doc);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_store_test_support`
   |
   = help: if you wanted to use a crate named `semio_os_store_test_support`, use `cargo add semio_os_store_test_support` to add it to your `Cargo.toml`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🌳️scene-and-shape-laws/🦀️.rs:192)

```text
error[E0433]: cannot find module or crate `semio_os_store_test_support` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🌳️scene-and-shape-laws/🦀️.rs:192:5
    |
192 |     semio_os_store_test_support::assert_dsl_pack_equivalence(&doc);
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_store_test_support`
    |
    = help: if you wanted to use a crate named `semio_os_store_test_support`, use `cargo add semio_os_store_test_support` to add it to your `Cargo.toml`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🖌️paint-self-ref-and-table-laws/🦀️.rs:83)

```text
error[E0433]: cannot find module or crate `semio_os_store_test_support` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🖌️paint-self-ref-and-table-laws/🦀️.rs:83:5
   |
83 |     semio_os_store_test_support::assert_dsl_pack_equivalence(&with_fill);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_store_test_support`
   |
   = help: if you wanted to use a crate named `semio_os_store_test_support`, use `cargo add semio_os_store_test_support` to add it to your `Cargo.toml`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🖌️paint-self-ref-and-table-laws/🦀️.rs:89)

```text
error[E0433]: cannot find module or crate `semio_os_store_test_support` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🧪️tests/🥪️companion/📦️packages/🦀️rust/../../../🔬️unit/🖌️paint-self-ref-and-table-laws/🦀️.rs:89:5
   |
89 |     semio_os_store_test_support::assert_dsl_pack_equivalence(&no_fill);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_store_test_support`
   |
   = help: if you wanted to use a crate named `semio_os_store_test_support`, use `cargo add semio_os_store_test_support` to add it to your `Cargo.toml`
```
