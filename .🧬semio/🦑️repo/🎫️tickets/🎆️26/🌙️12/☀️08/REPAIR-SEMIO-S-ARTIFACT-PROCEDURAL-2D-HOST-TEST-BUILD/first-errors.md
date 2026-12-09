# 🩹 First Errors of `semio-s-artifact-procedural-2d-host` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T14:51:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-2d-mut-synapses -p semio-s-artifact-procedural-2d-preview-eval -p semio-s-artifact-procedural-generation2d -p semio-s-artifact-procedural-2d-host -p semio-s-artifact-procedural-2d-testkit`

## Error 1 (🔨️modules/🏠️host/📦️packages/🦀️rust/../../🦀️.rs:40)

```text
error[E0432]: unresolved import `semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_apply_retained_mutations_for_test`
   --> 🔨️modules/🏠️host/📦️packages/🦀️rust/../../🦀️.rs:40:5
    |
 40 | use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_apply_retained_mutations_for_test;
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^----------------------------------------------
    |                                                              |
    |                                                              no `generation2d_apply_retained_mutations_for_test` in `central_apply`
    |
note: found an item that was configured out
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/../../../../../../../../🌉️apply/🦀️.rs:445:8
    |
444 | #[cfg(any(test, feature = "testkit"))]
    |          --------------------------- the item is gated here
445 | pub fn generation2d_apply_retained_mutations_for_test(snapshot: &mut Generation2dSnapshot, mutations: &[Generation2dMutation]) {
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🔨️modules/🏠️host/📦️packages/🦀️rust/../../🦀️.rs:42)

```text
error[E0432]: unresolved import `semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_retire_mutations_cold`
   --> 🔨️modules/🏠️host/📦️packages/🦀️rust/../../🦀️.rs:42:5
    |
 42 | use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_retire_mutations_cold;
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^----------------------------------
    |                                                              |
    |                                                              no `generation2d_retire_mutations_cold` in `central_apply`
    |
note: found an item that was configured out
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/../../../../../../../../🌉️apply/🦀️.rs:438:8
    |
437 | #[cfg(any(test, feature = "testkit"))]
    |          --------------------------- the item is gated here
438 | pub fn generation2d_retire_mutations_cold(mutations: Vec<Generation2dMutation>) {
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: a similar name exists in the module
    |
 42 - use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_retire_mutations_cold;
 42 + use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_retire_mutation_cold;
    |
```

## Error 3 (🔨️modules/🏠️host/📦️packages/🦀️rust/../../🧪️tests/🔬️retained-authority-laws/🦀️.rs:3)

```text
error[E0432]: unresolved import `semio_s_artifact_procedural_2d_io_binary::mutations::generation2d_all_retained_mutation_fixtures_for_test`
   --> 🔨️modules/🏠️host/📦️packages/🦀️rust/../../🧪️tests/🔬️retained-authority-laws/🦀️.rs:3:5
    |
  3 | use semio_s_artifact_procedural_2d_io_binary::mutations::generation2d_all_retained_mutation_fixtures_for_test;
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^----------------------------------------------------
    |                                                          |
    |                                                          no `generation2d_all_retained_mutation_fixtures_for_test` in `binary`
    |
note: found an item that was configured out
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/../../../../🚪️io/💾️binary/🧬️mutations/🦀️.rs:312:8
    |
311 | #[cfg(any(test, feature = "testkit"))]
    |          --------------------------- the item is gated here
312 | pub fn generation2d_all_retained_mutation_fixtures_for_test() -> Vec<Generation2dMutation> {
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 4 (🔨️modules/🏠️host/📦️packages/🦀️rust/../../🧪️tests/🔬️retained-authority-laws/🦀️.rs:8)

```text
error[E0432]: unresolved import `semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_retire_mutations_cold`
   --> 🔨️modules/🏠️host/📦️packages/🦀️rust/../../🧪️tests/🔬️retained-authority-laws/🦀️.rs:8:5
    |
  8 | use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_retire_mutations_cold;
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^----------------------------------
    |                                                              |
    |                                                              no `generation2d_retire_mutations_cold` in `central_apply`
    |
note: found an item that was configured out
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/../../../../../../../../🌉️apply/🦀️.rs:438:8
    |
437 | #[cfg(any(test, feature = "testkit"))]
    |          --------------------------- the item is gated here
438 | pub fn generation2d_retire_mutations_cold(mutations: Vec<Generation2dMutation>) {
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: a similar name exists in the module
    |
  8 - use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_retire_mutations_cold;
  8 + use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_retire_mutation_cold;
    |
help: consider importing this unresolved item through its public re-export instead
    |
  8 - use semio_s_artifact_procedural_2d_mutations::central_apply::generation2d_retire_mutations_cold;
  8 + use crate::generation2d_retire_mutations_cold;
    |
```

## Error 5 (🔨️modules/🏠️host/📦️packages/🦀️rust/../../🧪️tests/🔬️retained-authority-laws/🦀️.rs:148)

```text
error[E0425]: cannot find type `RetainedAllocationEffect` in crate `store`
   --> 🔨️modules/🏠️host/📦️packages/🦀️rust/../../🧪️tests/🔬️retained-authority-laws/🦀️.rs:148:50
    |
148 |     fn close_step(&mut self, effect: &mut store::RetainedAllocationEffect<'_>) -> store::os_store::owned_schema_decode::ArtifactEnv...
    |                                                  ^^^^^^^^^^^^^^^^^^^^^^^^ not found in `store`
    |
help: consider importing one of these structs
    |
  1 + use semio_framework_value::RetainedAllocationEffect;
    |
  1 + use semio_plugin::plugin_app_close_prelude::RetainedAllocationEffect;
    |
help: if you import `RetainedAllocationEffect`, refer to it directly
    |
148 -     fn close_step(&mut self, effect: &mut store::RetainedAllocationEffect<'_>) -> store::os_store::owned_schema_decode::ArtifactEnvelopeClosePoll {
148 +     fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> store::os_store::owned_schema_decode::ArtifactEnvelopeClosePoll {
    |
```

## Error 6 (🔨️modules/🏠️host/📦️packages/🦀️rust/../../🧪️tests/🔬️retained-authority-laws/🦀️.rs:236)

```text
error[E0425]: cannot find function `close_with_self_funded_context` in crate `semio_framework_job`
   --> 🔨️modules/🏠️host/📦️packages/🦀️rust/../../🧪️tests/🔬️retained-authority-laws/🦀️.rs:236:45
    |
236 | ...   assert_eq!(semio_framework_job::close_with_self_funded_context(subexact, |cx| InteractiveJob::close_step(&mut job, cx)).expec...
    |                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `semio_framework_job`
```

## Error 7 (🔨️modules/🏠️host/📦️packages/🦀️rust/../../🧪️tests/🔬️retained-authority-laws/🦀️.rs:241)

```text
error[E0425]: cannot find function `close_with_self_funded_context` in crate `semio_framework_job`
   --> 🔨️modules/🏠️host/📦️packages/🦀️rust/../../🧪️tests/🔬️retained-authority-laws/🦀️.rs:241:41
    |
241 | ...   let step = semio_framework_job::close_with_self_funded_context(job_grant(&job), |cx| InteractiveJob::close_step(&mut job, cx)...
    |                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `semio_framework_job`
```

## Error 8 (🔨️modules/🏠️host/📦️packages/🦀️rust/../../🧪️tests/🔬️retained-authority-laws/🦀️.rs:317)

```text
error[E0425]: cannot find type `RetainedAllocationEffect` in crate `store`
   --> 🔨️modules/🏠️host/📦️packages/🦀️rust/../../🧪️tests/🔬️retained-authority-laws/🦀️.rs:317:50
    |
317 |     fn close_step(&mut self, effect: &mut store::RetainedAllocationEffect<'_>) -> store::os_store::owned_schema_decode::ArtifactEnv...
    |                                                  ^^^^^^^^^^^^^^^^^^^^^^^^ not found in `store`
    |
help: consider importing one of these structs
    |
  1 + use semio_framework_value::RetainedAllocationEffect;
    |
  1 + use semio_plugin::plugin_app_close_prelude::RetainedAllocationEffect;
    |
help: if you import `RetainedAllocationEffect`, refer to it directly
    |
317 -     fn close_step(&mut self, effect: &mut store::RetainedAllocationEffect<'_>) -> store::os_store::owned_schema_decode::ArtifactEnvelopeClosePoll {
317 +     fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> store::os_store::owned_schema_decode::ArtifactEnvelopeClosePoll {
    |
```
