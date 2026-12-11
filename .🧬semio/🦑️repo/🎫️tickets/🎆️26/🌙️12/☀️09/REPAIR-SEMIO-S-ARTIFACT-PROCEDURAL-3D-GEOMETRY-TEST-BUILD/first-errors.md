# 🩹 First Errors of `semio-s-artifact-procedural-3d-geometry` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T04:10:25Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-brep-curve -p semio-s-artifact-procedural-3d-mesh-shading -p semio-s-artifact-procedural-3d-mesh-component -p semio-s-artifact-procedural-3d-brep-evaluate -p semio-s-artifact-procedural-3d-brep-solid -p semio-s-artifact-procedural-3d-brep-surface -p semio-s-artifact-procedural-3d-brep-topology -p semio-s-artifact-procedural-3d-geometry-value -p semio-s-artifact-procedural-3d-analysis-measure -p semio-s-artifact-procedural-3d-math-list -p semio-s-artifact-procedural-3d-geometry -p semio-s-artifact-procedural-3d-mesh-convert -p semio-s-artifact-procedural-3d-brep-transform -p semio-s-artifact-procedural-3d-geometry-inputs -p semio-s-artifact-procedural-3d-mesh-inspect -p semio-s-artifact-procedural-3d-brep-boolean -p semio-s-artifact-procedural-3d-math-values -p semio-s-artifact-procedural-3d-mesh-uv -p semio-s-artifact-procedural-3d-brep-feature -p semio-s-artifact-procedural-3d-mesh-primitive -p semio-s-artifact-procedural-3d-brep-primitive -p semio-s-artifact-procedural-3d-math-arithmetic -p semio-s-artifact-procedural-3d-mesh-support -p semio-s-artifact-procedural-3d-brep-sources`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:479)

```text
error[E0433]: cannot find module or crate `compute` in this scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:479:303
    |
479 | ...::StepContext<'_>)->Result<Option<compute::original::OriginalFixedOutputJob>,semio_framework_job::OriginalTurnFailure>{compute::...
    |                                      ^^^^^^^ use of unresolved module or unlinked crate `compute`
    |
    = help: if you wanted to use a crate named `compute`, use `cargo add compute` to add it to your `Cargo.toml`
help: consider importing this module
    |
  4 + use semio_s_artifact_procedural_3d_geometry_compute::original;
    |
help: if you import `original`, refer to it directly
    |
479 -     impl compute::GeometryComputeContext for Context {fn lookup(&self,kind_id:&str)->Option<compute::StartFn>{(kind_id=="math.number").then_some(answer as compute::StartFn)}fn start_original(&self,kind:&Kind,inputs:&mut Option<WidgetInputs>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<compute::original::OriginalFixedOutputJob>,semio_framework_job::OriginalTurnFailure>{compute::original::OriginalFixedOutputJob::admit_number(kind,inputs,41.0,cx)}}
479 +     impl compute::GeometryComputeContext for Context {fn lookup(&self,kind_id:&str)->Option<compute::StartFn>{(kind_id=="math.number").then_some(answer as compute::StartFn)}fn start_original(&self,kind:&Kind,inputs:&mut Option<WidgetInputs>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<original::OriginalFixedOutputJob>,semio_framework_job::OriginalTurnFailure>{compute::original::OriginalFixedOutputJob::admit_number(kind,inputs,41.0,cx)}}
    |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:479)

```text
error[E0433]: cannot find module or crate `compute` in this scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:479:388
    |
479 | ...amework_job::OriginalTurnFailure>{compute::original::OriginalFixedOutputJob::admit_number(kind,inputs,41.0,cx)}}
    |                                      ^^^^^^^ use of unresolved module or unlinked crate `compute`
    |
    = help: if you wanted to use a crate named `compute`, use `cargo add compute` to add it to your `Cargo.toml`
help: consider importing one of these structs
    |
  4 + use crate::registry::OriginalFixedOutputJob;
    |
  4 + use semio_s_artifact_procedural_3d_geometry_compute::original::OriginalFixedOutputJob;
    |
help: if you import `OriginalFixedOutputJob`, refer to it directly
    |
479 -     impl compute::GeometryComputeContext for Context {fn lookup(&self,kind_id:&str)->Option<compute::StartFn>{(kind_id=="math.number").then_some(answer as compute::StartFn)}fn start_original(&self,kind:&Kind,inputs:&mut Option<WidgetInputs>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<compute::original::OriginalFixedOutputJob>,semio_framework_job::OriginalTurnFailure>{compute::original::OriginalFixedOutputJob::admit_number(kind,inputs,41.0,cx)}}
479 +     impl compute::GeometryComputeContext for Context {fn lookup(&self,kind_id:&str)->Option<compute::StartFn>{(kind_id=="math.number").then_some(answer as compute::StartFn)}fn start_original(&self,kind:&Kind,inputs:&mut Option<WidgetInputs>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<compute::original::OriginalFixedOutputJob>,semio_framework_job::OriginalTurnFailure>{OriginalFixedOutputJob::admit_number(kind,inputs,41.0,cx)}}
    |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:478)

```text
error[E0433]: cannot find module or crate `compute` in this scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:478:69
    |
478 |     fn answer(kind:&Kind,_inputs:WidgetInputs)->Box<dyn WidgetJob> {compute::finish(kind,Ok(outputs([("value",GeometryValue::Number...
    |                                                                     ^^^^^^^ use of unresolved module or unlinked crate `compute`
    |
    = help: if you wanted to use a crate named `compute`, use `cargo add compute` to add it to your `Cargo.toml`
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:479)

```text
error[E0433]: cannot find module or crate `compute` in this scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:479:10
    |
479 |     impl compute::GeometryComputeContext for Context {fn lookup(&self,kind_id:&str)->Option<compute::StartFn>{(kind_id=="math.numbe...
    |          ^^^^^^^ use of unresolved module or unlinked crate `compute`
    |
    = help: if you wanted to use a crate named `compute`, use `cargo add compute` to add it to your `Cargo.toml`
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:479)

```text
error[E0433]: cannot find module or crate `compute` in this scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:479:93
    |
479 | ...ookup(&self,kind_id:&str)->Option<compute::StartFn>{(kind_id=="math.number").then_some(answer as compute::StartFn)}fn start_orig...
    |                                      ^^^^^^^ use of unresolved module or unlinked crate `compute`
    |
    = help: if you wanted to use a crate named `compute`, use `cargo add compute` to add it to your `Cargo.toml`
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:479)

```text
error[E0433]: cannot find module or crate `compute` in this scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:479:156
    |
479 | ...math.number").then_some(answer as compute::StartFn)}fn start_original(&self,kind:&Kind,inputs:&mut Option<WidgetInputs>,cx:&mut ...
    |                                      ^^^^^^^ use of unresolved module or unlinked crate `compute`
    |
    = help: if you wanted to use a crate named `compute`, use `cargo add compute` to add it to your `Cargo.toml`
```
