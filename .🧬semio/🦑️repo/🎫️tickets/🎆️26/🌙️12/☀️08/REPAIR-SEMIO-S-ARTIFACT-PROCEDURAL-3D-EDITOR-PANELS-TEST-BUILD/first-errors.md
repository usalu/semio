# 🩹 First Errors of `semio-s-artifact-procedural-3d-editor-panels` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T15:08:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-editor-unit-tests -p semio-s-artifact-procedural-3d-editor-config -p semio-s-artifact-procedural-3d-mode-edit -p semio-s-artifact-procedural-3d-mode-generate -p semio-s-artifact-procedural-3d-flow-eval-tick -p semio-s-artifact-procedural-3d-node-graph-edit -p semio-s-artifact-procedural-3d-delete-selection -p semio-s-artifact-procedural-3d-set-widget-input -p semio-s-artifact-procedural-3d-scale-selection -p semio-s-artifact-procedural-3d-export-document -p semio-s-artifact-procedural-3d-import-document -p semio-s-artifact-procedural-3d-editor-commands -p semio-s-artifact-procedural-3d-rotate-selection -p semio-s-artifact-procedural-3d-add-widget -p semio-s-artifact-procedural-3d-set-contributions -p semio-s-artifact-procedural-3d-navigate-graph -p semio-s-artifact-procedural-3d-transforms -p semio-s-artifact-procedural-3d-editor-commands-2 -p semio-s-artifact-procedural-3d-editor-selection -p semio-s-artifact-procedural-3d-editor-presence -p semio-s-artifact-procedural-3d-editor-panels -p semio-s-artifact-procedural-3d-editor -p semio-s-artifact-procedural-3d-retained-source-laws -p semio-s-artifact-procedural-3d-terminology`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📦️packages/🦀️rust/../../🔍️inspection/🧪️tests/🔬️unit/🦀️.rs:8)

```text
error[E0061]: this method takes 0 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📦️packages/🦀️rust/../../🔍️inspection/🧪️tests/🔬️unit/🦀️.rs:8:230
   |
 8 | ...cePort"].as_str().unwrap());let port=infos.get(kind).unwrap().outputs.iter().find(|port|port.name==channel).unwrap();let schema=p...
   |                                               ^^^ ---- unexpected argument of type `&str`
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️allocation-return/📦️packages/🦀️rust/../../🔗️shared/📦️original/🦀️.rs:94:9
   |
94 |  pub fn get(&self)->&T{let source=self.source.as_ref().expect("live original alias");assert!(source.aliases.load(Ordering::Acquire)>...
   |         ^^^
help: remove the extra argument
   |
 8 -  for row in law["cases"].as_array().unwrap(){let kind=row["sourceKind"].as_str().unwrap_or(law["sourceKind"].as_str().unwrap());let channel=row["sourcePort"].as_str().unwrap_or(law["sourcePort"].as_str().unwrap());let port=infos.get(kind).unwrap().outputs.iter().find(|port|port.name==channel).unwrap();let schema=port.value_types.first().unwrap();let value=semio_framework_pack_json::parse(&(if schema=="mesh"{serde_json::json!({"$schema":schema,"data":"a".repeat(64)})}else{serde_json::json!({"$schema":schema,"handle":"a".repeat(64)})}).to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
 8 +  for row in law["cases"].as_array().unwrap(){let kind=row["sourceKind"].as_str().unwrap_or(law["sourceKind"].as_str().unwrap());let channel=row["sourcePort"].as_str().unwrap_or(law["sourcePort"].as_str().unwrap());let port=infos.get().unwrap().outputs.iter().find(|port|port.name==channel).unwrap();let schema=port.value_types.first().unwrap();let value=semio_framework_pack_json::parse(&(if schema=="mesh"{serde_json::json!({"$schema":schema,"data":"a".repeat(64)})}else{serde_json::json!({"$schema":schema,"handle":"a".repeat(64)})}).to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
   |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📦️packages/🦀️rust/../../🔍️inspection/🧪️tests/🔬️unit/🦀️.rs:8)

```text
error[E0599]: no method named `unwrap` found for reference `&HistoryFoldIndex<std::string::String, OperatorInfo>` in the current scope
 --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📦️packages/🦀️rust/../../🔍️inspection/🧪️tests/🔬️unit/🦀️.rs:8:240
  |
8 | ...et port=infos.get(kind).unwrap().outputs.iter().find(|port|port.name==channel).unwrap();let schema=port.value_types.first().unwrap...
  |                            ^^^^^^ method not found in `&HistoryFoldIndex<std::string::String, OperatorInfo>`
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📦️packages/🦀️rust/../../🔍️inspection/🧪️tests/🔬️unit/🦀️.rs:225)

```text
error[E0061]: this function takes 10 arguments but 9 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📦️packages/🦀️rust/../../🔍️inspection/🧪️tests/🔬️unit/🦀️.rs:225:20
    |
225 | ... = collection_input(&TreeWindows::for_body(&view, GENERATION_3D_PLAY_BODY_INSPECTION), semio_ui_locale::Locale::En, key, labels.input_name_rows.as_str(), "shape", "rows", &items, &semio_os_flow::neural::Cardinality::from_symbol("1024").unwrap(), labels).un...
    |       ^^^^^^^^^^^^^^^^------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ argument #10 of type `bool` is missing
    |
note: function defined here
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📦️packages/🦀️rust/../../🔍️inspection/🦀️.rs:672:4
    |
672 | fn collection_input(windows: &semio_plugin::TreeWindows<'_>, locale: semio_ui_locale::Locale, key: &str, label: &str, widget: &str, channel: &str, items: &[semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::WidgetInputValue], cardinality: &semio_os_flow::neural::Cardinality, labels: &Generation3dLabels, highlighted: bool) -...
    |    ^^^^^^^^^^^^^^^^                                                                                                                                                                                                                                                                                                            -----------------
help: provide the argument
    |
225 |         let tree = collection_input(&TreeWindows::for_body(&view, GENERATION_3D_PLAY_BODY_INSPECTION), semio_ui_locale::Locale::En, key, labels.input_name_rows.as_str(), "shape", "rows", &items, &semio_os_flow::neural::Cardinality::from_symbol("1024").unwrap(), labels, /* bool */).unwrap();
    |                                                                                                                                                                                                                                                                             ++++++++++++
```
