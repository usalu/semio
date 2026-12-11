# 🩹 First Errors of `semio-s-artifact-vcs-vcs-schema` (tests)

Workspace `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T07:05:25Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.toml --jobs 1 -p semio-s-artifact-vcs-vcs-v1 -p semio-s-artifact-vcs-vcs-editor -p semio-s-artifact-vcs-vcs-editor-unit-tests -p semio-s-artifact-vcs-vcs-viewer -p semio-s-artifact-vcs-vcs-inferences -p semio-s-artifact-vcs-vcs-schema -p semio-s-artifact-vcs-vcs-tests -p semio-s-artifact-vcs-vcs-mutations -p semio-s-artifact-vcs-vcs`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:19)

```text
error[E0277]: the trait bound `VcsSnapshot: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:19:5
     |
  19 |     serde_json::from_str((*BEFORE)).expect("before snapshot decodes")
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `standards::v1::subsets::any::schema::component::_::_serde::Deserialize<'_>` is not implemented for `VcsSnapshot`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `VcsSnapshot` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `standards::v1::subsets::any::schema::component::_::_serde::Deserialize<'de>`:
               &'a Path
               &'a RawValue
               &'a [u8]
               &'a str
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
             and 892 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-vcs-vcs-schema/e5495d1345e4403c/out/semio_s_artifact_vcs_vcs_schema-e5495d1345e4403c.long-type-10258584933016997279.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:22)

```text
error[E0277]: the trait bound `VcsSnapshot: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:22:5
     |
  22 |     serde_json::from_str((*AFTER)).expect("after snapshot decodes")
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `standards::v1::subsets::any::schema::component::_::_serde::Deserialize<'_>` is not implemented for `VcsSnapshot`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `VcsSnapshot` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `standards::v1::subsets::any::schema::component::_::_serde::Deserialize<'de>`:
               &'a Path
               &'a RawValue
               &'a [u8]
               &'a str
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
             and 892 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-vcs-vcs-schema/e5495d1345e4403c/out/semio_s_artifact_vcs_vcs_schema-e5495d1345e4403c.long-type-10258584933016997279.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:25)

```text
error[E0277]: the trait bound `semio_s_artifact_vcs_vcs_mutations::mutations::VcsDemoMutation: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:25:5
     |
  25 |     serde_json::from_str((*MUTATION)).expect("mutation decodes")
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
     |
     = help: the trait `standards::v1::subsets::any::schema::component::_::_serde::Deserialize<'_>` is not implemented for `semio_s_artifact_vcs_vcs_mutations::mutations::VcsDemoMutation`
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `semio_s_artifact_vcs_vcs_mutations::mutations::VcsDemoMutation` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `standards::v1::subsets::any::schema::component::_::_serde::Deserialize<'de>`:
               &'a Path
               &'a RawValue
               &'a [u8]
               &'a str
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
             and 892 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-vcs-vcs-schema/e5495d1345e4403c/out/semio_s_artifact_vcs_vcs_schema-e5495d1345e4403c.long-type-10258584933016997279.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:69)

```text
error[E0277]: the trait bound `VcsSnapshot: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:69:36
     |
  69 |         let decoded: VcsSnapshot = serde_json::from_str(text).expect("snapshot decodes");
     |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `standards::v1::subsets::any::schema::component::_::_serde::Deserialize<'_>` is not implemented for `VcsSnapshot`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `VcsSnapshot` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `standards::v1::subsets::any::schema::component::_::_serde::Deserialize<'de>`:
               &'a Path
               &'a RawValue
               &'a [u8]
               &'a str
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
             and 892 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-vcs-vcs-schema/e5495d1345e4403c/out/semio_s_artifact_vcs_vcs_schema-e5495d1345e4403c.long-type-10258584933016997279.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:70)

```text
error[E0277]: the trait bound `VcsSnapshot: serde::Serialize` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:70:47
    |
 70 |         let reencoded = serde_json::to_value(&decoded).expect("snapshot encodes");
    |                         --------------------  ^^^^^^^ the trait `standards::v1::subsets::any::schema::component::_::_serde::Serialize` is not implemented for `VcsSnapshot`
    |                         |
    |                         required by a bound introduced by this call
    |
    = note: for local types consider adding `#[derive(serde::Serialize)]` to your `VcsSnapshot` type
    = note: for types from other crates check whether the crate offers a `serde` feature flag
    = help: the following other types implement trait `standards::v1::subsets::any::schema::component::_::_serde::Serialize`:
              &'a T
              &'a mut T
              ()
              (T,)
              (T0, T1)
              (T0, T1, T2)
              (T0, T1, T2, T3)
              (T0, T1, T2, T3, T4)
            and 883 others
    = note: required for `&VcsSnapshot` to implement `standards::v1::subsets::any::schema::component::_::_serde::Serialize`
note: required by a bound in `serde_json::to_value`
   --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/value/mod.rs:997:8
    |
995 | pub fn to_value<T>(value: T) -> Result<Value, Error>
    |        -------- required by a bound in this function
996 | where
997 |     T: Serialize,
    |        ^^^^^^^^^ required by this bound in `to_value`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-vcs-vcs-schema/e5495d1345e4403c/out/semio_s_artifact_vcs_vcs_schema-e5495d1345e4403c.long-type-10258584933016997279.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:74)

```text
error[E0277]: the trait bound `semio_s_artifact_vcs_vcs_mutations::mutations::VcsDemoMutation: serde::Serialize` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:74:42
    |
 74 |     let reencoded = serde_json::to_value(mutation()).expect("mutation encodes");
    |                     -------------------- ^^^^^^^^^^ unsatisfied trait bound
    |                     |
    |                     required by a bound introduced by this call
    |
    = help: the trait `standards::v1::subsets::any::schema::component::_::_serde::Serialize` is not implemented for `semio_s_artifact_vcs_vcs_mutations::mutations::VcsDemoMutation`
    = note: for local types consider adding `#[derive(serde::Serialize)]` to your `semio_s_artifact_vcs_vcs_mutations::mutations::VcsDemoMutation` type
    = note: for types from other crates check whether the crate offers a `serde` feature flag
    = help: the following other types implement trait `standards::v1::subsets::any::schema::component::_::_serde::Serialize`:
              &'a T
              &'a mut T
              ()
              (T,)
              (T0, T1)
              (T0, T1, T2)
              (T0, T1, T2, T3)
              (T0, T1, T2, T3, T4)
            and 883 others
note: required by a bound in `serde_json::to_value`
   --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/value/mod.rs:997:8
    |
995 | pub fn to_value<T>(value: T) -> Result<Value, Error>
    |        -------- required by a bound in this function
996 | where
997 |     T: Serialize,
    |        ^^^^^^^^^ required by this bound in `to_value`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-vcs-vcs-schema/e5495d1345e4403c/out/semio_s_artifact_vcs_vcs_schema-e5495d1345e4403c.long-type-10258584933016997279.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:98)

```text
error[E0277]: the trait bound `VcsDiff: serde::Serialize` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:98:41
    |
 98 |     let produced = serde_json::to_value(outcome.diff()).expect("produced diff encodes");
    |                    -------------------- ^^^^^^^^^^^^^^ the trait `standards::v1::subsets::any::schema::component::_::_serde::Serialize` is not implemented for `VcsDiff`
    |                    |
    |                    required by a bound introduced by this call
    |
    = note: for local types consider adding `#[derive(serde::Serialize)]` to your `VcsDiff` type
    = note: for types from other crates check whether the crate offers a `serde` feature flag
    = help: the following other types implement trait `standards::v1::subsets::any::schema::component::_::_serde::Serialize`:
              &'a T
              &'a mut T
              ()
              (T,)
              (T0, T1)
              (T0, T1, T2)
              (T0, T1, T2, T3)
              (T0, T1, T2, T3, T4)
            and 883 others
    = note: required for `&VcsDiff` to implement `standards::v1::subsets::any::schema::component::_::_serde::Serialize`
note: required by a bound in `serde_json::to_value`
   --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/value/mod.rs:997:8
    |
995 | pub fn to_value<T>(value: T) -> Result<Value, Error>
    |        -------- required by a bound in this function
996 | where
997 |     T: Serialize,
    |        ^^^^^^^^^ required by this bound in `to_value`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-vcs-vcs-schema/e5495d1345e4403c/out/semio_s_artifact_vcs_vcs_schema-e5495d1345e4403c.long-type-10258584933016997279.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:111)

```text
error[E0277]: the trait bound `VcsDiff: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././././../../🧬️mutations/🏷️add-tag/🧪️tests/🧪️appends-urgent-tag/🦀️.rs:111:35
     |
 111 |     let decoded: crate::VcsDiff = serde_json::from_str((*DIFF)).expect("committed diff decodes");
     |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `standards::v1::subsets::any::schema::component::_::_serde::Deserialize<'_>` is not implemented for `VcsDiff`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `VcsDiff` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `standards::v1::subsets::any::schema::component::_::_serde::Deserialize<'de>`:
               &'a Path
               &'a RawValue
               &'a [u8]
               &'a str
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
             and 892 others
note: required by a bound in `serde_json::from_str`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.149/src/de.rs:2701:8
     |
2699 | pub fn from_str<'a, T>(s: &'a str) -> Result<T>
     |        -------- required by a bound in this function
2700 | where
2701 |     T: de::Deserialize<'a>,
     |        ^^^^^^^^^^^^^^^^^^^ required by this bound in `from_str`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-vcs-vcs-schema/e5495d1345e4403c/out/semio_s_artifact_vcs_vcs_schema-e5495d1345e4403c.long-type-10258584933016997279.txt'
     = note: consider using `--verbose` to print the full type name to the console
```
