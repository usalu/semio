# 🩹 First Errors of `semio-s-artifact-animate-presentation-tile-grid` (tests)

Workspace `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T07:55:55Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.toml --jobs 1 -p semio-s-artifact-animate-presentation-v1 -p semio-s-artifact-animate-presentation-animation -p semio-s-artifact-animate-presentation-video -p semio-s-artifact-animate-presentation-animate -p semio-s-artifact-animate-presentation-viewer -p semio-s-artifact-animate-presentation-examples -p semio-s-artifact-animate-presentation-inferences -p semio-s-artifact-animate-presentation-tests -p semio-s-artifact-animate-presentation-schema -p semio-s-artifact-animate-presentation-mutations -p semio-s-artifact-animate-presentation-mut-family -p semio-s-artifact-animate-presentation-tile-grid -p semio-s-artifact-animate-presentation -p semio-s-artifact-animate-presentation-host`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️tile-grid/📦️packages/🦀️rust/./././../../../../✏️editor/🎚️config/🧪️tests/🔬️unit/🦀️.rs:32)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️tile-grid/📦️packages/🦀️rust/./././../../../../✏️editor/🎚️config/🧪️tests/🔬️unit/🦀️.rs:32:38
   |
32 |     let restored = backwards[0].diff(&forward).diff().clone();
   |                                 ---- ^^^^^^^^ expected `&PresentationConfig`, found `&PresentationConfigDiff`
   |                                 |
   |                                 arguments to this method are incorrect
   |
   = note: expected reference `&component::PresentationConfig`
              found reference `&component::PresentationConfigDiff`
note: method defined here
  --> 🧰️framework/🔨️modules/📡️replication/🎮️mutation/📦️packages/🦀️rust/../../❄️reference/🦀️.rs:6:5
   |
 6 |  fn diff(&self,base:&P)->MutationOutcome<Self::ReferenceDiff>;
   |     ^^^^
```

## Error 2 (/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/macros/mod.rs:60)

```text
error[E0277]: can't compare `component::PresentationConfigDiff` with `component::PresentationConfig`
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️tile-grid/📦️packages/🦀️rust/./././../../../../✏️editor/🎚️config/🧪️tests/🔬️unit/🦀️.rs:33:5
   |
33 |     assert_eq!(&restored, config, "backwards() must exactly restore the pre-operation config");
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no implementation for `component::PresentationConfigDiff == component::PresentationConfig`
   |
help: the trait `PartialEq<component::PresentationConfig>` is not implemented for `component::PresentationConfigDiff`
      but trait `PartialEq<component::PresentationConfigDiff>` is implemented for it
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️tile-grid/📦️packages/🦀️rust/./././../../../../✏️editor/🎚️config/🦀️.rs:81:33
   |
81 | #[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
   |                                 ^^^^^^^^^
   = help: for that trait implementation, expected `component::PresentationConfigDiff`, found `component::PresentationConfig`
   = note: required for `&component::PresentationConfigDiff` to implement `PartialEq<&component::PresentationConfig>`
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️tile-grid/📦️packages/🦀️rust/./././../../../../✏️editor/🎚️config/🧪️tests/🔬️unit/🦀️.rs:34)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️tile-grid/📦️packages/🦀️rust/./././../../../../✏️editor/🎚️config/🧪️tests/🔬️unit/🦀️.rs:34:5
   |
28 | fn round_trip_config(config: &PresentationConfig, operation: &PresentationConfigMutation) -> PresentationConfig {
   |                                                                                              ------------------ expected `component::PresentationConfig` because of return type
...
34 |     forward
   |     ^^^^^^^ expected `PresentationConfig`, found `PresentationConfigDiff`
```
