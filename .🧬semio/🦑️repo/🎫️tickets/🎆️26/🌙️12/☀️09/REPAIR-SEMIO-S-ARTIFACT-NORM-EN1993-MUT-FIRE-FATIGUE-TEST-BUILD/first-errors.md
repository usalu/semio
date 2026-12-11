# 🩹 First Errors of `semio-s-artifact-norm-en1993-mut-fire-fatigue` (tests)

Workspace `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T09:59:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.toml --jobs 1 -p semio-s-artifact-norm-en1993-mut-fire-fatigue -p semio-s-artifact-norm-en1993-mut-param-section-more -p semio-s-artifact-norm-en1993-mut-param-section -p semio-s-artifact-norm-en1993-mut-connections -p semio-s-artifact-norm-en1993-mut-joint-actions -p semio-s-artifact-norm-en1993-mut-joint-beam-more -p semio-s-artifact-norm-en1993-mut-joint-beam -p semio-s-artifact-norm-en1993-mut-joint-category-more -p semio-s-artifact-norm-en1993-mut-joint-category -p semio-s-artifact-norm-en1993-mut-joint-column-flange -p semio-s-artifact-norm-en1993-mut-joint-column-more -p semio-s-artifact-norm-en1993-mut-joint-column -p semio-s-artifact-norm-en1993-mut-joint-concrete-more -p semio-s-artifact-norm-en1993-mut-joint-concrete -p semio-s-artifact-norm-en1993-mut-joint-edge-more -p semio-s-artifact-norm-en1993-mut-joint-edge -p semio-s-artifact-norm-en1993-mut-joint-extension-more -p semio-s-artifact-norm-en1993-mut-joint-extension -p semio-s-artifact-norm-en1993-mut-joint-more -p semio-s-artifact-norm-en1993-mut-joint-row-alpha-more -p semio-s-artifact-norm-en1993-mut-joint-row-alpha -p semio-s-artifact-norm-en1993-mut-joint-row-more -p semio-s-artifact-norm-en1993-mut-joint-row -p semio-s-artifact-norm-en1993-mut-joint`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-bridge-fatigue/🦀️.rs:5)

```text
error[E0277]: the trait bound `BridgeFatigue: serde::Serialize` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-bridge-fatigue/🦀️.rs:5:56
     |
   5 | #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
     |                                                        ^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Serialize` is not implemented for `BridgeFatigue`
...
   9 | pub struct InsertBridgeFatigue { pub index: Option<usize>, pub bridge_fatigue_item: BridgeFatigue }
     |                                                            -------------------------------------- required by a bound introduced by this call
     |
     = note: for local types consider adding `#[derive(serde::Serialize)]` to your `BridgeFatigue` type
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
             and 896 others
note: required by a bound in `_::_serde::ser::SerializeStruct::serialize_field`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.228/src/ser/mod.rs:1917:21
     |
1915 |     fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
     |        --------------- required by a bound in this associated function
1916 |     where
1917 |         T: ?Sized + Serialize;
     |                     ^^^^^^^^^ required by this bound in `SerializeStruct::serialize_field`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-norm-en1993-mut-fire-fatigue/dfa201966e526c14/out/semio_s_artifact_norm_en1993_mut_fire_fatigue-dfa201966e526c14.long-type-15904656405584097850.txt'
     = note: consider using `--verbose` to print the full type name to the console
     = note: this error originates in the derive macro `serde::Serialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-bridge-fatigue/🦀️.rs:9)

```text
error[E0277]: the trait bound `BridgeFatigue: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-bridge-fatigue/🦀️.rs:9:85
     |
   9 | pub struct InsertBridgeFatigue { pub index: Option<usize>, pub bridge_fatigue_item: BridgeFatigue }
     |                                                                                     ^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `BridgeFatigue`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `BridgeFatigue` type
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
             and 908 others
note: required by a bound in `next_element`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.228/src/de/mod.rs:1771:12
     |
1769 |     fn next_element<T>(&mut self) -> Result<Option<T>, Self::Error>
     |        ------------ required by a bound in this associated function
1770 |     where
1771 |         T: Deserialize<'de>,
     |            ^^^^^^^^^^^^^^^^ required by this bound in `SeqAccess::next_element`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-norm-en1993-mut-fire-fatigue/dfa201966e526c14/out/semio_s_artifact_norm_en1993_mut_fire_fatigue-dfa201966e526c14.long-type-15318729185248410684.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-bridge-fatigue/🦀️.rs:9)

```text
error[E0277]: the trait bound `BridgeFatigue: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-bridge-fatigue/🦀️.rs:9:85
     |
   9 | pub struct InsertBridgeFatigue { pub index: Option<usize>, pub bridge_fatigue_item: BridgeFatigue }
     |                                                                                     ^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `BridgeFatigue`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `BridgeFatigue` type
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
             and 908 others
note: required by a bound in `next_value`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.228/src/de/mod.rs:1916:12
     |
1914 |     fn next_value<V>(&mut self) -> Result<V, Self::Error>
     |        ---------- required by a bound in this associated function
1915 |     where
1916 |         V: Deserialize<'de>,
     |            ^^^^^^^^^^^^^^^^ required by this bound in `MapAccess::next_value`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-norm-en1993-mut-fire-fatigue/dfa201966e526c14/out/semio_s_artifact_norm_en1993_mut_fire_fatigue-dfa201966e526c14.long-type-15318729185248410684.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-bridge-fatigue/🦀️.rs:5)

```text
error[E0277]: the trait bound `BridgeFatigue: serde::Deserialize<'de>` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-bridge-fatigue/🦀️.rs:5:74
   |
 5 | #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
   |                                                                          ^^^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `BridgeFatigue`
   |
   = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `BridgeFatigue` type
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
           and 908 others
note: required by a bound in `_::_serde::__private228::de::missing_field`
  --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.228/src/private/de.rs:26:8
   |
24 | pub fn missing_field<'de, V, E>(field: &'static str) -> Result<V, E>
   |        ------------- required by a bound in this function
25 | where
26 |     V: Deserialize<'de>,
   |        ^^^^^^^^^^^^^^^^ required by this bound in `missing_field`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-norm-en1993-mut-fire-fatigue/dfa201966e526c14/out/semio_s_artifact_norm_en1993_mut_fire_fatigue-dfa201966e526c14.long-type-15318729185248410684.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the derive macro `serde::Deserialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-fatigue-detail/🦀️.rs:5)

```text
error[E0277]: the trait bound `FatigueDetail: serde::Serialize` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-fatigue-detail/🦀️.rs:5:56
     |
   5 | #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
     |                                                        ^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Serialize` is not implemented for `FatigueDetail`
...
   9 | pub struct InsertFatigueDetail { pub index: Option<usize>, pub fatigue_detail: FatigueDetail }
     |                                                            --------------------------------- required by a bound introduced by this call
     |
     = note: for local types consider adding `#[derive(serde::Serialize)]` to your `FatigueDetail` type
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
             and 896 others
note: required by a bound in `_::_serde::ser::SerializeStruct::serialize_field`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.228/src/ser/mod.rs:1917:21
     |
1915 |     fn serialize_field<T>(&mut self, key: &'static str, value: &T) -> Result<(), Self::Error>
     |        --------------- required by a bound in this associated function
1916 |     where
1917 |         T: ?Sized + Serialize;
     |                     ^^^^^^^^^ required by this bound in `SerializeStruct::serialize_field`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-norm-en1993-mut-fire-fatigue/dfa201966e526c14/out/semio_s_artifact_norm_en1993_mut_fire_fatigue-dfa201966e526c14.long-type-15904656405584097850.txt'
     = note: consider using `--verbose` to print the full type name to the console
     = note: this error originates in the derive macro `serde::Serialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-fatigue-detail/🦀️.rs:9)

```text
error[E0277]: the trait bound `FatigueDetail: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-fatigue-detail/🦀️.rs:9:80
     |
   9 | pub struct InsertFatigueDetail { pub index: Option<usize>, pub fatigue_detail: FatigueDetail }
     |                                                                                ^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `FatigueDetail`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `FatigueDetail` type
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
             and 908 others
note: required by a bound in `next_element`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.228/src/de/mod.rs:1771:12
     |
1769 |     fn next_element<T>(&mut self) -> Result<Option<T>, Self::Error>
     |        ------------ required by a bound in this associated function
1770 |     where
1771 |         T: Deserialize<'de>,
     |            ^^^^^^^^^^^^^^^^ required by this bound in `SeqAccess::next_element`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-norm-en1993-mut-fire-fatigue/dfa201966e526c14/out/semio_s_artifact_norm_en1993_mut_fire_fatigue-dfa201966e526c14.long-type-8663772569581791755.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-fatigue-detail/🦀️.rs:9)

```text
error[E0277]: the trait bound `FatigueDetail: serde::Deserialize<'de>` is not satisfied
    --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-fatigue-detail/🦀️.rs:9:80
     |
   9 | pub struct InsertFatigueDetail { pub index: Option<usize>, pub fatigue_detail: FatigueDetail }
     |                                                                                ^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `FatigueDetail`
     |
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `FatigueDetail` type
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
             and 908 others
note: required by a bound in `next_value`
    --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.228/src/de/mod.rs:1916:12
     |
1914 |     fn next_value<V>(&mut self) -> Result<V, Self::Error>
     |        ---------- required by a bound in this associated function
1915 |     where
1916 |         V: Deserialize<'de>,
     |            ^^^^^^^^^^^^^^^^ required by this bound in `MapAccess::next_value`
     = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-norm-en1993-mut-fire-fatigue/dfa201966e526c14/out/semio_s_artifact_norm_en1993_mut_fire_fatigue-dfa201966e526c14.long-type-8663772569581791755.txt'
     = note: consider using `--verbose` to print the full type name to the console
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-fatigue-detail/🦀️.rs:5)

```text
error[E0277]: the trait bound `FatigueDetail: serde::Deserialize<'de>` is not satisfied
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔥️fire-fatigue/📦️packages/🦀️rust/../../../➕️insert-fatigue-detail/🦀️.rs:5:74
   |
 5 | #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
   |                                                                          ^^^^^^^^^^^^^^^^^^ the trait `semio_ui_locale::Deserialize<'_>` is not implemented for `FatigueDetail`
   |
   = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `FatigueDetail` type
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
           and 908 others
note: required by a bound in `_::_serde::__private228::de::missing_field`
  --> .cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.228/src/private/de.rs:26:8
   |
24 | pub fn missing_field<'de, V, E>(field: &'static str) -> Result<V, E>
   |        ------------- required by a bound in this function
25 | where
26 |     V: Deserialize<'de>,
   |        ^^^^^^^^^^^^^^^^ required by this bound in `missing_field`
   = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdcdbe/debug/build/semio-s-artifact-norm-en1993-mut-fire-fatigue/dfa201966e526c14/out/semio_s_artifact_norm_en1993_mut_fire_fatigue-dfa201966e526c14.long-type-8663772569581791755.txt'
   = note: consider using `--verbose` to print the full type name to the console
   = note: this error originates in the derive macro `serde::Deserialize` (in Nightly builds, run with -Z macro-backtrace for more info)
```
