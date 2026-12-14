# 🩹 First Errors of `semio-s-plugin-flow-brep-tests` (tests)

Workspace `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T11:58:44Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.toml --jobs 4 -p semio-s-plugin-flow-brep-original-jobs -p semio-s-plugin-flow-brep-tessellation -p semio-s-plugin-flow-brep -p semio-s-plugin-flow-brep-mesh -p semio-s-plugin-flow-brep-component -p semio-s-plugin-flow-brep-tests`

## Error 1 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../../../🥽️mesh/🧪️tests/🔬️unit/🦀️.rs:67)

```text
error[E0433]: cannot find module or crate `semio_os_kernel` in this scope
  --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../../../🥽️mesh/🧪️tests/🔬️unit/🦀️.rs:67:229
   |
67 | ...wrap()as usize).unwrap() {semio_os_kernel::SnapshotRetirementStep::Pending {released_bytes,..}=>{assert!(released_bytes<=8);bytes...
   |                              ^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_kernel`
   |
   = help: if you wanted to use a crate named `semio_os_kernel`, use `cargo add semio_os_kernel` to add it to your `Cargo.toml`
```

## Error 2 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../../../🥽️mesh/🧪️tests/🔬️unit/🦀️.rs:52)

```text
error[E0425]: cannot find function `owned_retirement` in module `semio_framework_value::retirement`
  --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../../../🥽️mesh/🧪️tests/🔬️unit/🦀️.rs:52:469
   |
52 | ...io_framework_value::retirement::owned_retirement(previous);while !retirement.terminal_is_empty() {retirement.close_step(1,8).unwr...
   |                                    ^^^^^^^^^^^^^^^^ not found in `semio_framework_value::retirement`
```

## Error 3 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🦀️.rs:228)

```text
error[E0599]: no method named `tessellate_geometry` found for reference `&'static semio_s_spatial_kernel_semio_session::Session` in the current scope
   --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🦀️.rs:228:41
    |
228 |     let solid_mesh = geometry_session().tessellate_geometry(solid_handle, 0.01).expect("preview tessellation");
    |                                         ^^^^^^^^^^^^^^^^^^^
    |
help: there is a method `tessellate_step` with a similar name, but with different arguments
   --> ✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/../../🧭️admission/🦀️.rs:448:5
    |
448 |     pub fn tessellate_step(&self,identity:GeometryWorkIdentity,handle:&str,tolerance:f64,cx:&mut semio_framework_job::StepContext<'_>)->Result<(semio_os_flow_geometry::GeometryStep,GeometryWorkProgress),GeometryWorkFailure>{
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 4 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🦀️.rs:244)

```text
error[E0599]: no method named `tessellate_geometry` found for reference `&'static semio_s_spatial_kernel_semio_session::Session` in the current scope
   --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🦀️.rs:244:40
    |
244 |     let face_mesh = geometry_session().tessellate_geometry(face_handle, 0.01).expect("preview tessellation");
    |                                        ^^^^^^^^^^^^^^^^^^^
    |
help: there is a method `tessellate_step` with a similar name, but with different arguments
   --> ✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/../../🧭️admission/🦀️.rs:448:5
    |
448 |     pub fn tessellate_step(&self,identity:GeometryWorkIdentity,handle:&str,tolerance:f64,cx:&mut semio_framework_job::StepContext<'_>)->Result<(semio_os_flow_geometry::GeometryStep,GeometryWorkProgress),GeometryWorkFailure>{
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 5 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../✂️original-sections.rs:927)

```text
error[E0433]: cannot find type `OperatorJobStep` in this scope
   --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../✂️original-sections.rs:927:17
    |
927 |             let OperatorJobStep::Working(progress) = step else { panic!("private section opened early"); };
    |                 ^^^^^^^^^^^^^^^ use of undeclared type `OperatorJobStep`
    |
help: a trait with a similar name exists
    |
927 -             let OperatorJobStep::Working(progress) = step else { panic!("private section opened early"); };
927 +             let OperatorJob::Working(progress) = step else { panic!("private section opened early"); };
    |
help: consider importing this enum
    |
  3 + use neural_engine::OperatorJobStep;
    |
```

## Error 6 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🦀️.rs:346)

```text
error[E0599]: no method named `tessellate_geometry` found for reference `&'static semio_s_spatial_kernel_semio_session::Session` in the current scope
   --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🦀️.rs:346:40
    |
346 |     let live_mesh = geometry_session().tessellate_geometry(&live_handle, 0.1).expect("live tessellation");
    |                                        ^^^^^^^^^^^^^^^^^^^
    |
help: there is a method `tessellate_step` with a similar name, but with different arguments
   --> ✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/../../🧭️admission/🦀️.rs:448:5
    |
448 |     pub fn tessellate_step(&self,identity:GeometryWorkIdentity,handle:&str,tolerance:f64,cx:&mut semio_framework_job::StepContext<'_>)->Result<(semio_os_flow_geometry::GeometryStep,GeometryWorkProgress),GeometryWorkFailure>{
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 7 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../✂️original-sections.rs:38)

```text
error[E0282]: type annotations needed
  --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../✂️original-sections.rs:38:21
   |
38 |         let rotate=|[x,y,z]|[c*x-s*y,s*x+c*y,z];
   |                     ^^^^^^^ cannot infer type
```

## Error 8 (🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🦀️.rs:348)

```text
error[E0599]: no method named `tessellate_geometry` found for reference `&'static semio_s_spatial_kernel_semio_session::Session` in the current scope
   --> 🧪️tests/🔬️unit/📦️packages/🦀️rust/../../🦀️.rs:348:32
    |
348 |     assert!(geometry_session().tessellate_geometry(&orphan_handle, 0.1).is_err());
    |                                ^^^^^^^^^^^^^^^^^^^
    |
help: there is a method `tessellate_step` with a similar name, but with different arguments
   --> ✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/../../🧭️admission/🦀️.rs:448:5
    |
448 |     pub fn tessellate_step(&self,identity:GeometryWorkIdentity,handle:&str,tolerance:f64,cx:&mut semio_framework_job::StepContext<'_>)->Result<(semio_os_flow_geometry::GeometryStep,GeometryWorkProgress),GeometryWorkFailure>{
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
