# 🩹 First Errors of `semio-s-artifact-sequence-sequence-v1` (tests)

Workspace `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T08:45:43Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/Cargo.toml --jobs 1 -p semio-s-artifact-sequence-sequence-v1 -p semio-s-artifact-sequence-sequence-editor -p semio-s-artifact-sequence-sequence-inferences -p semio-s-artifact-sequence-sequence-tests -p semio-s-artifact-sequence-sequence-schema -p semio-s-artifact-sequence-sequence`

## Error 1 (🏅️standards/🔖️1/📦️packages/🦀️rust/././././../../🪆️subsets/✳️any/✏️editor/🎮️commands/📚️example/🧪️tests/🔬️unit/🦀️.rs:35)

```text
error[E0308]: arguments to this function are incorrect
   --> 🏅️standards/🔖️1/📦️packages/🦀️rust/././././../../🪆️subsets/✳️any/✏️editor/🎮️commands/📚️example/🧪️tests/🔬️unit/🦀️.rs:35:19
    |
 35 |     let command = crate::editor::sequence::app::SequencePlayApp::command_from_action("setActiveExample", Some((semio_framework_pack...
    |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
note: expected `&mut Option<DslValue>`, found `Option<DslValue>`
   --> 🏅️standards/🔖️1/📦️packages/🦀️rust/././././../../🪆️subsets/✳️any/✏️editor/🎮️commands/📚️example/🧪️tests/🔬️unit/🦀️.rs:35:106
    |
 35 | ...ple", Some((semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "exampleId": "demo" }))).clone()), None)...
    |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: expected mutable reference `&mut Option<_>`
                            found enum `Option<_>`
note: expected `&mut Option<Fault>`, found `Option<_>`
   --> 🏅️standards/🔖️1/📦️packages/🦀️rust/././././../../🪆️subsets/✳️any/✏️editor/🎮️commands/📚️example/🧪️tests/🔬️unit/🦀️.rs:35:223
    |
 35 | ...amework_pack_json::json!({ "exampleId": "demo" }))).clone()), None).expect("setActiveExample bridges");
    |                                                                  ^^^^
    = note: expected mutable reference `&mut Option<semio_plugin::Fault>`
                            found enum `Option<_>`
note: associated function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/📦️packages/🦀️rust/../../✏️artifact-editor-trait/🦀️.rs:386:8
    |
386 |     fn command_from_action(action: &str, _args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command,...
    |        ^^^^^^^^^^^^^^^^^^^
help: consider mutably borrowing here
    |
 35 |     let command = crate::editor::sequence::app::SequencePlayApp::command_from_action("setActiveExample", &mut Some((semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "exampleId": "demo" }))).clone()), None).expect("setActiveExample bridges");
    |                                                                                                          ++++
help: consider mutably borrowing here
    |
 35 |     let command = crate::editor::sequence::app::SequencePlayApp::command_from_action("setActiveExample", Some((semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "exampleId": "demo" }))).clone()), &mut None).expect("setActiveExample bridges");
    |                                                                                                                                                                                                                               ++++
```
