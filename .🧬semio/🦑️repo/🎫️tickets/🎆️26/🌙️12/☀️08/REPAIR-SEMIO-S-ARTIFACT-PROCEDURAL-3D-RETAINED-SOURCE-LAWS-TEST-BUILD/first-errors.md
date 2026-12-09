# 🩹 First Errors of `semio-s-artifact-procedural-3d-retained-source-laws` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T15:08:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-editor-unit-tests -p semio-s-artifact-procedural-3d-editor-config -p semio-s-artifact-procedural-3d-mode-edit -p semio-s-artifact-procedural-3d-mode-generate -p semio-s-artifact-procedural-3d-flow-eval-tick -p semio-s-artifact-procedural-3d-node-graph-edit -p semio-s-artifact-procedural-3d-delete-selection -p semio-s-artifact-procedural-3d-set-widget-input -p semio-s-artifact-procedural-3d-scale-selection -p semio-s-artifact-procedural-3d-export-document -p semio-s-artifact-procedural-3d-import-document -p semio-s-artifact-procedural-3d-editor-commands -p semio-s-artifact-procedural-3d-rotate-selection -p semio-s-artifact-procedural-3d-add-widget -p semio-s-artifact-procedural-3d-set-contributions -p semio-s-artifact-procedural-3d-navigate-graph -p semio-s-artifact-procedural-3d-transforms -p semio-s-artifact-procedural-3d-editor-commands-2 -p semio-s-artifact-procedural-3d-editor-selection -p semio-s-artifact-procedural-3d-editor-presence -p semio-s-artifact-procedural-3d-editor-panels -p semio-s-artifact-procedural-3d-editor -p semio-s-artifact-procedural-3d-retained-source-laws -p semio-s-artifact-procedural-3d-terminology`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🌊️flow-source/🎬️scene/🧪️.rs:83)

```text
error[E0425]: cannot find function `admit_shared_retirement` in module `arc_custody`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🌊️flow-source/🎬️scene/🧪️.rs:83:162
    |
 83 | ...admit_one_returned::<Root,_>(g,|root,g|arc_custody::admit_shared_retirement(root,g,false));let result=turn.result.map(|(owner,p)...
    |                                                        ^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🔗️arc-custody/🦀️.rs:120:1
    |
120 | pub fn admit_shared_retirement_into<'reply,T...rate::OriginalRetirementFailure>,ValueError>{
    | --------------------------------------------...-------------------------------------------- similarly named function `admit_shared_retirement_into` defined here
    |
help: a function with a similar name exists
    |
 83 |      if active.is_some(){reads::artifact_retirement_box_close_step(&mut active,g)}else{let turn=registry.try_admit_one_returned::<Root,_>(g,|root,g|arc_custody::admit_shared_retirement_into(root,g,false));let result=turn.result.map(|(owner,p)|{active=owner;RetainedCloneStep::Progress(p)}).map_err(|error|error.into_value_error());RetainedWorkOutcome{result,work:turn.work}}
    |                                                                                                                                                                                         +++++
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/🦀️.rs:23)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/🦀️.rs:23:359
   |
23 | ...ved(||work.advance(&mut source,&values,denied));assert!(!turn.result.unwrap());assert_eq!(turn.work,0);assert_eq!((born,released)...
   |               -------                     ^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |               |
   |               arguments to this method are incorrect
   |
note: method defined here
  --> ✏️s/🔌️plugins/🌀️procedural/🫀️foundation/🧵️retained-source/📦️packages/🦀️rust/../../../🧬️generation/🌊️flow-overlay/🦀️.rs:30:9
   |
30 |  pub fn advance(&mut self,source:&mut FlowHostSnapshot,values:&OrderedMap<DslValue>,effect:&mut RetainedAllocationEffect<'_>)->Retai...
   |         ^^^^^^^
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/🦀️.rs:24)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/🦀️.rs:24:72
   |
24 | ...erved(||work.advance(&mut source,&values,g));let ready=turn.result.unwrap();receipt(work.step_progress(),g,born,released);if read...
   |                 -------                     ^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                 |
   |                 arguments to this method are incorrect
   |
note: method defined here
  --> ✏️s/🔌️plugins/🌀️procedural/🫀️foundation/🧵️retained-source/📦️packages/🦀️rust/../../../🧬️generation/🌊️flow-overlay/🦀️.rs:30:9
   |
30 |  pub fn advance(&mut self,source:&mut FlowHostSnapshot,values:&OrderedMap<DslValue>,effect:&mut RetainedAllocationEffect<'_>)->Retai...
   |         ^^^^^^^
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/🦀️.rs:27)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/🦀️.rs:27:164
   |
27 | ...leased)=observed(||work.close_step(g));receipt(turn.result.unwrap().progress(),g,born,released)}assert!(work.terminal_is_empty());
   |                            ^^^^^^^^^^---
   |                                      ||
   |                                      |expected `usize`, found `RetainedCloneGrant`
   |                                      argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> ✏️s/🔌️plugins/🌀️procedural/🫀️foundation/🧵️retained-source/📦️packages/🦀️rust/../../../🧬️generation/🌊️flow-overlay/🦀️.rs:64:9
   |
64 |  pub fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{self.progress=Default::def...
   |         ^^^^^^^^^^
help: provide the argument
   |
27 -   work.begin_close();for _ in 0..100000{if work.terminal_is_empty(){break}let g=grant(work.next_close_demands(4).unwrap());let(turn,born,released)=observed(||work.close_step(g));receipt(turn.result.unwrap().progress(),g,born,released)}assert!(work.terminal_is_empty());
27 +   work.begin_close();for _ in 0..100000{if work.terminal_is_empty(){break}let g=grant(work.next_close_demands(4).unwrap());let(turn,born,released)=observed(||work.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */));receipt(turn.result.unwrap().progress(),g,born,released)}assert!(work.terminal_is_empty());
   |
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/🦀️.rs:27)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/🦀️.rs:27:192
   |
27 | ...released)=observed(||work.close_step(g));receipt(turn.result.unwrap().progress(),g,born,released)}assert!(work.terminal_is_empty());
   |                                                          ^^^^^^ unknown field
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/🦀️.rs:29)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/🦀️.rs:29:145
    |
 29 | ...released)=observed(||close.step(g).unwrap());receipt(step.progress(),g,born,released)}assert!(close.terminal_is_empty());
    |                               ^^^^---
    |                                   ||
    |                                   |expected `usize`, found `RetainedCloneGrant`
    |                                   argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 29 -   for _ in 0..100000{if close.terminal_is_empty(){break}let g=grant(close.selected_demand(4).unwrap());let(step,born,released)=observed(||close.step(g).unwrap());receipt(step.progress(),g,born,released)}assert!(close.terminal_is_empty());
 29 +   for _ in 0..100000{if close.terminal_is_empty(){break}let g=grant(close.selected_demand(4).unwrap());let(step,born,released)=observed(||close.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap());receipt(step.progress(),g,born,released)}assert!(close.terminal_is_empty());
    |
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/🦀️.rs:29)

```text
error[E0599]: no method named `unwrap` found for enum `RetainedWorkPoll<T, E>` in the current scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🧬️generation/🌊️flow-overlay/🧪️laws/🦀️.rs:29:153
   |
29 | ...ed(||close.step(g).unwrap());receipt(step.progress(),g,born,released)}assert!(close.terminal_is_empty());
   |                       ^^^^^^ method not found in `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🌊️flow-source/📋️rows/🧪️tests/🦀️.rs:19)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔬️retained-source-laws/📦️packages/🦀️rust/../../../../../../../../../../🫀️foundation/🌊️flow-source/📋️rows/🧪️tests/🦀️.rs:19:88
   |
19 | ...observed(||work.advance(&mut rows,denied));assert_eq!(step.work,0);assert!(!step.result.unwrap());assert_eq!((born,released),(0,0...
   |                    -------           ^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                    |
   |                    arguments to this method are incorrect
   |
note: method defined here
  --> ✏️s/🔌️plugins/🌀️procedural/🫀️foundation/🧵️retained-source/📦️packages/🦀️rust/../../../🌊️flow-source/📋️rows/🦀️.rs:25:9
   |
25 |  pub fn advance(&mut self,rows:&mut Vec<T>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<bool>{self.progress=Defaul...
   |         ^^^^^^^
```
