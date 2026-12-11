# 🩹 First Errors of `semio-s-artifact-flow-flow-editor-publication` (tests)

Workspace `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T05:03:20Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml --jobs 1 -p semio-s-artifact-flow-flow-config -p semio-s-artifact-flow-flow-command-retirement-tests -p semio-s-artifact-flow-flow-editor-leaves -p semio-s-artifact-flow-flow-editor-publication -p semio-s-artifact-flow-flow-editor -p semio-s-artifact-flow-flow-unit-tests-2 -p semio-s-artifact-flow-flow-unit-tests -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-viewer -p semio-s-artifact-flow-flow-inferences -p semio-s-artifact-flow-flow-tests -p semio-s-artifact-flow-flow-schema -p semio-s-artifact-flow-flow-diff -p semio-s-artifact-flow-flow-mutations -p semio-s-artifact-flow-flow`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🧩️node/🧪️laws/🦀️.rs:8)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🧩️node/🧪️laws/🦀️.rs:8:185
  |
8 | ...k.close_demands(g.maximum_copy_bytes)?;close_original_retained_step(cx,d,|grant|work.close_step(grant))?;Ok(())}));assert!(turn+1<...
  |                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
  |
help: consider importing this function
  |
2 + use semio_framework_job::close_original_retained_step;
  |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🧩️node/🧪️laws/🦀️.rs:16)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🧩️node/🧪️laws/🦀️.rs:16:185
   |
16 | ....close_demands(g.maximum_copy_bytes)?;close_original_retained_step(cx,d,|grant|work.close_step(grant))?;Ok(())}));assert!(turn+1<...
   |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function
   |
 2 + use semio_framework_job::close_original_retained_step;
   |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🧩️node/🧪️laws/🦀️.rs:18)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🧩️node/🧪️laws/🦀️.rs:18:302
   |
18 | ...ement.demands(g.maximum_copy_bytes)?};close_original_retained_step(cx,d,|grant|if retirement.is_empty(){let turn=retirement.begin...
   |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function
   |
 2 + use semio_framework_job::close_original_retained_step;
   |
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🧩️node/🧪️laws/🦀️.rs:25)

```text
error[E0425]: cannot find function `widget_from_node` in module `crate::schema`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🧩️node/🧪️laws/🦀️.rs:25:55
   |
25 |   let source=input_node(case);let cold=crate::schema::widget_from_node(&source);let position=WidgetLayout{x:17.5,y:-9.0};let expecte...
   |                                                       ^^^^^^^^^^^^^^^^ not found in `crate::schema`
   |
help: consider importing one of these functions
   |
 2 + use crate::standards::v1::subsets::any::schema::artifact_items_3::widget_from_node;
   |
 2 + use semio_s_artifact_flow_flow_config::standards::v1::subsets::any::schema::artifact_items_3::widget_from_node;
   |
 2 + use semio_s_artifact_flow_flow_editor_leaves::standards::v1::subsets::any::schema::artifact_items_3::widget_from_node;
   |
 2 + use semio_s_artifact_flow_flow_inferences::standards::v1::subsets::any::schema::artifact_items_3::widget_from_node;
   |
   = and 4 other candidates
help: if you import `widget_from_node`, refer to it directly
   |
25 -   let source=input_node(case);let cold=crate::schema::widget_from_node(&source);let position=WidgetLayout{x:17.5,y:-9.0};let expected=crate::schema::flow_content_node_from_working(&cold,Some(&position));cold.retire_cold();let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let g=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:copy,maximum_capacity_bytes:16*1024*1024,maximum_release_bytes:16*1024*1024,maximum_depth:4096};native(&mut caller,&mut decoder,g,|_|Ok(()));let original=receive(&source,&mut caller,&mut decoder,g);let id=semio_framework_artifact_flow_flow::widget_id_for(&original).as_ptr();let mut work=WidgetNodeWork::new(original,position);let mut output=None;
25 +   let source=input_node(case);let cold=widget_from_node(&source);let position=WidgetLayout{x:17.5,y:-9.0};let expected=crate::schema::flow_content_node_from_working(&cold,Some(&position));cold.retire_cold();let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let g=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:copy,maximum_capacity_bytes:16*1024*1024,maximum_release_bytes:16*1024*1024,maximum_depth:4096};native(&mut caller,&mut decoder,g,|_|Ok(()));let original=receive(&source,&mut caller,&mut decoder,g);let id=semio_framework_artifact_flow_flow::widget_id_for(&original).as_ptr();let mut work=WidgetNodeWork::new(original,position);let mut output=None;
   |
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🧩️node/🧪️laws/🦀️.rs:25)

```text
error[E0425]: cannot find function `flow_content_node_from_working` in module `crate::schema`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🧩️node/🧪️laws/🦀️.rs:25:150
   |
25 | ...:-9.0};let expected=crate::schema::flow_content_node_from_working(&cold,Some(&position));cold.retire_cold();let mut caller=caller...
   |                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `crate::schema`
   |
help: consider importing one of these functions
   |
 2 + use crate::standards::v1::subsets::any::schema::artifact_items_3::flow_content_node_from_working;
   |
 2 + use semio_s_artifact_flow_flow_config::standards::v1::subsets::any::schema::artifact_items_3::flow_content_node_from_working;
   |
 2 + use semio_s_artifact_flow_flow_editor_leaves::standards::v1::subsets::any::schema::artifact_items_3::flow_content_node_from_working;
   |
 2 + use semio_s_artifact_flow_flow_inferences::standards::v1::subsets::any::schema::artifact_items_3::flow_content_node_from_working;
   |
   = and 4 other candidates
help: if you import `flow_content_node_from_working`, refer to it directly
   |
25 -   let source=input_node(case);let cold=crate::schema::widget_from_node(&source);let position=WidgetLayout{x:17.5,y:-9.0};let expected=crate::schema::flow_content_node_from_working(&cold,Some(&position));cold.retire_cold();let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let g=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:copy,maximum_capacity_bytes:16*1024*1024,maximum_release_bytes:16*1024*1024,maximum_depth:4096};native(&mut caller,&mut decoder,g,|_|Ok(()));let original=receive(&source,&mut caller,&mut decoder,g);let id=semio_framework_artifact_flow_flow::widget_id_for(&original).as_ptr();let mut work=WidgetNodeWork::new(original,position);let mut output=None;
25 +   let source=input_node(case);let cold=crate::schema::widget_from_node(&source);let position=WidgetLayout{x:17.5,y:-9.0};let expected=flow_content_node_from_working(&cold,Some(&position));cold.retire_cold();let mut caller=caller();let mut decoder=OriginalJobDecodeOwner::empty();let g=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:copy,maximum_capacity_bytes:16*1024*1024,maximum_release_bytes:16*1024*1024,maximum_depth:4096};native(&mut caller,&mut decoder,g,|_|Ok(()));let original=receive(&source,&mut caller,&mut decoder,g);let id=semio_framework_artifact_flow_flow::widget_id_for(&original).as_ptr();let mut work=WidgetNodeWork::new(original,position);let mut output=None;
   |
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🍃️leaves/🧪️laws.rs:19)

```text
error[E0425]: cannot find function `flow_content_snapshot_from_working` in module `crate::schema`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🍃️leaves/🧪️laws.rs:19:339
   |
19 | ...:ContentEdit::new(crate::schema::flow_content_snapshot_from_working(&source.widgets,&source.synapses,&source.layout));
   |                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `crate::schema`
   |
help: consider importing one of these functions
   |
 2 + use crate::standards::v1::subsets::any::schema::artifact_items_3::flow_content_snapshot_from_working;
   |
 2 + use semio_s_artifact_flow_flow_config::standards::v1::subsets::any::schema::artifact_items_3::flow_content_snapshot_from_working;
   |
 2 + use semio_s_artifact_flow_flow_editor_leaves::standards::v1::subsets::any::schema::artifact_items_3::flow_content_snapshot_from_working;
   |
 2 + use semio_s_artifact_flow_flow_inferences::standards::v1::subsets::any::schema::artifact_items_3::flow_content_snapshot_from_working;
   |
   = and 4 other candidates
help: if you import `flow_content_snapshot_from_working`, refer to it directly
   |
19 -   let mut host=flow::FlowHost::from_host_snapshot(source.clone()).with_history_store_factory(semio_framework_artifact_flow_flow::FLOW_HISTORY_STORE_FACTORY);host.set_neuron_kind_info_map(Arc::clone(&infos));host.begin_gesture();let mut edit=semio_s_artifact_flow_flow_inferences::editor::flow::edit_rules::ContentEdit::new(crate::schema::flow_content_snapshot_from_working(&source.widgets,&source.synapses,&source.layout));
19 +   let mut host=flow::FlowHost::from_host_snapshot(source.clone()).with_history_store_factory(semio_framework_artifact_flow_flow::FLOW_HISTORY_STORE_FACTORY);host.set_neuron_kind_info_map(Arc::clone(&infos));host.begin_gesture();let mut edit=semio_s_artifact_flow_flow_inferences::editor::flow::edit_rules::ContentEdit::new(flow_content_snapshot_from_working(&source.widgets,&source.synapses,&source.layout));
   |
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🍃️leaves/🧪️laws.rs:24)

```text
error[E0425]: cannot find function `flow_content_node_from_working` in module `crate::schema`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🍃️leaves/🧪️laws.rs:24:239
   |
24 | ... widget")};let node=crate::schema::flow_content_node_from_working(&add.widget,Some(&WidgetLayout{x,y}));edit.leaves.push(SemioFlo...
   |                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `crate::schema`
   |
help: consider importing one of these functions
   |
 2 + use crate::standards::v1::subsets::any::schema::artifact_items_3::flow_content_node_from_working;
   |
 2 + use semio_s_artifact_flow_flow_config::standards::v1::subsets::any::schema::artifact_items_3::flow_content_node_from_working;
   |
 2 + use semio_s_artifact_flow_flow_editor_leaves::standards::v1::subsets::any::schema::artifact_items_3::flow_content_node_from_working;
   |
 2 + use semio_s_artifact_flow_flow_inferences::standards::v1::subsets::any::schema::artifact_items_3::flow_content_node_from_working;
   |
   = and 4 other candidates
help: if you import `flow_content_node_from_working`, refer to it directly
   |
24 -    flow::FlowAuthoringRequest::AddWidget{descriptor,x,y}=>{host.add_widget_descriptor(descriptor,x,y).unwrap();let CoreMutation::AddWidget(add)=&host.pending_leaves[0]else{panic!("genuine add starts with widget")};let node=crate::schema::flow_content_node_from_working(&add.widget,Some(&WidgetLayout{x,y}));edit.leaves.push(SemioFlowMutation::InsertNode(m::insert_node::InsertNode::new(node)));},
24 +    flow::FlowAuthoringRequest::AddWidget{descriptor,x,y}=>{host.add_widget_descriptor(descriptor,x,y).unwrap();let CoreMutation::AddWidget(add)=&host.pending_leaves[0]else{panic!("genuine add starts with widget")};let node=flow_content_node_from_working(&add.widget,Some(&WidgetLayout{x,y}));edit.leaves.push(SemioFlowMutation::InsertNode(m::insert_node::InsertNode::new(node)));},
   |
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🍃️leaves/🧪️laws.rs:32)

```text
error[E0425]: cannot find function `close_original_retained_step` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️child-publication/📦️packages/🦀️rust/../../🍃️leaves/🧪️laws.rs:32:217
   |
32 | ..._close_demands(g.maximum_copy_bytes)?;close_original_retained_step(cx,d,|grant|authoring.close_step(grant))?;Ok(())}));assert!(tu...
   |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this function
   |
 2 + use semio_framework_job::close_original_retained_step;
   |
```
