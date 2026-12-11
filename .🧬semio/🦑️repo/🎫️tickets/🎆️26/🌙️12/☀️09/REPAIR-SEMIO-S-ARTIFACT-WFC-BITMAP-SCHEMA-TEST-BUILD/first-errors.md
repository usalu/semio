# 🩹 First Errors of `semio-s-artifact-wfc-bitmap-schema` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T03:01:15Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.toml --jobs 1 -p semio-s-artifact-wfc-bitmap-fill -p semio-s-artifact-wfc-bitmap-pin-solution -p semio-s-artifact-wfc-bitmap-bitmap -p semio-s-artifact-wfc-bitmap-tests -p semio-s-artifact-wfc-bitmap-transient -p semio-s-artifact-wfc-bitmap-inferences -p semio-s-artifact-wfc-bitmap-schema -p semio-s-artifact-wfc-bitmap-snapshot -p semio-s-artifact-wfc-bitmap-mut-family -p semio-s-artifact-wfc-bitmap-mut-family-2 -p semio-s-artifact-wfc-bitmap-tests-shrinks-output-pin -p semio-s-artifact-wfc-bitmap`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/././././././../../🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:64)

```text
error[E0433]: cannot find module or crate `store` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/././././././../../🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:64:27
   |
64 |         let targets: &dyn store::ArtifactOperationTargets = &mutation;
   |                           ^^^^^ use of unresolved module or unlinked crate `store`
   |
   = help: if you wanted to use a crate named `store`, use `cargo add store` to add it to your `Cargo.toml`
help: consider importing this crate
   |
 4 + use semio_plugin::plugin_app_close_prelude::store;
   |
```
