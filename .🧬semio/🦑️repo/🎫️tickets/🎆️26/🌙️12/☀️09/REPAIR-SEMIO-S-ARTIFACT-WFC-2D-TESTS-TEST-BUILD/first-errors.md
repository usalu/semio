# 🩹 First Errors of `semio-s-artifact-wfc-2d-tests` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T02:09:57Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.toml --jobs 1 -p semio-s-artifact-wfc-2d-v1 -p semio-s-artifact-wfc-2d-config -p semio-s-artifact-wfc-2d-tests -p semio-s-artifact-wfc-2d-transient -p semio-s-artifact-wfc-2d-inferences -p semio-s-artifact-wfc-2d-schema -p semio-s-artifact-wfc-2d-diff -p semio-s-artifact-wfc-2d-mutations -p semio-s-artifact-wfc-2d-pin-slot -p semio-s-artifact-wfc-2d-mut-any -p semio-s-artifact-wfc-2d`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🧪️tests/🔬️unit/📦️packages/🦀️rust/././././././../../🦀️.rs:64)

```text
error[E0061]: this function takes 7 arguments but 6 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🧪️tests/🔬️unit/📦️packages/🦀️rust/././././././../../🦀️.rs:64:9
    |
 64 |         render(&document, &Wfc2dTransient::default(), None, 0.0, 0.0, 1.0).expect("the preview window renders");
    |         ^^^^^^------------------------------------------------------------ argument #7 of type `semio_ui_locale::Locale` is missing
    |
note: function defined here
   --> 🏅️standards/🔖️1/📦️packages/🦀️rust/🪞️mirror/./././././../../../🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs:221:8
    |
221 | pub fn render(document: &Wfc2dSnapshot, transient: &Wfc2dTransient, tool_run: Option<&ToolRunView>, camera_x: f64, camera_y: f64, z...
    |        ^^^^^^
help: provide the argument
    |
 64 |         render(&document, &Wfc2dTransient::default(), None, 0.0, 0.0, 1.0, /* semio_ui_locale::Locale */).expect("the preview window renders");
    |                                                                          +++++++++++++++++++++++++++++++
```
