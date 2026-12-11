# 🩹 First Errors of `semio-s-artifact-procedural-3d-geometry-inputs` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T04:10:25Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-brep-curve -p semio-s-artifact-procedural-3d-mesh-shading -p semio-s-artifact-procedural-3d-mesh-component -p semio-s-artifact-procedural-3d-brep-evaluate -p semio-s-artifact-procedural-3d-brep-solid -p semio-s-artifact-procedural-3d-brep-surface -p semio-s-artifact-procedural-3d-brep-topology -p semio-s-artifact-procedural-3d-geometry-value -p semio-s-artifact-procedural-3d-analysis-measure -p semio-s-artifact-procedural-3d-math-list -p semio-s-artifact-procedural-3d-geometry -p semio-s-artifact-procedural-3d-mesh-convert -p semio-s-artifact-procedural-3d-brep-transform -p semio-s-artifact-procedural-3d-geometry-inputs -p semio-s-artifact-procedural-3d-mesh-inspect -p semio-s-artifact-procedural-3d-brep-boolean -p semio-s-artifact-procedural-3d-math-values -p semio-s-artifact-procedural-3d-mesh-uv -p semio-s-artifact-procedural-3d-brep-feature -p semio-s-artifact-procedural-3d-mesh-primitive -p semio-s-artifact-procedural-3d-brep-primitive -p semio-s-artifact-procedural-3d-math-arithmetic -p semio-s-artifact-procedural-3d-mesh-support -p semio-s-artifact-procedural-3d-brep-sources`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔌️inputs/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:29)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔌️inputs/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:29:210
    |
 29 | ...e)}let step=owner.step(cx.retained_grant())?;cx.consume_retained(step.progress())?;cx.consume_fuel(1);Ok(Some(step))}));let step...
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
 29 -  for _ in 0..10000{if owner.terminal_is_empty(){break}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(stock,|cx|{if cx.should_yield(){return Ok(None)}let step=owner.step(cx.retained_grant())?;cx.consume_retained(step.progress())?;cx.consume_fuel(1);Ok(Some(step))}));let step=step.unwrap().unwrap();assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;}
 29 +  for _ in 0..10000{if owner.terminal_is_empty(){break}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(stock,|cx|{if cx.should_yield(){return Ok(None)}let step=owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */)?;cx.consume_retained(step.progress())?;cx.consume_fuel(1);Ok(Some(step))}));let step=step.unwrap().unwrap();assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;}
    |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔌️inputs/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:29)

```text
error[E0277]: the `?` operator can only be applied to values that implement `Try`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔌️inputs/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:29:204
   |
29 | ...hould_yield(){return Ok(None)}let step=owner.step(cx.retained_grant())?;cx.consume_retained(step.progress())?;cx.consume_fuel(1);...
   |                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the `?` operator cannot be applied to type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
   |
   = help: the nightly-only, unstable trait `Try` is not implemented for `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔌️inputs/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:29)

```text
error[E0599]: no method named `progress` found for type `!` in the current scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔌️inputs/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:29:262
   |
29 | ...(cx.retained_grant())?;cx.consume_retained(step.progress())?;cx.consume_fuel(1);Ok(Some(step))}));let step=step.unwrap().unwrap()...
   |                                                    ^^^^^^^^ method not found in `!`
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔌️inputs/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:29)

```text
error[E0599]: no method named `progress` found for type `_` in the current scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔌️inputs/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:29:404
   |
29 | ...assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));b...
   |                                                                ^^^^^^^^
   |
   = help: items from traits can only be used if the trait is in scope
help: there is a method `on_progress` with a similar name, but with different arguments
  --> 🧰️framework/🔨️modules/📡️replication/📡️wire/📦️packages/🦀️rust/../../🥾️artifact-bootstrap/🦀️.rs:98:5
   |
98 |     fn on_progress(&mut self, progress: ArtifactBootstrapProgress);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: the following traits which provide `progress` are implemented but not in scope; perhaps you want to import one of them
   |
 1 + use semio_framework_3d_brep_construction::staged::StagedOperation;
   |
 1 + use semio_framework_artifact_flow_flow::neural_engine::OperatorJob;
   |
 1 + use semio_framework_artifact_flow_flow::os_pack::PackTransportPolicy;
   |
 1 + use semio_framework_artifact_flow_flow::os_store::ArtifactStoreInitializationAuthority;
   |
   = and 3 other candidates
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔌️inputs/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:29)

```text
error[E0599]: no method named `progress` found for type `!` in the current scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🔌️inputs/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:29:444
   |
29 | ...),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_by...
   |                                                    ^^^^^^^^ method not found in `!`
```
