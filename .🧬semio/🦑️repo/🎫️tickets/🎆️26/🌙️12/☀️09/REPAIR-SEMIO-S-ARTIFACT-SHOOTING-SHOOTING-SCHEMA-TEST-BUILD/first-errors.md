# 🩹 First Errors of `semio-s-artifact-shooting-shooting-schema` (tests)

Workspace `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T08:22:44Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.toml --jobs 1 -p semio-s-artifact-shooting-shooting-config -p semio-s-artifact-shooting-shooting-shooting -p semio-s-artifact-shooting-shooting-inferences -p semio-s-artifact-shooting-shooting-schema -p semio-s-artifact-shooting-shooting-tests -p semio-s-artifact-shooting-shooting-mut-any-3 -p semio-s-artifact-shooting-shooting-mut-any-2 -p semio-s-artifact-shooting-shooting-mut-family -p semio-s-artifact-shooting-shooting-mutations -p semio-s-artifact-shooting-shooting-tests-dims-sun -p semio-s-artifact-shooting-shooting-set-active-asset -p semio-s-artifact-shooting-shooting-mut-any -p semio-s-artifact-shooting-shooting`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././../../🦀️.rs:375)

```text
error[E0277]: the trait bound `ShootingCamera: serde::Serialize` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././../../🦀️.rs:375:25
     |
 375 | #[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
     |                         ^^^^^^^^^^^^^^^^ the trait `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::Serialize` is not implemented for `ShootingCamera`
...
 380 |     pub camera: Option<ShootingCamera>,
     |     ---------------------------------- required by a bound introduced by this call
     |
     = note: for local types consider adding `#[derive(serde::Serialize)]` to your `ShootingCamera` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::Serialize`:
               &'a T
               &'a mut T
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
               (T0, T1, T2, T3)
               (T0, T1, T2, T3, T4)
             and 897 others
     = note: required for `std::option::Option<ShootingCamera>` to implement `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::Serialize`
note: required by a bound in `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::ser::SerializeStruct::serialize_field`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.228/src/ser/mod.rs:1917:21
     |
1915 |     fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
     |        --------------- required by a bound in this associated function
1916 |     where
1917 |         T: ?Sized + Serialize;
     |                     ^^^^^^^^^ required by this bound in `SerializeStruct::serialize_field`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-schema/3fc3b8eaef9019ee/out/semio_s_artifact_shooting_shooting_schema-3fc3b8eaef9019ee.long-type-6998711479682970891.txt'
     = note: consider using `--verbose` to print the full type name to the console
     = note: this error originates in the derive macro `serde::Serialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././../../🦀️.rs:380)

```text
error[E0277]: the trait bound `ShootingCamera: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././../../🦀️.rs:380:17
     |
 380 |     pub camera: Option<ShootingCamera>,
     |                 ^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
     |
     = help: the trait `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::Deserialize<'_>` is not implemented for `ShootingCamera`
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingCamera` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::Deserialize<'de>`:
               &'a Path
               &'a RawValue
               &'a [u8]
               &'a str
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
             and 913 others
     = note: required for `std::option::Option<ShootingCamera>` to implement `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::Deserialize<'_>`
note: required by a bound in `next_element`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.228/src/de/mod.rs:1771:12
     |
1769 |     fn next_element<T>(&mut self) -> Result<Option<T>, Self::Error>
     |        ------------ required by a bound in this associated function
1770 |     where
1771 |         T: Deserialize<'de>,
     |            ^^^^^^^^^^^^^^^^ required by this bound in `SeqAccess::next_element`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-schema/3fc3b8eaef9019ee/out/semio_s_artifact_shooting_shooting_schema-3fc3b8eaef9019ee.long-type-6998711479682970891.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././../../🦀️.rs:380)

```text
error[E0277]: the trait bound `ShootingCamera: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././../../🦀️.rs:380:17
     |
 380 |     pub camera: Option<ShootingCamera>,
     |                 ^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
     |
     = help: the trait `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::Deserialize<'_>` is not implemented for `ShootingCamera`
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingCamera` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     = help: the following other types implement trait `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::Deserialize<'de>`:
               &'a Path
               &'a RawValue
               &'a [u8]
               &'a str
               ()
               (T,)
               (T0, T1)
               (T0, T1, T2)
             and 913 others
     = note: required for `std::option::Option<ShootingCamera>` to implement `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::Deserialize<'_>`
note: required by a bound in `next_value`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.228/src/de/mod.rs:1916:12
     |
1914 |     fn next_value<V>(&mut self) -> Result<V, Self::Error>
     |        ---------- required by a bound in this associated function
1915 |     where
1916 |         V: Deserialize<'de>,
     |            ^^^^^^^^^^^^^^^^ required by this bound in `MapAccess::next_value`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-schema/3fc3b8eaef9019ee/out/semio_s_artifact_shooting_shooting_schema-3fc3b8eaef9019ee.long-type-6998711479682970891.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././../../🦀️.rs:375)

```text
error[E0277]: the trait bound `ShootingCamera: serde::Deserialize<'de>` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/./././././../../🦀️.rs:375:43
    |
375 | #[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
    |                                           ^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
    = help: the trait `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::Deserialize<'_>` is not implemented for `ShootingCamera`
    = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `ShootingCamera` type
    = note: for types from other crates check whether the crate offers a `serde` feature flag
    = help: the following other types implement trait `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::Deserialize<'de>`:
              &'a Path
              &'a RawValue
              &'a [u8]
              &'a str
              ()
              (T,)
              (T0, T1)
              (T0, T1, T2)
            and 913 others
    = note: required for `std::option::Option<ShootingCamera>` to implement `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::Deserialize<'_>`
note: required by a bound in `standards::v1::subsets::any::schema::component::artifact_items_8::_::_serde::__private228::de::missing_field`
   --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.228/src/private/de.rs:26:8
    |
 24 | pub fn missing_field<'de, V, E>(field: &'static str) -> Result<V, E>
    |        ------------- required by a bound in this function
 25 | where
 26 |     V: Deserialize<'de>,
    |        ^^^^^^^^^^^^^^^^ required by this bound in `missing_field`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pea9d2/debug/build/semio-s-artifact-shooting-shooting-schema/3fc3b8eaef9019ee/out/semio_s_artifact_shooting_shooting_schema-3fc3b8eaef9019ee.long-type-6998711479682970891.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `serde::Deserialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```
