# 🩹 First Errors of `semio-s-artifact-shooting-shooting-mutations` (tests)

Workspace `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T08:22:44Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.toml --jobs 1 -p semio-s-artifact-shooting-shooting-config -p semio-s-artifact-shooting-shooting-shooting -p semio-s-artifact-shooting-shooting-inferences -p semio-s-artifact-shooting-shooting-schema -p semio-s-artifact-shooting-shooting-tests -p semio-s-artifact-shooting-shooting-mut-any-3 -p semio-s-artifact-shooting-shooting-mut-any-2 -p semio-s-artifact-shooting-shooting-mut-family -p semio-s-artifact-shooting-shooting-mutations -p semio-s-artifact-shooting-shooting-tests-dims-sun -p semio-s-artifact-shooting-shooting-set-active-asset -p semio-s-artifact-shooting-shooting-mut-any -p semio-s-artifact-shooting-shooting`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23)

```text
error[E0277]: the trait bound `semio_s_artifact_shooting_shooting_mut_family::mutations::create_asset::CreateAsset: serde::Serialize` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23:25
   |
23 | #[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
   |                         ^^^^^^^^^^^^^^^^ unsatisfied trait bound
...
28 |     CreateAsset(crate::standards::v1::subsets::any::schema::mutations::create_asset::CreateAsset),
   |                 -------------------------------------------------------------------------------- required by a bound introduced by this call
   |
   = help: the trait `semio_ui_locale::Serialize` is not implemented for `semio_s_artifact_shooting_shooting_mut_family::mutations::create_asset::CreateAsset`
   = note: for local types consider adding `#[derive(serde::Serialize)]` to your `semio_s_artifact_shooting_shooting_mut_family::mutations::create_asset::CreateAsset` type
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
           and 1404 others
note: required by a bound in `mirror::standards::v1::subsets::any::schema::mutations::component::_::_serde::__private228::ser::serialize_tagged_newtype`
  --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.228/src/private/ser.rs:27:8
   |
17 | pub fn serialize_tagged_newtype<S, T>(
   |        ------------------------ required by a bound in this function
...
27 |     T: Serialize,
   |        ^^^^^^^^^ required by this bound in `serialize_tagged_newtype`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mutations/51cae86f65a8f1d0/out/semio_s_artifact_shooting_shooting_mutations-51cae86f65a8f1d0.long-type-9466038298024715918.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the derive macro `serde::Serialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23)

```text
error[E0277]: the trait bound `semio_s_artifact_shooting_shooting_mut_family::mutations::delete_asset::DeleteAsset: serde::Serialize` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23:25
   |
23 | #[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
   |                         ^^^^^^^^^^^^^^^^ unsatisfied trait bound
...
29 |     DeleteAsset(crate::standards::v1::subsets::any::schema::mutations::delete_asset::DeleteAsset),
   |                 -------------------------------------------------------------------------------- required by a bound introduced by this call
   |
   = help: the trait `semio_ui_locale::Serialize` is not implemented for `semio_s_artifact_shooting_shooting_mut_family::mutations::delete_asset::DeleteAsset`
   = note: for local types consider adding `#[derive(serde::Serialize)]` to your `semio_s_artifact_shooting_shooting_mut_family::mutations::delete_asset::DeleteAsset` type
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
           and 1404 others
note: required by a bound in `mirror::standards::v1::subsets::any::schema::mutations::component::_::_serde::__private228::ser::serialize_tagged_newtype`
  --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.228/src/private/ser.rs:27:8
   |
17 | pub fn serialize_tagged_newtype<S, T>(
   |        ------------------------ required by a bound in this function
...
27 |     T: Serialize,
   |        ^^^^^^^^^ required by this bound in `serialize_tagged_newtype`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mutations/51cae86f65a8f1d0/out/semio_s_artifact_shooting_shooting_mutations-51cae86f65a8f1d0.long-type-9466038298024715918.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the derive macro `serde::Serialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23)

```text
error[E0277]: the trait bound `RenameAsset: serde::Serialize` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23:25
   |
23 | #[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
   |                         ^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Serialize` is not implemented for `RenameAsset`
...
30 |     RenameAsset(crate::standards::v1::subsets::any::schema::mutations::rename_asset::RenameAsset),
   |                 -------------------------------------------------------------------------------- required by a bound introduced by this call
   |
   = note: for local types consider adding `#[derive(serde::Serialize)]` to your `RenameAsset` type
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
           and 1404 others
note: required by a bound in `mirror::standards::v1::subsets::any::schema::mutations::component::_::_serde::__private228::ser::serialize_tagged_newtype`
  --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.228/src/private/ser.rs:27:8
   |
17 | pub fn serialize_tagged_newtype<S, T>(
   |        ------------------------ required by a bound in this function
...
27 |     T: Serialize,
   |        ^^^^^^^^^ required by this bound in `serialize_tagged_newtype`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mutations/51cae86f65a8f1d0/out/semio_s_artifact_shooting_shooting_mutations-51cae86f65a8f1d0.long-type-12412906640341905706.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the derive macro `serde::Serialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23)

```text
error[E0277]: the trait bound `semio_s_artifact_shooting_shooting_mut_family::mutations::change_asset_url::ChangeAssetUrl: serde::Serialize` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23:25
   |
23 | #[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
   |                         ^^^^^^^^^^^^^^^^ unsatisfied trait bound
...
31 |     ChangeAssetUrl(crate::standards::v1::subsets::any::schema::mutations::change_asset_url::ChangeAssetUrl),
   |                    --------------------------------------------------------------------------------------- required by a bound introduced by this call
   |
   = help: the trait `semio_ui_locale::Serialize` is not implemented for `semio_s_artifact_shooting_shooting_mut_family::mutations::change_asset_url::ChangeAssetUrl`
   = note: for local types consider adding `#[derive(serde::Serialize)]` to your `semio_s_artifact_shooting_shooting_mut_family::mutations::change_asset_url::ChangeAssetUrl` type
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
           and 1404 others
note: required by a bound in `mirror::standards::v1::subsets::any::schema::mutations::component::_::_serde::__private228::ser::serialize_tagged_newtype`
  --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.228/src/private/ser.rs:27:8
   |
17 | pub fn serialize_tagged_newtype<S, T>(
   |        ------------------------ required by a bound in this function
...
27 |     T: Serialize,
   |        ^^^^^^^^^ required by this bound in `serialize_tagged_newtype`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mutations/51cae86f65a8f1d0/out/semio_s_artifact_shooting_shooting_mutations-51cae86f65a8f1d0.long-type-9466038298024715918.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the derive macro `serde::Serialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦��packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23)

```text
error[E0277]: the trait bound `semio_s_artifact_shooting_shooting_mut_family::mutations::reorder_assets::ReorderAssets: serde::Serialize` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23:25
   |
23 | #[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
   |                         ^^^^^^^^^^^^^^^^ unsatisfied trait bound
...
32 |     ReorderAssets(crate::standards::v1::subsets::any::schema::mutations::reorder_assets::ReorderAssets),
   |                   ------------------------------------------------------------------------------------ required by a bound introduced by this call
   |
   = help: the trait `semio_ui_locale::Serialize` is not implemented for `semio_s_artifact_shooting_shooting_mut_family::mutations::reorder_assets::ReorderAssets`
   = note: for local types consider adding `#[derive(serde::Serialize)]` to your `semio_s_artifact_shooting_shooting_mut_family::mutations::reorder_assets::ReorderAssets` type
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
           and 1404 others
note: required by a bound in `mirror::standards::v1::subsets::any::schema::mutations::component::_::_serde::__private228::ser::serialize_tagged_newtype`
  --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.228/src/private/ser.rs:27:8
   |
17 | pub fn serialize_tagged_newtype<S, T>(
   |        ------------------------ required by a bound in this function
...
27 |     T: Serialize,
   |        ^^^^^^^^^ required by this bound in `serialize_tagged_newtype`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mutations/51cae86f65a8f1d0/out/semio_s_artifact_shooting_shooting_mutations-51cae86f65a8f1d0.long-type-9466038298024715918.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the derive macro `serde::Serialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀��.rs:23)

```text
error[E0277]: the trait bound `semio_s_artifact_shooting_shooting_mut_any::mutations::drag_assets::DragAssets: serde::Serialize` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23:25
   |
23 | #[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
   |                         ^^^^^^^^^^^^^^^^ unsatisfied trait bound
...
33 |     DragAssets(crate::standards::v1::subsets::any::schema::mutations::drag_assets::DragAssets),
   |                ------------------------------------------------------------------------------ required by a bound introduced by this call
   |
   = help: the trait `semio_ui_locale::Serialize` is not implemented for `semio_s_artifact_shooting_shooting_mut_any::mutations::drag_assets::DragAssets`
   = note: for local types consider adding `#[derive(serde::Serialize)]` to your `semio_s_artifact_shooting_shooting_mut_any::mutations::drag_assets::DragAssets` type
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
           and 1404 others
note: required by a bound in `mirror::standards::v1::subsets::any::schema::mutations::component::_::_serde::__private228::ser::serialize_tagged_newtype`
  --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.228/src/private/ser.rs:27:8
   |
17 | pub fn serialize_tagged_newtype<S, T>(
   |        ------------------------ required by a bound in this function
...
27 |     T: Serialize,
   |        ^^^^^^^^^ required by this bound in `serialize_tagged_newtype`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mutations/51cae86f65a8f1d0/out/semio_s_artifact_shooting_shooting_mutations-51cae86f65a8f1d0.long-type-9466038298024715918.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the derive macro `serde::Serialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23)

```text
error[E0277]: the trait bound `semio_s_artifact_shooting_shooting_mut_any::mutations::rotate_assets::RotateAssets: serde::Serialize` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23:25
   |
23 | #[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
   |                         ^^^^^^^^^^^^^^^^ unsatisfied trait bound
...
34 |     RotateAssets(crate::standards::v1::subsets::any::schema::mutations::rotate_assets::RotateAssets),
   |                  ---------------------------------------------------------------------------------- required by a bound introduced by this call
   |
   = help: the trait `semio_ui_locale::Serialize` is not implemented for `semio_s_artifact_shooting_shooting_mut_any::mutations::rotate_assets::RotateAssets`
   = note: for local types consider adding `#[derive(serde::Serialize)]` to your `semio_s_artifact_shooting_shooting_mut_any::mutations::rotate_assets::RotateAssets` type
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
           and 1404 others
note: required by a bound in `mirror::standards::v1::subsets::any::schema::mutations::component::_::_serde::__private228::ser::serialize_tagged_newtype`
  --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.228/src/private/ser.rs:27:8
   |
17 | pub fn serialize_tagged_newtype<S, T>(
   |        ------------------------ required by a bound in this function
...
27 |     T: Serialize,
   |        ^^^^^^^^^ required by this bound in `serialize_tagged_newtype`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mutations/51cae86f65a8f1d0/out/semio_s_artifact_shooting_shooting_mutations-51cae86f65a8f1d0.long-type-9466038298024715918.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the derive macro `serde::Serialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23)

```text
error[E0277]: the trait bound `semio_s_artifact_shooting_shooting_mut_any::mutations::scale_assets::ScaleAssets: serde::Serialize` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/➕️create-asset/🧪️tests/➕️appends/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🦀️.rs:23:25
   |
23 | #[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
   |                         ^^^^^^^^^^^^^^^^ unsatisfied trait bound
...
35 |     ScaleAssets(crate::standards::v1::subsets::any::schema::mutations::scale_assets::ScaleAssets),
   |                 -------------------------------------------------------------------------------- required by a bound introduced by this call
   |
   = help: the trait `semio_ui_locale::Serialize` is not implemented for `semio_s_artifact_shooting_shooting_mut_any::mutations::scale_assets::ScaleAssets`
   = note: for local types consider adding `#[derive(serde::Serialize)]` to your `semio_s_artifact_shooting_shooting_mut_any::mutations::scale_assets::ScaleAssets` type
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
           and 1404 others
note: required by a bound in `mirror::standards::v1::subsets::any::schema::mutations::component::_::_serde::__private228::ser::serialize_tagged_newtype`
  --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.228/src/private/ser.rs:27:8
   |
17 | pub fn serialize_tagged_newtype<S, T>(
   |        ------------------------ required by a bound in this function
...
27 |     T: Serialize,
   |        ^^^^^^^^^ required by this bound in `serialize_tagged_newtype`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-mutations/51cae86f65a8f1d0/out/semio_s_artifact_shooting_shooting_mutations-51cae86f65a8f1d0.long-type-9466038298024715918.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the derive macro `serde::Serialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```
