# 🩹 First Errors of `semio-s-artifact-gis-gisterrain-operations` (tests)

Workspace `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T06:36:17Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.toml --jobs 1 -p semio-s-artifact-gis-gisterrain-editor -p semio-s-artifact-gis-gisterrain-operations -p semio-s-artifact-gis-gisterrain-inferences -p semio-s-artifact-gis-gisterrain-schema -p semio-s-artifact-gis-gisterrain-relocated-engine-tests -p semio-s-artifact-gis-gisterrain-terrain-descriptor -p semio-s-artifact-gis-gisterrain`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/./././././././../../../🧬️mutations/📥change-imported-features/🦀️.rs:16)

```text
error[E0277]: the trait bound `ImportedMap: serde::Serialize` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/./././././././../../../🧬️mutations/📥change-imported-features/🦀️.rs:16:25
     |
  16 |   #[cfg_attr(test, derive(Serialize, Deserialize))]
     |                           ^^^^^^^^^ the trait `semio_ui_locale::Serialize` is not implemented for `ImportedMap`
...
  22 | /     #[dsl(key = "new-imported-map")]
  23 | |     #[value(default, skip_serializing_if="Option::is_none")]
  24 | |     pub new_imported_map: Option<crate::schema::imported_map::ImportedMap>,
     | |__________________________________________________________________________- required by a bound introduced by this call
     |
     = note: for local types consider adding `#[derive(serde::Serialize)]` to your `ImportedMap` type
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
             and 921 others
     = note: required for `std::option::Option<ImportedMap>` to implement `semio_ui_locale::Serialize`
note: required by a bound in `standards::v1::subsets::any::schema::mutations::change_exaggeration::component::_::_serde::ser::SerializeStruct::serialize_field`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.228/src/ser/mod.rs:1917:21
     |
1915 |     fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
     |        --------------- required by a bound in this associated function
1916 |     where
1917 |         T: ?Sized + Serialize;
     |                     ^^^^^^^^^ required by this bound in `SerializeStruct::serialize_field`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pc8598/debug/build/semio-s-artifact-gis-gisterrain-operations/e8a33fd9f6b5c3be/out/semio_s_artifact_gis_gisterrain_operations-e8a33fd9f6b5c3be.long-type-13714116124886239304.txt'
     = note: consider using `--verbose` to print the full type name to the console
     = note: this error originates in the derive macro `Serialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/./././././././../../../🧬️mutations/📥change-imported-features/🦀️.rs:24)

```text
error[E0277]: the trait bound `ImportedMap: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/./././././././../../../🧬️mutations/📥change-imported-features/🦀️.rs:24:27
     |
  24 |     pub new_imported_map: Option<crate::schema::imported_map::ImportedMap>,
     |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `ImportedMap`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ImportedMap` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `semio_ui_locale::Deserialize<'de>`:
               &'a Path
               &'a RawValue
               &'a [u8]
               &'a str
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
             and 934 others
     = note: required for `std::option::Option<ImportedMap>` to implement `semio_ui_locale::Deserialize<'_>`
note: required by a bound in `next_element`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.228/src/de/mod.rs:1771:12
     |
1769 |     fn next_element<T>(&mut self) -> Result<Option<T>, Self::Error>
     |        ------------ required by a bound in this associated function
1770 |     where
1771 |         T: Deserialize<'de>,
     |            ^^^^^^^^^^^^^^^^ required by this bound in `SeqAccess::next_element`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pc8598/debug/build/semio-s-artifact-gis-gisterrain-operations/e8a33fd9f6b5c3be/out/semio_s_artifact_gis_gisterrain_operations-e8a33fd9f6b5c3be.long-type-13714116124886239304.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/./././././././../../../🧬️mutations/📥change-imported-features/🦀️.rs:24)

```text
error[E0277]: the trait bound `ImportedMap: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/./././././././../../../🧬️mutations/📥change-imported-features/🦀️.rs:24:27
     |
  24 |     pub new_imported_map: Option<crate::schema::imported_map::ImportedMap>,
     |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `ImportedMap`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ImportedMap` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `semio_ui_locale::Deserialize<'de>`:
               &'a Path
               &'a RawValue
               &'a [u8]
               &'a str
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
             and 934 others
     = note: required for `std::option::Option<ImportedMap>` to implement `semio_ui_locale::Deserialize<'_>`
note: required by a bound in `next_value`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.228/src/de/mod.rs:1916:12
     |
1914 |     fn next_value<V>(&mut self) -> Result<V, Self::Error>
     |        ---------- required by a bound in this associated function
1915 |     where
1916 |         V: Deserialize<'de>,
     |            ^^^^^^^^^^^^^^^^ required by this bound in `MapAccess::next_value`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pc8598/debug/build/semio-s-artifact-gis-gisterrain-operations/e8a33fd9f6b5c3be/out/semio_s_artifact_gis_gisterrain_operations-e8a33fd9f6b5c3be.long-type-13714116124886239304.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/./././././././../../../🧬️mutations/📥change-imported-features/🦀️.rs:16)

```text
error[E0277]: the trait bound `ImportedMap: serde::Deserialize<'de>` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/./././././././../../../🧬️mutations/📥change-imported-features/🦀️.rs:16:36
   |
16 | #[cfg_attr(test, derive(Serialize, Deserialize))]
   |                                    ^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `ImportedMap`
   |
   = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ImportedMap` type
   = note: for types from other crates check whether the crate offers a `serde` feature flag
   = help: the following other types implement trait `semio_ui_locale::Deserialize<'de>`:
             &'a Path
             &'a RawValue
             &'a [u8]
             &'a str
             ()
             (T,)
             (T0, T1)
             (T0, T1, T2)
           and 934 others
   = note: required for `std::option::Option<ImportedMap>` to implement `semio_ui_locale::Deserialize<'_>`
note: required by a bound in `standards::v1::subsets::any::schema::mutations::change_exaggeration::component::_::_serde::__private228::de::missing_field`
  --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.228/src/private/de.rs:26:8
   |
24 | pub fn missing_field<'de, V, E>(field: &'static str) -> Result<V, E>
   |        ------------- required by a bound in this function
25 | where
26 |     V: Deserialize<'de>,
   |        ^^^^^^^^^^^^^^^^ required by this bound in `missing_field`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pc8598/debug/build/semio-s-artifact-gis-gisterrain-operations/e8a33fd9f6b5c3be/out/semio_s_artifact_gis_gisterrain_operations-e8a33fd9f6b5c3be.long-type-13714116124886239304.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the derive macro `Deserialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/././././././../../../../🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:90)

```text
error[E0308]: mismatched types
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/⚙️operations/📦️packages/🦀️rust/././././././../../../../🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:90:47
   |
90 |         match disposer.close_step(&mut store, grant).expect("terrain document store close step") {
   |                        ----------             ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                        |
   |                        arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️lifecycle/🧱️owner/📦️packages/🦀️rust/../../../🦀️.rs:27:8
   |
27 |     fn close_step(&mut self, owner: &mut T, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecy...
   |        ^^^^^^^^^^
```
