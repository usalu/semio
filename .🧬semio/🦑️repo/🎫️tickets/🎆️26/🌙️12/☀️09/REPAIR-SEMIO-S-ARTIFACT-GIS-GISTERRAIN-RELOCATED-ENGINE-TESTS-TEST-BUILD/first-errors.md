# 🩹 First Errors of `semio-s-artifact-gis-gisterrain-relocated-engine-tests` (tests)

Workspace `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T06:36:17Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.toml --jobs 1 -p semio-s-artifact-gis-gisterrain-editor -p semio-s-artifact-gis-gisterrain-operations -p semio-s-artifact-gis-gisterrain-inferences -p semio-s-artifact-gis-gisterrain-schema -p semio-s-artifact-gis-gisterrain-relocated-engine-tests -p semio-s-artifact-gis-gisterrain-terrain-descriptor -p semio-s-artifact-gis-gisterrain`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️relocated-engine/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🧪️tests/🧬️direct/🦀️.rs:179)

```text
error[E0599]: no method named `clone` found for type parameter `T` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️relocated-engine/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🧪️tests/🧬️direct/🦀️.rs:179:62
    |
133 | pub fn assert_leaf_contract<T>(key: &str, authored_descriptor: &str)
    |                             - method `clone` not found for this type parameter
...
179 |         let operation: GisTerrainWindowConfigMutation = leaf.clone().into();
    |                                                              ^^^^^ method not found in `T`
    |
    = help: items from traits can only be used if the type parameter is bounded by the trait
help: the following trait defines an item `clone`, perhaps you need to restrict type parameter `T` with it:
    |
135 |     T: MutationKind<GisTerrainWindowConfig, GisTerrainWindowConfigMutation> + ColdMutationKind<GisTerrainWindowConfig, GisTerrainWindowConfigMutation> + MutationLeaf + semio_framework_dsl_record::DslField + Into<GisTerrainWindowConfigMutation> + PartialEq + Debug + Clone,
    |                                                                                                                                                                                                                                                                         +++++++
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️relocated-engine/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🧪️tests/🧬️direct/🦀️.rs:183)

```text
error[E0308]: mismatched types
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️relocated-engine/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🧪️tests/🧬️direct/🦀️.rs:183:45
    |
133 | pub fn assert_leaf_contract<T>(key: &str, authored_descriptor: &str)
    |                             - expected this type parameter
...
183 |         assert_eq!(operation.diff(&before), outcome, "{}", law["id"]);
    |                                             ^^^^^^^ expected type parameter `T`, found `MutationOutcome<_>`
    |
    = note: expected type parameter `T`
                       found struct `MutationOutcome<GisTerrainWindowConfigDiff>`
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️relocated-engine/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🧪️tests/🧬️direct/🦀️.rs:196)

```text
error[E0308]: mismatched types
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️relocated-engine/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🧪️tests/🧬️direct/🦀️.rs:196:28
    |
133 | pub fn assert_leaf_contract<T>(key: &str, authored_descriptor: &str)
    |                             - expected this type parameter
...
196 |         assert_eq!(stored, expected_inverse, "{}", law["id"]);
    |                            ^^^^^^^^^^^^^^^^ expected type parameter `T`, found `Vec<GisTerrainWindowConfigMutation>`
    |
    = note: expected type parameter `T`
                       found struct `Vec<mirror::editor::gis3d::modes::view::windows::terrain::config::mutations::GisTerrainWindowConfigMutation>`
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️relocated-engine/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🧪️tests/🧬️direct/🦀️.rs:200)

```text
error[E0308]: mismatched types
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️relocated-engine/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../✏️editor/🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🧪️tests/🧬️direct/🦀️.rs:200:30
    |
133 | pub fn assert_leaf_contract<T>(key: &str, authored_descriptor: &str)
    |                             - expected this type parameter
...
200 |         assert_eq!(restored, before, "{}", law["id"]);
    |                              ^^^^^^ expected type parameter `T`, found `GisTerrainWindowConfig`
    |
    = note: expected type parameter `T`
                       found struct `mirror::editor::gis3d::modes::view::windows::terrain::config::GisTerrainWindowConfig`
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️relocated-engine/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../👁️viewer/🎭️modes/👁️view/🪟️windows/🏔️terrain/🧪️tests/🔬️unit/🦀️.rs:44)

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️relocated-engine/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../👁️viewer/🎭️modes/👁️view/🪟️windows/🏔️terrain/🧪️tests/🔬️unit/🦀️.rs:44:17
   |
44 |     let _node = render(&document);
   |                 ^^^^^^----------- argument #2 of type `&ViewModel` is missing
   |
note: function defined here
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️relocated-engine/📦️packages/🦀️rust/🪞️mirror/./././././../../../../../../👁️viewer/🎭️modes/👁️view/🪟️windows/🏔️terrain/🦀️.rs:54:8
   |
54 | pub fn render(document: &GisTerrainSnapshot, view: &semio_plugin::ViewModel) -> UiAssemblyResult<BuiltNode> {
   |        ^^^^^^                                ------------------------------
help: provide the argument
   |
44 |     let _node = render(&document, /* &ViewModel */);
   |                                 ++++++++++++++++++
```
