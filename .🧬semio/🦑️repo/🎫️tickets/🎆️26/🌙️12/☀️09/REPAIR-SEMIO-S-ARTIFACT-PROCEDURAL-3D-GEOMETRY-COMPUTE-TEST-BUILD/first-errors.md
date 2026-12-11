# 🩹 First Errors of `semio-s-artifact-procedural-3d-geometry-compute` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T04:00:41Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-retained-commands -p semio-s-artifact-procedural-3d-editor-transient -p semio-s-artifact-procedural-3d-viewer-config -p semio-s-artifact-procedural-3d-viewer-modes -p semio-s-artifact-procedural-3d-viewer-commands -p semio-s-artifact-procedural-3d-viewer-presence -p semio-s-artifact-procedural-3d-viewer -p semio-s-artifact-procedural-3d-viewer-transient -p semio-s-artifact-procedural-3d-examples -p semio-s-artifact-procedural-3d-io-binary -p semio-s-artifact-procedural-3d-io-geometry -p semio-s-artifact-procedural-3d-io-text -p semio-s-artifact-procedural-3d-io-export -p semio-s-artifact-procedural-3d-io-import -p semio-s-artifact-procedural-3d-io -p semio-s-artifact-procedural-3d-mesh-bridge -p semio-s-artifact-procedural-3d-io-sqlite -p semio-s-artifact-procedural-3d-mesh-transform -p semio-s-artifact-procedural-3d-phased-job -p semio-s-artifact-procedural-3d-geometry-compute -p semio-s-artifact-procedural-3d-brep-intersect -p semio-s-artifact-procedural-3d-analysis-check -p semio-s-artifact-procedural-3d-mesh-edit -p semio-s-artifact-procedural-3d-math-vector`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../../💎️value/🧪️tests/🦀️.rs:68)

```text
error[E0433]: cannot find type `HalfedgeMesh` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../../💎️value/🧪️tests/🦀️.rs:68:436
   |
68 | ...rap()).collect()}),GeometryValue::mesh(HalfedgeMesh::empty()),wire_shape(&law)]))]),Quality::PolygonMesh));
   |                                           ^^^^^^^^^^^^ use of undeclared type `HalfedgeMesh`
   |
   = note: struct `crate::original::tests::HalfedgeMesh` exists but is inaccessible
help: consider importing this struct
   |
 1 + use semio_framework_3d::mesh::HalfedgeMesh;
   |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🎟️original/../../🔢️math-values/🧪️tests/🎟️original/🦀️.rs:30)

```text
error[E0599]: no method named `start_original` found for struct `NativeGeometryComputeContext` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🎟️original/../../🔢️math-values/🧪️tests/🎟️original/🦀️.rs:30:139
    |
 30 | ...&mut born,&mut released,|cx|NativeGeometryComputeContext.start_original(kind,&mut resolved,cx)).unwrap();assert!(resolved.is_non...
    |                                                             ^^^^^^^^^^^^^^
    |
note: there are multiple different versions of crate `semio_s_artifact_procedural_3d_geometry_compute` in the dependency graph
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this is the expected trait
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ------------------------------------------- this is the trait that was imported
    = help: you can use `cargo tree` to explore your dependency tree
    = help: items from traits can only be used if the trait is implemented and in scope
note: `GeometryComputeContext` defines an item `start_original`, perhaps you need to implement it
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: there is a method `start_original_widget` with a similar name, but with different arguments
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:140:5
    |
140 |     fn start_original_widget(&self,_widget:&semio_framework_artifact_flow_flow::Widget,_cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<original::OriginalFixedOutputJob>,semio_framework_job::OriginalTurnFailure>{Er...
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🎟️original/../../🔢️math-values/🧪️tests/🎟️original/🦀️.rs:63)

```text
error[E0599]: no method named `start_original` found for struct `NativeGeometryComputeContext` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🎟️original/../../🔢️math-values/🧪️tests/🎟️original/🦀️.rs:63:100
    |
 63 |   let mut job=accounted(&mut caller,stock,&mut born,&mut released,|cx|NativeGeometryComputeContext.start_original(kind,&mut resolve...
    |                                                                                                    ^^^^^^^^^^^^^^
    |
note: there are multiple different versions of crate `semio_s_artifact_procedural_3d_geometry_compute` in the dependency graph
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this is the expected trait
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ------------------------------------------- this is the trait that was imported
    = help: you can use `cargo tree` to explore your dependency tree
    = help: items from traits can only be used if the trait is implemented and in scope
note: `GeometryComputeContext` defines an item `start_original`, perhaps you need to implement it
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: there is a method `start_original_widget` with a similar name, but with different arguments
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:140:5
    |
140 |     fn start_original_widget(&self,_widget:&semio_framework_artifact_flow_flow::Widget,_cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<original::OriginalFixedOutputJob>,semio_framework_job::OriginalTurnFailure>{Er...
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🎟️original/../../🔢️math-values/🧪️tests/🎟️original/🦀️.rs:82)

```text
error[E0599]: no method named `start_original` found for struct `NativeGeometryComputeContext` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🎟️original/../../🔢️math-values/🧪️tests/🎟️original/🦀️.rs:82:100
    |
 82 |   let mut job=accounted(&mut caller,stock,&mut born,&mut released,|cx|NativeGeometryComputeContext.start_original(kind,&mut resolve...
    |                                                                                                    ^^^^^^^^^^^^^^
    |
note: there are multiple different versions of crate `semio_s_artifact_procedural_3d_geometry_compute` in the dependency graph
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this is the expected trait
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ------------------------------------------- this is the trait that was imported
    = help: you can use `cargo tree` to explore your dependency tree
    = help: items from traits can only be used if the trait is implemented and in scope
note: `GeometryComputeContext` defines an item `start_original`, perhaps you need to implement it
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: there is a method `start_original_widget` with a similar name, but with different arguments
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:140:5
    |
140 |     fn start_original_widget(&self,_widget:&semio_framework_artifact_flow_flow::Widget,_cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<original::OriginalFixedOutputJob>,semio_framework_job::OriginalTurnFailure>{Er...
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🎟️original/../../🔢️math-values/🧪️tests/🎟️original/🦀️.rs:100)

```text
error[E0599]: no method named `start_original` found for struct `NativeGeometryComputeContext` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🎟️original/../../🔢️math-values/🧪️tests/🎟️original/🦀️.rs:100:100
    |
100 |   let mut job=accounted(&mut caller,stock,&mut born,&mut released,|cx|NativeGeometryComputeContext.start_original(kind,&mut resolve...
    |                                                                                                    ^^^^^^^^^^^^^^
    |
note: there are multiple different versions of crate `semio_s_artifact_procedural_3d_geometry_compute` in the dependency graph
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this is the expected trait
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ------------------------------------------- this is the trait that was imported
    = help: you can use `cargo tree` to explore your dependency tree
    = help: items from traits can only be used if the trait is implemented and in scope
note: `GeometryComputeContext` defines an item `start_original`, perhaps you need to implement it
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: there is a method `start_original_widget` with a similar name, but with different arguments
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:140:5
    |
140 |     fn start_original_widget(&self,_widget:&semio_framework_artifact_flow_flow::Widget,_cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<original::OriginalFixedOutputJob>,semio_framework_job::OriginalTurnFailure>{Er...
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🎟️original/../../🔢️math-values/🧪️tests/🎟️original/🦀️.rs:125)

```text
error[E0599]: no method named `start_original` found for struct `NativeGeometryComputeContext` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🎟️original/../../🔢️math-values/🧪️tests/🎟️original/🦀️.rs:125:100
    |
125 |   let mut job=accounted(&mut caller,stock,&mut born,&mut released,|cx|NativeGeometryComputeContext.start_original(kind,&mut resolve...
    |                                                                                                    ^^^^^^^^^^^^^^
    |
note: there are multiple different versions of crate `semio_s_artifact_procedural_3d_geometry_compute` in the dependency graph
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this is the expected trait
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ------------------------------------------- this is the trait that was imported
    = help: you can use `cargo tree` to explore your dependency tree
    = help: items from traits can only be used if the trait is implemented and in scope
note: `GeometryComputeContext` defines an item `start_original`, perhaps you need to implement it
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:137:1
    |
137 | pub trait GeometryComputeContext: Send+Sync {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: there is a method `start_original_widget` with a similar name, but with different arguments
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../🦀️.rs:140:5
    |
140 |     fn start_original_widget(&self,_widget:&semio_framework_artifact_flow_flow::Widget,_cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<original::OriginalFixedOutputJob>,semio_framework_job::OriginalTurnFailure>{Er...
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../../💎️value/🧪️tests/🦀️.rs:56)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../../💎️value/🧪️tests/🦀️.rs:56:165
    |
 56 | ...e)}let step=owner.step(cx.retained_grant())?;cx.consume_retained(step.progress())?;cx.consume_fuel(1);Ok(Some(step))}));
    |                      ^^^^---------------------
    |                          ||
    |                          |expected `usize`, found `RetainedCloneGrant`
    |                          argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 56 -         let (step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(stock,|cx|{if cx.should_yield(){return Ok(None)}let step=owner.step(cx.retained_grant())?;cx.consume_retained(step.progress())?;cx.consume_fuel(1);Ok(Some(step))}));
 56 +         let (step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(stock,|cx|{if cx.should_yield(){return Ok(None)}let step=owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */)?;cx.consume_retained(step.progress())?;cx.consume_fuel(1);Ok(Some(step))}));
    |
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../../💎️value/🧪️tests/🦀️.rs:56)

```text
error[E0277]: the `?` operator can only be applied to values that implement `Try`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/📦️packages/🦀️rust/../../../💎️value/🧪️tests/🦀️.rs:56:159
   |
56 | ...hould_yield(){return Ok(None)}let step=owner.step(cx.retained_grant())?;cx.consume_retained(step.progress())?;cx.consume_fuel(1);...
   |                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the `?` operator cannot be applied to type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
   |
   = help: the nightly-only, unstable trait `Try` is not implemented for `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```
