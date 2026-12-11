# 🩹 First Errors of `semio-s-artifact-wfc-grid2d-v1` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T02:28:20Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.toml --jobs 1 -p semio-s-artifact-wfc-grid2d-v1 -p semio-s-artifact-wfc-grid2d-inferences -p semio-s-artifact-wfc-grid2d-schema -p semio-s-artifact-wfc-grid2d-snapshot -p semio-s-artifact-wfc-grid2d-diff -p semio-s-artifact-wfc-grid2d-create-tile -p semio-s-artifact-wfc-grid2d-tests-cuts-pinned-corner -p semio-s-artifact-wfc-grid2d`

## Error 1 (🏅️standards/🔖️1/📦️packages/🦀️rust/🪞️mirror/././././././../../../🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🧪️tests/🔬️unit/🦀️.rs:128)

```text
error[E0425]: cannot find value `TOOL_RUN_ARG_WINDOW_ID` in this scope
   --> 🏅️standards/🔖️1/📦️packages/🦀️rust/🪞️mirror/././././././../../../🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🧪️tests/🔬️unit/🦀️.rs:128:25
    |
128 |     assert_eq!(args.get(TOOL_RUN_ARG_WINDOW_ID).and_then(semio_framework_value::DslValue::as_str), Some("preview-1"));
    |                         ^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing this constant
    |
  3 + use semio_framework_tool_run::TOOL_RUN_ARG_WINDOW_ID;
    |
```
