# 🩹 First Errors of `semio-s-artifact-shooting-shooting-tests-dims-sun` (tests)

Workspace `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T08:22:44Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.toml --jobs 1 -p semio-s-artifact-shooting-shooting-config -p semio-s-artifact-shooting-shooting-shooting -p semio-s-artifact-shooting-shooting-inferences -p semio-s-artifact-shooting-shooting-schema -p semio-s-artifact-shooting-shooting-tests -p semio-s-artifact-shooting-shooting-mut-any-3 -p semio-s-artifact-shooting-shooting-mut-any-2 -p semio-s-artifact-shooting-shooting-mut-family -p semio-s-artifact-shooting-shooting-mutations -p semio-s-artifact-shooting-shooting-tests-dims-sun -p semio-s-artifact-shooting-shooting-set-active-asset -p semio-s-artifact-shooting-shooting-mut-any -p semio-s-artifact-shooting-shooting`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:26)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:26:5
     |
  26 |     serde_json::from_str((*MUTATION)).expect("mutation decodes")
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `ShootingMutation`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingMutation` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `semio_ui_locale::Deserialize<'de>`:
               `&'a Path` implements `semio_ui_locale::Deserialize<'de>`
               `&'a RawValue` implements `semio_ui_locale::Deserialize<'de>`
               `&'a [u8]` implements `semio_ui_locale::Deserialize<'de>`
               `&'a str` implements `semio_ui_locale::Deserialize<'de>`
               `()` implements `semio_ui_locale::Deserialize<'de>`
               `(T,)` implements `semio_ui_locale::Deserialize<'de>`
               `(T0, T1)` implements `semio_ui_locale::Deserialize<'de>`
               `(T0, T1, T2)` implements `semio_ui_locale::Deserialize<'de>`
             and 1346 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-tests-dims-sun/c746407d0f8df807/out/semio_s_artifact_shooting_shooting_tests_dims_sun-c746407d0f8df807.long-type-12670574511292322216.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:66)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Serialize` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:66:42
    |
 66 |     let reencoded = serde_json::to_value(mutation()).expect("mutation encodes");
    |                     -------------------- ^^^^^^^^^^ the trait `semio_ui_locale::Serialize` is not implemented for `ShootingMutation`
    |                     |
    |                     required by a bound introduced by this call
    |
    = note: for local types consider adding `#[derive(serde::Serialize)]` to your `ShootingMutation` type
    = note: for types from other crates check whether the crate offers a `serde` feature flag
    = help: the following other types implement trait `semio_ui_locale::Serialize`:
              &'a T
              &'a mut T
              ()
              (T,)
              (T0, T1)
              (T0, T1, T2)
              (T0, T1, T2, T3)
              (T0, T1, T2, T3, T4)
            and 1403 others
note: required by a bound in `serde_json::to_value`
   --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/value/mod.rs:997:8
    |
995 | pub fn to_value<T>(value: T) -> Result<Value, Error>
    |        -------- required by a bound in this function
996 | where
997 |     T: Serialize,
    |        ^^^^^^^^^ required by this bound in `to_value`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-tests-dims-sun/c746407d0f8df807/out/semio_s_artifact_shooting_shooting_tests_dims_sun-c746407d0f8df807.long-type-12670574511292322216.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:79)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:79:42
     |
  79 | ...ootingMutation = serde_json::from_str(r#"{"mutation":"changeSceneSunIntensity","newIntensity":0.0}"#).expect("probe mutation de...
     |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `ShootingMutation`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingMutation` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `semio_ui_locale::Deserialize<'de>`:
               `&'a Path` implements `semio_ui_locale::Deserialize<'de>`
               `&'a RawValue` implements `semio_ui_locale::Deserialize<'de>`
               `&'a [u8]` implements `semio_ui_locale::Deserialize<'de>`
               `&'a str` implements `semio_ui_locale::Deserialize<'de>`
               `()` implements `semio_ui_locale::Deserialize<'de>`
               `(T,)` implements `semio_ui_locale::Deserialize<'de>`
               `(T0, T1)` implements `semio_ui_locale::Deserialize<'de>`
               `(T0, T1, T2)` implements `semio_ui_locale::Deserialize<'de>`
             and 1346 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-tests-dims-sun/c746407d0f8df807/out/semio_s_artifact_shooting_shooting_tests_dims_sun-c746407d0f8df807.long-type-12670574511292322216.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:82)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:82:38
     |
  82 | ...ootingMutation = serde_json::from_str(r#"{"mutation":"changeSceneSunIntensity","newIntensity":-1.0}"#).expect("probe mutation d...
     |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `ShootingMutation`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingMutation` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `semio_ui_locale::Deserialize<'de>`:
               `&'a Path` implements `semio_ui_locale::Deserialize<'de>`
               `&'a RawValue` implements `semio_ui_locale::Deserialize<'de>`
               `&'a [u8]` implements `semio_ui_locale::Deserialize<'de>`
               `&'a str` implements `semio_ui_locale::Deserialize<'de>`
               `()` implements `semio_ui_locale::Deserialize<'de>`
               `(T,)` implements `semio_ui_locale::Deserialize<'de>`
               `(T0, T1)` implements `semio_ui_locale::Deserialize<'de>`
               `(T0, T1, T2)` implements `semio_ui_locale::Deserialize<'de>`
             and 1346 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-tests-dims-sun/c746407d0f8df807/out/semio_s_artifact_shooting_shooting_tests_dims_sun-c746407d0f8df807.long-type-12670574511292322216.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🔅️change-scene-ambient-intensity/🧪️tests/🔅️dims/🦀️.rs:26)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🔅️change-scene-ambient-intensity/🧪️tests/🔅️dims/🦀️.rs:26:5
     |
  26 |     serde_json::from_str((*MUTATION)).expect("mutation decodes")
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `ShootingMutation`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingMutation` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `semio_ui_locale::Deserialize<'de>`:
               `&'a Path` implements `semio_ui_locale::Deserialize<'de>`
               `&'a RawValue` implements `semio_ui_locale::Deserialize<'de>`
               `&'a [u8]` implements `semio_ui_locale::Deserialize<'de>`
               `&'a str` implements `semio_ui_locale::Deserialize<'de>`
               `()` implements `semio_ui_locale::Deserialize<'de>`
               `(T,)` implements `semio_ui_locale::Deserialize<'de>`
               `(T0, T1)` implements `semio_ui_locale::Deserialize<'de>`
               `(T0, T1, T2)` implements `semio_ui_locale::Deserialize<'de>`
             and 1346 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-tests-dims-sun/c746407d0f8df807/out/semio_s_artifact_shooting_shooting_tests_dims_sun-c746407d0f8df807.long-type-12670574511292322216.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🔅️change-scene-ambient-intensity/🧪️tests/🔅️dims/🦀️.rs:67)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Serialize` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🔅️change-scene-ambient-intensity/🧪️tests/🔅️dims/🦀️.rs:67:42
    |
 67 |     let reencoded = serde_json::to_value(mutation()).expect("mutation encodes");
    |                     -------------------- ^^^^^^^^^^ the trait `semio_ui_locale::Serialize` is not implemented for `ShootingMutation`
    |                     |
    |                     required by a bound introduced by this call
    |
    = note: for local types consider adding `#[derive(serde::Serialize)]` to your `ShootingMutation` type
    = note: for types from other crates check whether the crate offers a `serde` feature flag
    = help: the following other types implement trait `semio_ui_locale::Serialize`:
              &'a T
              &'a mut T
              ()
              (T,)
              (T0, T1)
              (T0, T1, T2)
              (T0, T1, T2, T3)
              (T0, T1, T2, T3, T4)
            and 1403 others
note: required by a bound in `serde_json::to_value`
   --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/value/mod.rs:997:8
    |
995 | pub fn to_value<T>(value: T) -> Result<Value, Error>
    |        -------- required by a bound in this function
996 | where
997 |     T: Serialize,
    |        ^^^^^^^^^ required by this bound in `to_value`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-tests-dims-sun/c746407d0f8df807/out/semio_s_artifact_shooting_shooting_tests_dims_sun-c746407d0f8df807.long-type-12670574511292322216.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🔅️change-scene-ambient-intensity/🧪️tests/🔅️dims/🦀️.rs:80)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🔅️change-scene-ambient-intensity/🧪️tests/🔅️dims/🦀️.rs:80:38
     |
  80 | ...tingMutation = serde_json::from_str(r#"{"mutation":"changeSceneAmbientIntensity","newIntensity":-0.5}"#).expect("probe mutation...
     |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `ShootingMutation`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingMutation` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `semio_ui_locale::Deserialize<'de>`:
               `&'a Path` implements `semio_ui_locale::Deserialize<'de>`
               `&'a RawValue` implements `semio_ui_locale::Deserialize<'de>`
               `&'a [u8]` implements `semio_ui_locale::Deserialize<'de>`
               `&'a str` implements `semio_ui_locale::Deserialize<'de>`
               `()` implements `semio_ui_locale::Deserialize<'de>`
               `(T,)` implements `semio_ui_locale::Deserialize<'de>`
               `(T0, T1)` implements `semio_ui_locale::Deserialize<'de>`
               `(T0, T1, T2)` implements `semio_ui_locale::Deserialize<'de>`
             and 1346 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-tests-dims-sun/c746407d0f8df807/out/semio_s_artifact_shooting_shooting_tests_dims_sun-c746407d0f8df807.long-type-12670574511292322216.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🌑️change-scene-shadow-enabled/🧪️tests/🌑️switches/🦀️.rs:26)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🌑️change-scene-shadow-enabled/🧪️tests/🌑️switches/🦀️.rs:26:5
     |
  26 |     serde_json::from_str((*MUTATION)).expect("mutation decodes")
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `ShootingMutation`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingMutation` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `semio_ui_locale::Deserialize<'de>`:
               `&'a Path` implements `semio_ui_locale::Deserialize<'de>`
               `&'a RawValue` implements `semio_ui_locale::Deserialize<'de>`
               `&'a [u8]` implements `semio_ui_locale::Deserialize<'de>`
               `&'a str` implements `semio_ui_locale::Deserialize<'de>`
               `()` implements `semio_ui_locale::Deserialize<'de>`
               `(T,)` implements `semio_ui_locale::Deserialize<'de>`
               `(T0, T1)` implements `semio_ui_locale::Deserialize<'de>`
               `(T0, T1, T2)` implements `semio_ui_locale::Deserialize<'de>`
             and 1346 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-tests-dims-sun/c746407d0f8df807/out/semio_s_artifact_shooting_shooting_tests_dims_sun-c746407d0f8df807.long-type-12670574511292322216.txt'
     = note: consider using `--verbose` to print the full type name to the console
```
