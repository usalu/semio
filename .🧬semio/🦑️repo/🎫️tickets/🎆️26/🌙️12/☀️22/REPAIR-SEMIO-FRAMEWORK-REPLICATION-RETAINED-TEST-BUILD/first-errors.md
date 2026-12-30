# 🩹 First Errors of `semio-framework-replication-retained` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:04:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-replication-retained -p semio-framework-replication-retained-key -p semio-framework-replication-retained-selection-index -p semio-framework-replication-retained-diff -p semio-framework-replication-retained-field -p semio-framework-replication-retained-field-prep -p semio-framework-replication-format -p semio-framework-replication-command-ingress -p semio-framework-replication-local-interaction -p semio-framework-replication-presence -p semio-framework-replication-frames -p semio-framework-replication-interaction -p semio-framework-replication -p semio-framework-replication-crypto -p semio-framework-replication-causal -p semio-framework-replication-history -p semio-framework-replication-history-index -p semio-framework-replication-history-tests -p semio-framework-replication-wire-core -p semio-framework-dispatch-macros -p semio-framework-machine-derive -p semio-framework-machine -p semio-framework-hash -p semio-framework-number`

## Error 1 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🔺️diff/🧪️tests/🦀️.rs:5)

```text
error[E0252]: the name `Severity` is defined multiple times
 --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🔺️diff/🧪️tests/🦀️.rs:5:5
  |
1 | use semio_framework_replication_mutation::Severity;
  |     ---------------------------------------------- previous import of the type `Severity` here
...
5 | use semio_framework_replication_mutation::Severity;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `Severity` reimported here
  |
  = note: `Severity` must be defined only once in the type namespace of this module
```

## Error 2 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🔺️diff/🧪️tests/../🫴️receiving/🧪️tests/🦀️.rs:5)

```text
error[E0432]: unresolved import `semio_framework_replication_retained`
 --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🔺️diff/🧪️tests/../🫴️receiving/🧪️tests/🦀️.rs:5:5
  |
5 | use semio_framework_replication_retained as sut;
  |     ------------------------------------^^^^^^^
  |     |
  |     no external crate `semio_framework_replication_retained`
```

## Error 3 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🪜️list-editor/🧪️tests/../🔀️diff/🧪️tests/🦀️.rs:15)

```text
error[E0432]: unresolved import `semio_os_list_delta`
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🪜️list-editor/🧪️tests/../🔀️diff/🧪️tests/🦀️.rs:15:5
   |
15 | use semio_os_list_delta::{list_delta,KeyOf,RowPatch};
   |     ^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_list_delta`
   |
   = help: if you wanted to use a crate named `semio_os_list_delta`, use `cargo add semio_os_list_delta` to add it to your `Cargo.toml`
```

## Error 4 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🪜️list-editor/🧪️tests/../🔀️diff/🧪️tests/🦀️.rs:28)

```text
error[E0425]: cannot find type `VecDelta` in this scope
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🪜️list-editor/🧪️tests/../🔀️diff/🧪️tests/🦀️.rs:28:37
   |
28 | crate::retained_list_diff_fragment!(VecDelta,Row,Vec<Row>);
   |                                     ^^^^^^^^ not found in this scope
```

## Error 5 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🪜️list-editor/🧪️tests/../🔀️diff/🧪️tests/🦀️.rs:29)

```text
error[E0425]: cannot find type `PagedDelta` in this scope
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🪜️list-editor/🧪️tests/../🔀️diff/🧪️tests/🦀️.rs:29:37
   |
29 | crate::retained_list_diff_fragment!(PagedDelta,Row,Paged);
   |                                     ^^^^^^^^^^ not found in this scope
```

## Error 6 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🪜️list-editor/🧪️tests/../🔀️diff/🧪️tests/🦀️.rs:47)

```text
error[E0425]: cannot find type `VecDelta` in this scope
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🪜️list-editor/🧪️tests/../🔀️diff/🧪️tests/🦀️.rs:47:13
   |
37 |  impl Delta<$store> for $delta{
   |                         ------ due to this macro variable
...
47 | delta_impl!(VecDelta,VecRemoval,VecInsertion,VecRelocation,VecModification,Vec<Row>);
   |             ^^^^^^^^ not found in this scope
```

## Error 7 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🪜️list-editor/🧪️tests/../🔀️diff/🧪️tests/🦀️.rs:47)

```text
error[E0422]: cannot find struct, variant or union type `VecDelta` in this scope
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🪜️list-editor/🧪️tests/../🔀️diff/🧪️tests/🦀️.rs:47:13
   |
37 |  impl Delta<$store> for $delta{
   |                         ------ due to this macro variable
...
47 | delta_impl!(VecDelta,VecRemoval,VecInsertion,VecRelocation,VecModification,Vec<Row>);
   |             ^^^^^^^^ not found in this scope
```

## Error 8 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🪜️list-editor/🧪️tests/../🔀️diff/🧪️tests/🦀️.rs:47)

```text
error[E0422]: cannot find struct, variant or union type `VecRemoval` in this scope
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/../../🪜️list-editor/🧪️tests/../🔀️diff/🧪️tests/🦀️.rs:47:22
   |
42 |    $delta{removed:removed.iter().map(|&(id,index)|$removal{id,index}).collect(),moved:moved.iter().map(|&(id,from,to)|$relocation{id...
   |                                                   -------- due to this macro variable
...
47 | delta_impl!(VecDelta,VecRemoval,VecInsertion,VecRelocation,VecModification,Vec<Row>);
   |                      ^^^^^^^^^^ not found in this scope
```
