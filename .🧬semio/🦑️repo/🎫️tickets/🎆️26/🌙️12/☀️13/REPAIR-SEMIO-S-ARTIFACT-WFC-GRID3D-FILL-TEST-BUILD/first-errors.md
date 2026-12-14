# 🩹 First Errors of `semio-s-artifact-wfc-grid3d-fill` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T09:27:28Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.toml --jobs 4 -p semio-s-artifact-wfc-grid3d-fill -p semio-s-artifact-wfc-grid3d-editor -p semio-s-artifact-wfc-grid3d-transient -p semio-s-artifact-wfc-grid3d-tests -p semio-s-artifact-wfc-grid3d-inferences -p semio-s-artifact-wfc-grid3d-schema -p semio-s-artifact-wfc-grid3d-snapshot -p semio-s-artifact-wfc-grid3d-mut-family -p semio-s-artifact-wfc-grid3d-mutations -p semio-s-artifact-wfc-grid3d`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/📦️packages/🦀️rust/../../🦀️.rs:102)

```text
error[E0061]: this function takes 1 argument but 0 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/📦️packages/🦀️rust/../../🦀️.rs:102:32
    |
102 |     ToolDefinition { run: Some(run_definition()), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, Local...
    |                                ^^^^^^^^^^^^^^-- argument #1 of type `&str` is missing
    |
note: function defined here
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/📦️packages/🦀️rust/../../🦀️.rs:106:8
    |
106 | pub fn run_definition(preview_window: &str) -> ToolRunDefinition {
    |        ^^^^^^^^^^^^^^ --------------------
help: provide the argument
    |
102 |     ToolDefinition { run: Some(run_definition(/* &str */)), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Fill", "Füllen"), "paint-bucket")) }
    |                                               ++++++++++
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/📦️packages/🦀️rust/../../🦀️.rs:102)

```text
error[E0061]: this function takes 1 argument but 0 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/📦️packages/🦀️rust/../../🦀️.rs:102:32
    |
102 |     ToolDefinition { run: Some(run_definition()), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, Local...
    |                                ^^^^^^^^^^^^^^-- argument #1 of type `&str` is missing
    |
note: function defined here
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/📦️packages/🦀️rust/../../🦀️.rs:106:8
    |
106 | pub fn run_definition(preview_window: &str) -> ToolRunDefinition {
    |        ^^^^^^^^^^^^^^ --------------------
help: provide the argument
    |
102 |     ToolDefinition { run: Some(run_definition(/* &str */)), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(TOOL_ID, LocalizedLabel::native("Fill", "Füllen"), "paint-bucket")) }
    |                                               ++++++++++
```
