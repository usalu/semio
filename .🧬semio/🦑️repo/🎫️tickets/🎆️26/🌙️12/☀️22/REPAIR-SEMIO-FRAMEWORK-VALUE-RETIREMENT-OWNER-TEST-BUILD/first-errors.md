# 🩹 First Errors of `semio-framework-value-retirement-owner` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:02:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-retirement-owner -p semio-framework-value-retirement -p semio-framework-value-shared-issuance -p semio-framework-value-retirement-frontier -p semio-framework-value-retirement-contract -p semio-framework-value-failure-tests -p semio-framework-value-retirement-recipient -p semio-framework-value-derive-expansion -p semio-framework-value-derive -p semio-framework-value-derive-resources -p semio-framework-value-intrinsic -p semio-framework-value-equality -p semio-framework-value-control-reply -p semio-framework-value-source-turn -p semio-framework-value-control-physical -p semio-framework-value-control-contract -p semio-framework-value-resident -p semio-framework-value-paged-list -p semio-framework-value-retained-work -p semio-framework-value-persistent -p semio-framework-value-edit -p semio-framework-value-native-slice-equality -p semio-framework-value-registry -p semio-framework-value-shared-utf8`

## Error 1 (🔨️modules/🌱️value/♻️retirement/📦️owner/📦️packages/🦀️rust/../../🦀️.rs:32)

```text
error[E0053]: method `close_step` has an incompatible type for trait
  --> 🔨️modules/🌱️value/♻️retirement/📦️owner/📦️packages/🦀️rust/../../🦀️.rs:32:88
   |
32 | ...ct<'_>)->OriginalRetirementOutcome{let g=effect.grant();if g.maximum_items==0{return RetainedWorkOutcome{result:Ok(RetainedCloneS...
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^ expected `RetainedWorkPoll<RetainedCloneStep, _>`, found `RetainedWorkOutcome<_, _>`
   |
   = note: expected signature `fn(&mut Leaf, _, &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
              found signature `fn(&mut Leaf, _, &mut RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
help: change the output type to match the trait
   |
32 -   fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->OriginalRetirementOutcome{let g=effect.grant();if g.maximum_items==0{return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}self.0=false;RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,..Default::default()})),work:1}}
32 +   fn close_step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>{let g=effect.grant();if g.maximum_items==0{return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}self.0=false;RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,..Default::default()})),work:1}}
   |
```
