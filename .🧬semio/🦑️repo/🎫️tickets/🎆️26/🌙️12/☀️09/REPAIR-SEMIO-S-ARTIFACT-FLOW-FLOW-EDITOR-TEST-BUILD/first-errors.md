# 🩹 First Errors of `semio-s-artifact-flow-flow-editor` (tests)

Workspace `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T05:03:20Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml --jobs 1 -p semio-s-artifact-flow-flow-config -p semio-s-artifact-flow-flow-command-retirement-tests -p semio-s-artifact-flow-flow-editor-leaves -p semio-s-artifact-flow-flow-editor-publication -p semio-s-artifact-flow-flow-editor -p semio-s-artifact-flow-flow-unit-tests-2 -p semio-s-artifact-flow-flow-unit-tests -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-viewer -p semio-s-artifact-flow-flow-inferences -p semio-s-artifact-flow-flow-tests -p semio-s-artifact-flow-flow-schema -p semio-s-artifact-flow-flow-diff -p semio-s-artifact-flow-flow-mutations -p semio-s-artifact-flow-flow`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🧵️retained/📥️original/🧪️routes.rs:6)

```text
error: couldn't read `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🧵️retained/📥️original/../🔣️donation.json`: No such file or directory (os error 2)
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🧵️retained/📥️original/🧪️routes.rs:6:53
  |
6 |  let fixture:serde_json::Value=serde_json::from_str(include_str!("../🔣️donation.json")).unwrap();let factories=[("FlowEvaluationJobFa...
  |                                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: there is a file with the same name in a different directory
  |
6 -  let fixture:serde_json::Value=serde_json::from_str(include_str!("../🔣️donation.json")).unwrap();let factories=[("FlowEvaluationJobFactory",FlowEvaluationJobFactory::TOOL_IDS),("FlowHostEffectJobFactory",FlowHostEffectJobFactory::TOOL_IDS),("FlowGraphOperationJobFactory",FlowGraphOperationJobFactory::TOOL_IDS),("FlowDirectStoreJobFactory",FlowDirectStoreJobFactory::TOOL_IDS),("FlowChildGroupJobFactory",FlowChildGroupJobFactory::TOOL_IDS)];
6 +  let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣\u{fe0f}donation.json")).unwrap();let factories=[("FlowEvaluationJobFactory",FlowEvaluationJobFactory::TOOL_IDS),("FlowHostEffectJobFactory",FlowHostEffectJobFactory::TOOL_IDS),("FlowGraphOperationJobFactory",FlowGraphOperationJobFactory::TOOL_IDS),("FlowDirectStoreJobFactory",FlowDirectStoreJobFactory::TOOL_IDS),("FlowChildGroupJobFactory",FlowChildGroupJobFactory::TOOL_IDS)];
  |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🧵️retained/🧮️evaluation/🧪️mounted.rs:21)

```text
error[E0433]: cannot find `flow_eval_tick` in `flow`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🧵️retained/🧮️evaluation/🧪️mounted.rs:21:70
   |
21 |   let command=if tick{FlowCommand::FlowEvalTick(crate::editor::flow::flow_eval_tick::FlowEvalTick{window_id:window.into(),window_kin...
   |                                                                      ^^^^^^^^^^^^^^ could not find `flow_eval_tick` in `flow`
   |
help: consider importing one of these modules
   |
 2 + use crate::editor::flow::commands::flow_eval_tick;
   |
 2 + use semio_s_artifact_flow_flow_editor_leaves::editor::flow::commands::flow_eval_tick;
   |
 2 + use semio_s_artifact_flow_flow_editor_retained::flow_eval_tick;
   |
 2 + use semio_s_artifact_flow_flow_viewer::editor::flow::commands::flow_eval_tick;
   |
help: if you import `flow_eval_tick`, refer to it directly
   |
21 -   let command=if tick{FlowCommand::FlowEvalTick(crate::editor::flow::flow_eval_tick::FlowEvalTick{window_id:window.into(),window_kind_id:window.into()})}else{FlowCommand::Evaluate(crate::editor::flow::evaluate::Evaluate{})};
21 +   let command=if tick{FlowCommand::FlowEvalTick(flow_eval_tick::FlowEvalTick{window_id:window.into(),window_kind_id:window.into()})}else{FlowCommand::Evaluate(crate::editor::flow::evaluate::Evaluate{})};
   |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🧵️retained/🧮️evaluation/🧪️mounted.rs:21)

```text
error[E0433]: cannot find `evaluate` in `flow`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🧵️retained/🧮️evaluation/🧪️mounted.rs:21:202
   |
21 | ...lowCommand::Evaluate(crate::editor::flow::evaluate::Evaluate{})};
   |                                              ^^^^^^^^ could not find `evaluate` in `flow`
   |
help: consider importing one of these modules
   |
 2 + use crate::editor::flow::commands::evaluate;
   |
 2 + use semio_s_artifact_flow_flow_editor_retained::evaluate;
   |
 2 + use semio_s_artifact_flow_flow_viewer::editor::flow::commands::evaluate;
   |
help: if you import `evaluate`, refer to it directly
   |
21 -   let command=if tick{FlowCommand::FlowEvalTick(crate::editor::flow::flow_eval_tick::FlowEvalTick{window_id:window.into(),window_kind_id:window.into()})}else{FlowCommand::Evaluate(crate::editor::flow::evaluate::Evaluate{})};
21 +   let command=if tick{FlowCommand::FlowEvalTick(crate::editor::flow::flow_eval_tick::FlowEvalTick{window_id:window.into(),window_kind_id:window.into()})}else{FlowCommand::Evaluate(evaluate::Evaluate{})};
   |
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🫧️transient/🧪️tests/🫧️transient/🦀️.rs:25)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🫧️transient/🧪️tests/🫧️transient/🦀️.rs:25:60
   |
25 |         let status = match disposer.close_step(&mut owner, grant).unwrap() {
   |                                     ----------             ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                                     |
   |                                     arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️lifecycle/🧱️owner/📦️packages/🦀️rust/../../../🦀️.rs:27:8
   |
27 |     fn close_step(&mut self, owner: &mut T, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecy...
   |        ^^^^^^^^^^
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🫧️transient/🧪️tests/🫧️transient/🦀️.rs:43)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🫧️transient/🧪️tests/🫧️transient/🦀️.rs:43:50
   |
43 |     assert_eq!(disposer.close_step(&mut foreign, foreign_grant).is_err(), fixture["rejectForeignOwner"].as_bool().unwrap());
   |                         ----------               ^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                         |
   |                         arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️lifecycle/🧱️owner/📦️packages/🦀️rust/../../../🦀️.rs:27:8
   |
27 |     fn close_step(&mut self, owner: &mut T, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecy...
   |        ^^^^^^^^^^
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🫧️transient/🧪️tests/🫧️transient/🦀️.rs:49)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🫧️transient/🧪️tests/🫧️transient/🦀️.rs:49:63
   |
49 |         if matches!(foreign_disposer.close_step(&mut foreign, grant).unwrap(), PluginLifecycleStep::Complete(_)) { break; }
   |                                      ----------               ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                                      |
   |                                      arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️lifecycle/🧱️owner/📦️packages/🦀️rust/../../../🦀️.rs:27:8
   |
27 |     fn close_step(&mut self, owner: &mut T, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecy...
   |        ^^^^^^^^^^
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🫧️transient/🧪️tests/🫧️transient/🦀️.rs:56)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🫧️transient/🧪️tests/🫧️transient/🦀️.rs:56:48
   |
56 |     assert_eq!(disposer.close_step(&mut owner, reset_grant).is_err(), fixture["rejectResetOwner"].as_bool().unwrap());
   |                         ----------             ^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                         |
   |                         arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️lifecycle/🧱️owner/📦️packages/🦀️rust/../../../🦀️.rs:27:8
   |
27 |     fn close_step(&mut self, owner: &mut T, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecy...
   |        ^^^^^^^^^^
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🫧️transient/🧪️tests/🫧️transient/🦀️.rs:61)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/././../../🫧️transient/🧪️tests/🫧️transient/🦀️.rs:61:59
   |
61 |         if matches!(reset_disposer.close_step(&mut owner, grant).unwrap(), PluginLifecycleStep::Complete(_)) { break; }
   |                                    ----------             ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                                    |
   |                                    arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️lifecycle/🧱️owner/📦️packages/🦀️rust/../../../🦀️.rs:27:8
   |
27 |     fn close_step(&mut self, owner: &mut T, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecy...
   |        ^^^^^^^^^^
```
