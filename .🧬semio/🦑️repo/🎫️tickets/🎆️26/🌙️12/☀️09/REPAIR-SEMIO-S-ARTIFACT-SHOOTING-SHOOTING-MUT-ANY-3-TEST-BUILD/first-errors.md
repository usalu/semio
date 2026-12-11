# 🩹 First Errors of `semio-s-artifact-shooting-shooting-mut-any-3` (tests)

Workspace `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T08:22:44Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.toml --jobs 1 -p semio-s-artifact-shooting-shooting-config -p semio-s-artifact-shooting-shooting-shooting -p semio-s-artifact-shooting-shooting-inferences -p semio-s-artifact-shooting-shooting-schema -p semio-s-artifact-shooting-shooting-tests -p semio-s-artifact-shooting-shooting-mut-any-3 -p semio-s-artifact-shooting-shooting-mut-any-2 -p semio-s-artifact-shooting-shooting-mut-family -p semio-s-artifact-shooting-shooting-mutations -p semio-s-artifact-shooting-shooting-tests-dims-sun -p semio-s-artifact-shooting-shooting-set-active-asset -p semio-s-artifact-shooting-shooting-mut-any -p semio-s-artifact-shooting-shooting`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:26)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:26:5
     |
  26 |     serde_json::from_str((*MUTATION)).expect("mutation decodes")
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `protocol::semio_framework_value::serde::Deserialize<'_>` is not implemented for `ShootingMutation`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingMutation` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `protocol::semio_framework_value::serde::Deserialize<'de>`:
               `&'a Path` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a RawValue` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a [u8]` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a str` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `()` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T,)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T0, T1)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T0, T1, T2)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
             and 1354 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mut-any-3/08cf4ccb1fb80266/out/semio_s_artifact_shooting_shooting_mut_any_3-08cf4ccb1fb80266.long-type-356318015801305276.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:66)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Serialize` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:66:42
    |
 66 |     let reencoded = serde_json::to_value(mutation()).expect("mutation encodes");
    |                     -------------------- ^^^^^^^^^^ the trait `protocol::semio_framework_value::serde::Serialize` is not implemented for `ShootingMutation`
    |                     |
    |                     required by a bound introduced by this call
    |
    = note: for local types consider adding `#[derive(serde::Serialize)]` to your `ShootingMutation` type
    = note: for types from other crates check whether the crate offers a `serde` feature flag
    = help: the following other types implement trait `protocol::semio_framework_value::serde::Serialize`:
              &'a T
              &'a mut T
              ()
              (T,)
              (T0, T1)
              (T0, T1, T2)
              (T0, T1, T2, T3)
              (T0, T1, T2, T3, T4)
            and 1410 others
note: required by a bound in `serde_json::to_value`
   --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/value/mod.rs:997:8
    |
995 | pub fn to_value<T>(value: T) -> Result<Value, Error>
    |        -------- required by a bound in this function
996 | where
997 |     T: Serialize,
    |        ^^^^^^^^^ required by this bound in `to_value`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mut-any-3/08cf4ccb1fb80266/out/semio_s_artifact_shooting_shooting_mut_any_3-08cf4ccb1fb80266.long-type-356318015801305276.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:79)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀️.rs:79:40
     |
  79 | ...tation = serde_json::from_str(r#"{"mutation":"scaleAssets","assetIds":["asset-hero"],"sx":0.0,"sy":1.0,"sz":1.0}"#).expect("pro...
     |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `protocol::semio_framework_value::serde::Deserialize<'_>` is not implemented for `ShootingMutation`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingMutation` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `protocol::semio_framework_value::serde::Deserialize<'de>`:
               `&'a Path` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a RawValue` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a [u8]` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a str` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `()` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T,)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T0, T1)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T0, T1, T2)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
             and 1354 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mut-any-3/08cf4ccb1fb80266/out/semio_s_artifact_shooting_shooting_mut_any_3-08cf4ccb1fb80266.long-type-356318015801305276.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../📸️create-shot/🧪️tests/📸️appends/🦀️.rs:26)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../📸️create-shot/🧪️tests/📸️appends/🦀️.rs:26:5
     |
  26 |     serde_json::from_str((*MUTATION)).expect("mutation decodes")
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `protocol::semio_framework_value::serde::Deserialize<'_>` is not implemented for `ShootingMutation`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingMutation` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `protocol::semio_framework_value::serde::Deserialize<'de>`:
               `&'a Path` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a RawValue` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a [u8]` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a str` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `()` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T,)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T0, T1)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T0, T1, T2)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
             and 1354 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mut-any-3/08cf4ccb1fb80266/out/semio_s_artifact_shooting_shooting_mut_any_3-08cf4ccb1fb80266.long-type-356318015801305276.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../📸️create-shot/🧪️tests/📸️appends/🦀️.rs:69)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Serialize` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../📸️create-shot/🧪️tests/📸️appends/🦀️.rs:69:42
    |
 69 |     let reencoded = serde_json::to_value(mutation()).expect("mutation encodes");
    |                     -------------------- ^^^^^^^^^^ the trait `protocol::semio_framework_value::serde::Serialize` is not implemented for `ShootingMutation`
    |                     |
    |                     required by a bound introduced by this call
    |
    = note: for local types consider adding `#[derive(serde::Serialize)]` to your `ShootingMutation` type
    = note: for types from other crates check whether the crate offers a `serde` feature flag
    = help: the following other types implement trait `protocol::semio_framework_value::serde::Serialize`:
              &'a T
              &'a mut T
              ()
              (T,)
              (T0, T1)
              (T0, T1, T2)
              (T0, T1, T2, T3)
              (T0, T1, T2, T3, T4)
            and 1410 others
note: required by a bound in `serde_json::to_value`
   --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/value/mod.rs:997:8
    |
995 | pub fn to_value<T>(value: T) -> Result<Value, Error>
    |        -------- required by a bound in this function
996 | where
997 |     T: Serialize,
    |        ^^^^^^^^^ required by this bound in `to_value`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mut-any-3/08cf4ccb1fb80266/out/semio_s_artifact_shooting_shooting_mut_any_3-08cf4ccb1fb80266.long-type-356318015801305276.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🚮️delete-shot/🧪️tests/🚫️removes/🦀️.rs:26)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🚮️delete-shot/🧪️tests/🚫️removes/🦀️.rs:26:5
     |
  26 |     serde_json::from_str((*MUTATION)).expect("mutation decodes")
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `protocol::semio_framework_value::serde::Deserialize<'_>` is not implemented for `ShootingMutation`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingMutation` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `protocol::semio_framework_value::serde::Deserialize<'de>`:
               `&'a Path` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a RawValue` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a [u8]` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a str` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `()` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T,)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T0, T1)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T0, T1, T2)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
             and 1354 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mut-any-3/08cf4ccb1fb80266/out/semio_s_artifact_shooting_shooting_mut_any_3-08cf4ccb1fb80266.long-type-356318015801305276.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🚮️delete-shot/🧪️tests/🚫️removes/🦀️.rs:66)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Serialize` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🚮️delete-shot/🧪️tests/🚫️removes/🦀️.rs:66:42
    |
 66 |     let reencoded = serde_json::to_value(mutation()).expect("mutation encodes");
    |                     -------------------- ^^^^^^^^^^ the trait `protocol::semio_framework_value::serde::Serialize` is not implemented for `ShootingMutation`
    |                     |
    |                     required by a bound introduced by this call
    |
    = note: for local types consider adding `#[derive(serde::Serialize)]` to your `ShootingMutation` type
    = note: for types from other crates check whether the crate offers a `serde` feature flag
    = help: the following other types implement trait `protocol::semio_framework_value::serde::Serialize`:
              &'a T
              &'a mut T
              ()
              (T,)
              (T0, T1)
              (T0, T1, T2)
              (T0, T1, T2, T3)
              (T0, T1, T2, T3, T4)
            and 1410 others
note: required by a bound in `serde_json::to_value`
   --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/value/mod.rs:997:8
    |
995 | pub fn to_value<T>(value: T) -> Result<Value, Error>
    |        -------- required by a bound in this function
996 | where
997 |     T: Serialize,
    |        ^^^^^^^^^ required by this bound in `to_value`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mut-any-3/08cf4ccb1fb80266/out/semio_s_artifact_shooting_shooting_mut_any_3-08cf4ccb1fb80266.long-type-356318015801305276.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🏷️rename-shot/🧪️tests/🔤️relabels/🦀️.rs:26)

```text
error[E0277]: the trait bound `ShootingMutation: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/↕️scale-assets/🧪️tests/📏️doubles/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🏷️rename-shot/🧪️tests/🔤️relabels/🦀️.rs:26:5
     |
  26 |     serde_json::from_str((*MUTATION)).expect("mutation decodes")
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `protocol::semio_framework_value::serde::Deserialize<'_>` is not implemented for `ShootingMutation`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingMutation` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `protocol::semio_framework_value::serde::Deserialize<'de>`:
               `&'a Path` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a RawValue` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a [u8]` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `&'a str` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `()` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T,)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T0, T1)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
               `(T0, T1, T2)` implements `protocol::semio_framework_value::serde::Deserialize<'de>`
             and 1354 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mut-any-3/08cf4ccb1fb80266/out/semio_s_artifact_shooting_shooting_mut_any_3-08cf4ccb1fb80266.long-type-356318015801305276.txt'
     = note: consider using `--verbose` to print the full type name to the console
```
