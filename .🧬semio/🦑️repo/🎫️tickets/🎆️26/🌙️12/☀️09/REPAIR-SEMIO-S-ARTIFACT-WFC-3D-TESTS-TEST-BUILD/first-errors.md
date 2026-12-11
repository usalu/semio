# 🩹 First Errors of `semio-s-artifact-wfc-3d-tests` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T03:07:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.toml --jobs 1 -p semio-s-artifact-wfc-3d-config -p semio-s-artifact-wfc-3d-fill -p semio-s-artifact-wfc-3d-wfc3d -p semio-s-artifact-wfc-3d-transient -p semio-s-artifact-wfc-3d-inferences -p semio-s-artifact-wfc-3d-schema -p semio-s-artifact-wfc-3d-snapshot -p semio-s-artifact-wfc-3d-tests -p semio-s-artifact-wfc-3d-set-slot-positions -p semio-s-artifact-wfc-3d-mutations -p semio-s-artifact-wfc-3d-mut-family -p semio-s-artifact-wfc-3d`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🧪️tests/🔬️unit/🦀️.rs:81)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🧪️tests/🔬️unit/🦀️.rs:81:5
    |
 81 |     render(&document, &transient, 1.0).expect("an unsatisfiable document still assembles a surface");
    |     ^^^^^^---------------------------- argument #4 of type `dsl::Locale` is missing
    |
note: function defined here
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs:285:8
    |
285 | pub fn render(document: &Wfc3dSnapshot, transient: &Wfc3dTransient, zoom: f64, locale: semio_ui_locale::Locale) -> UiAssemblyResult...
    |        ^^^^^^
help: provide the argument
    |
 81 |     render(&document, &transient, 1.0, /* dsl::Locale */).expect("an unsatisfiable document still assembles a surface");
    |                                      +++++++++++++++++++
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🧪️tests/🔬️unit/🦀️.rs:128)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🧪️tests/🔬️unit/🦀️.rs:128:21
    |
128 |         let built = render(&document, &transient, 1.0).expect("the preview surface assembles");
    |                     ^^^^^^---------------------------- argument #4 of type `dsl::Locale` is missing
    |
note: function defined here
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs:285:8
    |
285 | pub fn render(document: &Wfc3dSnapshot, transient: &Wfc3dTransient, zoom: f64, locale: semio_ui_locale::Locale) -> UiAssemblyResult...
    |        ^^^^^^
help: provide the argument
    |
128 |         let built = render(&document, &transient, 1.0, /* dsl::Locale */).expect("the preview surface assembles");
    |                                                      +++++++++++++++++++
```
