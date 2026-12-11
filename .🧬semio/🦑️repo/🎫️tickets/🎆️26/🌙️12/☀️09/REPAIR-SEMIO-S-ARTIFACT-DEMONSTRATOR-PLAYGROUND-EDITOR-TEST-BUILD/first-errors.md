# 🩹 First Errors of `semio-s-artifact-demonstrator-playground-editor` (tests)

Workspace `✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T08:33:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.toml --jobs 1 -p semio-s-artifact-demonstrator-playground-editor -p semio-s-artifact-demonstrator-playground-examples -p semio-s-artifact-demonstrator-playground-inferences -p semio-s-artifact-demonstrator-playground-schema -p semio-s-artifact-demonstrator-playground`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:47)

```text
error[E0599]: no method named `keys` found for struct `mirror::editor::playground::component::PlaygroundCommandJobFactory` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:47:24
    |
 47 |     assert_eq!(factory.keys(), &[ToolFactoryKey::new("s.demonstrator.playground@1/*#editor", "changeSchema"), ToolFactoryKey::new("...
    |                        ^^^^ field, not a method
    |
   ::: 🧰️framework/🔨️modules/🎯️action-bus/📦️packages/🦀️rust/../../🦀️.rs:428:8
    |
428 |     fn keys(&self) -> &[ToolFactoryKey];
    |        ---- the method is available for `mirror::editor::playground::component::PlaygroundCommandJobFactory` here
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🦀️.rs:98:1
    |
 98 | pub struct PlaygroundCommandJobFactory {
    | -------------------------------------- method `keys` not found for this struct
    |
    = help: items from traits can only be used if the trait is in scope
help: remove the arguments
    |
 47 -     assert_eq!(factory.keys(), &[ToolFactoryKey::new("s.demonstrator.playground@1/*#editor", "changeSchema"), ToolFactoryKey::new("s.demonstrator.playground@1/*#editor", "setActiveExample")]);
 47 +     assert_eq!(factory.keys, &[ToolFactoryKey::new("s.demonstrator.playground@1/*#editor", "changeSchema"), ToolFactoryKey::new("s.demonstrator.playground@1/*#editor", "setActiveExample")]);
    |
help: trait `ToolJobFactory` which provides `keys` is implemented but not in scope; perhaps you want to import it
    |
  1 + use semio_plugin::ToolJobFactory;
    |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:48)

```text
error[E0599]: no method named `payload_schema_id` found for struct `mirror::editor::playground::component::PlaygroundCommandJobFactory` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:48:24
    |
 48 |     assert_eq!(factory.payload_schema_id(), PLAYGROUND_RETAINED_PAYLOAD_SCHEMA);
    |                        ^^^^^^^^^^^^^^^^^ method not found in `mirror::editor::playground::component::PlaygroundCommandJobFactory`
    |
   ::: 🧰️framework/🔨️modules/🎯️action-bus/📦️packages/🦀️rust/../../🦀️.rs:429:8
    |
429 |     fn payload_schema_id(&self) -> &str;
    |        ----------------- the method is available for `mirror::editor::playground::component::PlaygroundCommandJobFactory` here
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🦀️.rs:98:1
    |
 98 | pub struct PlaygroundCommandJobFactory {
    | -------------------------------------- method `payload_schema_id` not found for this struct
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `ToolJobFactory` which provides `payload_schema_id` is implemented but not in scope; perhaps you want to import it
    |
  1 + use semio_plugin::ToolJobFactory;
    |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:49)

```text
error[E0599]: no method named `execution_contract` found for struct `mirror::editor::playground::component::PlaygroundCommandJobFactory` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:49:24
    |
 49 |     assert_eq!(factory.execution_contract(), ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500));
    |                        ^^^^^^^^^^^^^^^^^^ method not found in `mirror::editor::playground::component::PlaygroundCommandJobFactory`
    |
   ::: 🧰️framework/🔨️modules/🎯️action-bus/📦️packages/🦀️rust/../../🦀️.rs:431:8
    |
431 |     fn execution_contract(&self) -> ToolExecutionContract;
    |        ------------------ the method is available for `mirror::editor::playground::component::PlaygroundCommandJobFactory` here
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🦀️.rs:98:1
    |
 98 | pub struct PlaygroundCommandJobFactory {
    | -------------------------------------- method `execution_contract` not found for this struct
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `ToolJobFactory` which provides `execution_contract` is implemented but not in scope; perhaps you want to import it
    |
  1 + use semio_plugin::ToolJobFactory;
    |
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:66)

```text
error[E0308]: arguments to this function are incorrect
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:66:13
    |
 66 |     assert!(PlaygroundEditor::command_from_action("changeSchema", Some((semio_framework_value::DslValue::object([("newSchema".to_st...
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
note: expected `&mut Option<DslValue>`, found `Option<DslValue>`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:66:67
    |
 66 | ...", Some((semio_framework_value::DslValue::object([("newSchema".to_string(), semio_framework_value::DslValue::String("s".repeat(maximum)))])).clone()), N...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: expected mutable reference `&mut Option<_>`
                            found enum `Option<_>`
note: expected `&mut Option<Fault>`, found `Option<_>`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:66:215
    |
 66 | ...rk_value::DslValue::String("s".repeat(maximum)))])).clone()), None).is_ok());
    |                                                                  ^^^^
    = note: expected mutable reference `&mut Option<semio_framework_diagnostic::Fault>`
                            found enum `Option<_>`
note: associated function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/📦️packages/🦀️rust/../../✏️artifact-editor-trait/🦀️.rs:386:8
    |
386 |     fn command_from_action(action: &str, _args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command,...
    |        ^^^^^^^^^^^^^^^^^^^
help: consider mutably borrowing here
    |
 66 |     assert!(PlaygroundEditor::command_from_action("changeSchema", &mut Some((semio_framework_value::DslValue::object([("newSchema".to_string(), semio_framework_value::DslValue::String("s".repeat(maximum)))])).clone()), None).is_ok());
    |                                                                   ++++
help: consider mutably borrowing here
    |
 66 |     assert!(PlaygroundEditor::command_from_action("changeSchema", Some((semio_framework_value::DslValue::object([("newSchema".to_string(), semio_framework_value::DslValue::String("s".repeat(maximum)))])).clone()), &mut None).is_ok());
    |                                                                                                                                                                                                                       ++++
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:67)

```text
error[E0308]: arguments to this function are incorrect
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:67:13
    |
 67 |     assert!(PlaygroundEditor::command_from_action("changeSchema", Some((semio_framework_value::DslValue::object([("newSchema".to_st...
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
note: expected `&mut Option<DslValue>`, found `Option<DslValue>`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:67:67
    |
 67 | ...", Some((semio_framework_value::DslValue::object([("newSchema".to_string(), semio_framework_value::DslValue::String("s".repeat(maximum + additional)))])).clone()), N...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: expected mutable reference `&mut Option<_>`
                            found enum `Option<_>`
note: expected `&mut Option<Fault>`, found `Option<_>`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:67:228
    |
 67 | ...Value::String("s".repeat(maximum + additional)))])).clone()), None).is_err());
    |                                                                  ^^^^
    = note: expected mutable reference `&mut Option<semio_framework_diagnostic::Fault>`
                            found enum `Option<_>`
note: associated function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/📦️packages/🦀️rust/../../✏️artifact-editor-trait/🦀️.rs:386:8
    |
386 |     fn command_from_action(action: &str, _args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command,...
    |        ^^^^^^^^^^^^^^^^^^^
help: consider mutably borrowing here
    |
 67 |     assert!(PlaygroundEditor::command_from_action("changeSchema", &mut Some((semio_framework_value::DslValue::object([("newSchema".to_string(), semio_framework_value::DslValue::String("s".repeat(maximum + additional)))])).clone()), None).is_err());
    |                                                                   ++++
help: consider mutably borrowing here
    |
 67 |     assert!(PlaygroundEditor::command_from_action("changeSchema", Some((semio_framework_value::DslValue::object([("newSchema".to_string(), semio_framework_value::DslValue::String("s".repeat(maximum + additional)))])).clone()), &mut None).is_err());
    |                                                                                                                                                                                                                                    ++++
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:105)

```text
error[E0308]: arguments to this function are incorrect
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:105:13
    |
105 |     assert!(PlaygroundEditor::command_from_action("noSuchAction", None, None).is_err());
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
note: expected `&mut Option<DslValue>`, found `Option<_>`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:105:67
    |
105 |     assert!(PlaygroundEditor::command_from_action("noSuchAction", None, None).is_err());
    |                                                                   ^^^^
    = note: expected mutable reference `&mut Option<DslValue>`
                            found enum `Option<_>`
note: expected `&mut Option<Fault>`, found `Option<_>`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:105:73
    |
105 |     assert!(PlaygroundEditor::command_from_action("noSuchAction", None, None).is_err());
    |                                                                         ^^^^
    = note: expected mutable reference `&mut Option<semio_framework_diagnostic::Fault>`
                            found enum `Option<_>`
note: associated function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/📦️packages/🦀️rust/../../✏️artifact-editor-trait/🦀️.rs:386:8
    |
386 |     fn command_from_action(action: &str, _args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command,...
    |        ^^^^^^^^^^^^^^^^^^^
help: consider mutably borrowing here
    |
105 |     assert!(PlaygroundEditor::command_from_action("noSuchAction", &mut None, None).is_err());
    |                                                                   ++++
help: consider mutably borrowing here
    |
105 |     assert!(PlaygroundEditor::command_from_action("noSuchAction", None, &mut None).is_err());
    |                                                                         ++++
```
