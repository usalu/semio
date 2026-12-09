# 🩹 First Errors of `semio-os-infinite-board-engine` (tests)

Workspace `Cargo.toml`, revision `FS1b-20261208T045100-bbe733`, checked on g1-m01 at 2026-12-08T05:57:17Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-framework-pets-interaction -p semio-framework-pets-clearance -p semio-framework-pets-traversal -p semio-os-config -p semio-os-config-tests-1 -p semio-os-config-tests-2 -p semio-os-config-merge-policy -p semio-os-kernel -p semio-os-infinite-world-bridge -p semio-os-infinite-world-host -p semio-os-infinite-world-model -p semio-os-infinite-world-components -p semio-os-infinite-world-scene -p semio-os-infinite-world-cursors -p semio-os-infinite-world-handle-drag -p semio-os-infinite-world-interaction -p semio-os-infinite-board-engine -p semio-os-infinite-board-normal-focus -p semio-os-infinite-board-normal-gestures -p semio-os-infinite-board-normal-scene -p semio-os-infinite-board-normal-model -p semio-os-infinite-board-normal-host -p semio-os-infinite-board-normal-fill -p semio-os-infinite-board-dag-graph`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/↔️undirected-normal/🦀️.rs:8)

```text
error[E0433]: cannot find module or crate `layout` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/↔️undirected-normal/🦀️.rs:8:425
   |
 8 | ...! physical_layout {($entry:ident,$source:expr $(,$options:expr)?)=>{{let mut decoding=|_|true;let mut encoding=|_|true;let mut progress=|_|true;let mut decode=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(8*1024*1024,&mut decoding);let mut encode=semio_framework_value::NativeEncodeControl::new(8*1024*1024,&mut encoding);let mut work=LayoutControl::new(500_000_000,&mut progress);layout::$...
   |                                                                                                                                                                                                                                                                                                                                                                                                                                 ^^^^^^ use of unresolved module or unlinked crate `layout`
...
42 | ... = physical_layout!(force_snapshot_json,&fixture.to_string(), &opts.to_string()).unwrap();
   |       ----------------------------------------------------------------------------- in this macro invocation
   |
   = help: if you wanted to use a crate named `layout`, use `cargo add layout` to add it to your `Cargo.toml`
   = note: this error originates in the macro `physical_layout` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/↔️undirected-normal/🦀️.rs:8)

```text
error[E0433]: cannot find module or crate `layout` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/↔️undirected-normal/🦀️.rs:8:425
   |
 8 | ...! physical_layout {($entry:ident,$source:expr $(,$options:expr)?)=>{{let mut decoding=|_|true;let mut encoding=|_|true;let mut progress=|_|true;let mut decode=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(8*1024*1024,&mut decoding);let mut encode=semio_framework_value::NativeEncodeControl::new(8*1024*1024,&mut encoding);let mut work=LayoutControl::new(500_000_000,&mut progress);layout::$...
   |                                                                                                                                                                                                                                                                                                                                                                                                                                 ^^^^^^ use of unresolved module or unlinked crate `layout`
...
70 | ... = physical_layout!(force_snapshot_json,&fixture.to_string(), &opts.to_string()).unwrap();
   |       ----------------------------------------------------------------------------- in this macro invocation
   |
   = help: if you wanted to use a crate named `layout`, use `cargo add layout` to add it to your `Cargo.toml`
   = note: this error originates in the macro `physical_layout` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️engine-unit/🦀️.rs:3)

```text
error[E0432]: unresolved import `semio_framework_graph_engine`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️engine-unit/🦀️.rs:3:5
  |
3 | use semio_framework_graph_engine::PortModel;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_graph_engine`
  |
help: there is a crate or module with a similar name
  |
3 - use semio_framework_graph_engine::PortModel;
3 + use semio_framework_graph_drawing::PortModel;
  |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️engine-unit/🦀️.rs:242)

```text
error[E0599]: no associated function or constant named `endpoint_as_u64` found for struct `semio_framework_graph_engine::Ported` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️engine-unit/🦀️.rs:242:24
    |
242 |     assert_eq!(Ported::endpoint_as_u64(edge.source), 10);
    |                        ^^^^^^^^^^^^^^^ associated function or constant not found in `semio_framework_graph_engine::Ported`
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `PortModel` which provides `endpoint_as_u64` is implemented but not in scope; perhaps you want to import it
    |
  3 + use semio_framework_graph_engine::PortModel;
    |
help: there is an associated function `endpoint_as_handle` with a similar name
    |
242 -     assert_eq!(Ported::endpoint_as_u64(edge.source), 10);
242 +     assert_eq!(Ported::endpoint_as_handle(edge.source), 10);
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️engine-unit/🦀️.rs:243)

```text
error[E0599]: no associated function or constant named `endpoint_as_u64` found for struct `semio_framework_graph_engine::Ported` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️engine-unit/🦀️.rs:243:24
    |
243 |     assert_eq!(Ported::endpoint_as_u64(edge.target), 11);
    |                        ^^^^^^^^^^^^^^^ associated function or constant not found in `semio_framework_graph_engine::Ported`
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `PortModel` which provides `endpoint_as_u64` is implemented but not in scope; perhaps you want to import it
    |
  3 + use semio_framework_graph_engine::PortModel;
    |
help: there is an associated function `endpoint_as_handle` with a similar name
    |
243 -     assert_eq!(Ported::endpoint_as_u64(edge.target), 11);
243 +     assert_eq!(Ported::endpoint_as_handle(edge.target), 11);
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️engine-unit/🦀️.rs:271)

```text
error[E0599]: no associated function or constant named `endpoint_as_u64` found for struct `semio_framework_graph_engine::Ported` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️engine-unit/🦀️.rs:271:24
    |
271 |     assert_eq!(Ported::endpoint_as_u64(edge.source), 10);
    |                        ^^^^^^^^^^^^^^^ associated function or constant not found in `semio_framework_graph_engine::Ported`
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `PortModel` which provides `endpoint_as_u64` is implemented but not in scope; perhaps you want to import it
    |
  3 + use semio_framework_graph_engine::PortModel;
    |
help: there is an associated function `endpoint_as_handle` with a similar name
    |
271 -     assert_eq!(Ported::endpoint_as_u64(edge.source), 10);
271 +     assert_eq!(Ported::endpoint_as_handle(edge.source), 10);
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️engine-unit/🦀️.rs:272)

```text
error[E0599]: no associated function or constant named `endpoint_as_u64` found for struct `semio_framework_graph_engine::Ported` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️engine-unit/🦀️.rs:272:24
    |
272 |     assert_eq!(Ported::endpoint_as_u64(edge.target), 11);
    |                        ^^^^^^^^^^^^^^^ associated function or constant not found in `semio_framework_graph_engine::Ported`
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `PortModel` which provides `endpoint_as_u64` is implemented but not in scope; perhaps you want to import it
    |
  3 + use semio_framework_graph_engine::PortModel;
    |
help: there is an associated function `endpoint_as_handle` with a similar name
    |
272 -     assert_eq!(Ported::endpoint_as_u64(edge.target), 11);
272 +     assert_eq!(Ported::endpoint_as_handle(edge.target), 11);
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️engine-unit/🦀️.rs:334)

```text
error[E0599]: no associated function or constant named `endpoint_as_u64` found for struct `semio_framework_graph_engine::Ported` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️engine-unit/🦀️.rs:334:24
    |
334 |     assert_eq!(Ported::endpoint_as_u64(edge.source), 10);
    |                        ^^^^^^^^^^^^^^^ associated function or constant not found in `semio_framework_graph_engine::Ported`
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `PortModel` which provides `endpoint_as_u64` is implemented but not in scope; perhaps you want to import it
    |
  3 + use semio_framework_graph_engine::PortModel;
    |
help: there is an associated function `endpoint_as_handle` with a similar name
    |
334 -     assert_eq!(Ported::endpoint_as_u64(edge.source), 10);
334 +     assert_eq!(Ported::endpoint_as_handle(edge.source), 10);
    |
```
