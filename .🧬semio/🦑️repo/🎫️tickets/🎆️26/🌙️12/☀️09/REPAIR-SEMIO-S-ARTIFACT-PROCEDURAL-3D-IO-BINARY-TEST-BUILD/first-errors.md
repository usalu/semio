# 🩹 First Errors of `semio-s-artifact-procedural-3d-io-binary` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T04:00:40Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-retained-commands -p semio-s-artifact-procedural-3d-editor-transient -p semio-s-artifact-procedural-3d-viewer-config -p semio-s-artifact-procedural-3d-viewer-modes -p semio-s-artifact-procedural-3d-viewer-commands -p semio-s-artifact-procedural-3d-viewer-presence -p semio-s-artifact-procedural-3d-viewer -p semio-s-artifact-procedural-3d-viewer-transient -p semio-s-artifact-procedural-3d-examples -p semio-s-artifact-procedural-3d-io-binary -p semio-s-artifact-procedural-3d-io-geometry -p semio-s-artifact-procedural-3d-io-text -p semio-s-artifact-procedural-3d-io-export -p semio-s-artifact-procedural-3d-io-import -p semio-s-artifact-procedural-3d-io -p semio-s-artifact-procedural-3d-mesh-bridge -p semio-s-artifact-procedural-3d-io-sqlite -p semio-s-artifact-procedural-3d-mesh-transform -p semio-s-artifact-procedural-3d-phased-job -p semio-s-artifact-procedural-3d-geometry-compute -p semio-s-artifact-procedural-3d-brep-intersect -p semio-s-artifact-procedural-3d-analysis-check -p semio-s-artifact-procedural-3d-mesh-edit -p semio-s-artifact-procedural-3d-math-vector`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🔬️retained-mounted-laws/🦀️.rs:19)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🔬️retained-mounted-laws/🦀️.rs:19:32
    |
 19 |             let step = session.reserve_retained_allocation(exact).expect("P3 source allocation grant");
    |                                ^^^^^^^^^^^^^^^^^^^^^^^^^^^------- argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📦️packages/🦀️rust/../../📥️mounted-pack/🦀️.rs:310:12
    |
310 |     pub fn reserve_retained_allocation(&mut self, maximum_bytes: usize, effect: &mut semio_framework_value::RetainedAllocationEffec...
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
 19 |             let step = session.reserve_retained_allocation(exact, /* &mut RetainedAllocationEffect<'_> */).expect("P3 source allocation grant");
    |                                                                 +++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🔬️retained-mounted-laws/🦀️.rs:34)

```text
error[E0061]: this method takes 3 arguments but 2 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🔬️retained-mounted-laws/🦀️.rs:34:28
    |
 34 |         let step = session.close_step(1, maximum_bytes).expect("P3 retained session close");
    |                            ^^^^^^^^^^------------------ argument #3 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📦️packages/🦀️rust/../../📥️mounted-pack/🦀️.rs:354:12
    |
354 |     pub fn close_step(&mut self, maximum_items: usize, maximum_bytes: usize, effect: &mut semio_framework_value::RetainedAllocation...
    |            ^^^^^^^^^^
help: provide the argument
    |
 34 |         let step = session.close_step(1, maximum_bytes, /* &mut RetainedAllocationEffect<'_> */).expect("P3 retained session close");
    |                                                       +++++++++++++++++++++++++++++++++++++++++
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🔬️retained-mounted-laws/🦀️.rs:92)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📦️packages/🦀️rust/../../📸️snapshot/🧪️tests/🔬️retained-mounted-laws/🦀️.rs:92:29
    |
 92 |             assert!(session.reserve_retained_allocation(exact).expect("P3 retained allocation grant").progressed);
    |                             ^^^^^^^^^^^^^^^^^^^^^^^^^^^------- argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📦️packages/🦀️rust/../../📥️mounted-pack/🦀️.rs:310:12
    |
310 |     pub fn reserve_retained_allocation(&mut self, maximum_bytes: usize, effect: &mut semio_framework_value::RetainedAllocationEffec...
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
 92 |             assert!(session.reserve_retained_allocation(exact, /* &mut RetainedAllocationEffect<'_> */).expect("P3 retained allocation grant").progressed);
    |                                                              +++++++++++++++++++++++++++++++++++++++++
```
