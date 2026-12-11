# 🩹 First Errors of `semio-s-artifact-mathematical-equation-inferences` (tests)

Workspace `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T01:44:28Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.toml --jobs 1 -p semio-s-artifact-mathematical-equation-editor -p semio-s-artifact-mathematical-equation-examples -p semio-s-artifact-mathematical-equation-inferences -p semio-s-artifact-mathematical-equation-schema -p semio-s-artifact-mathematical-equation-snapshot -p semio-s-artifact-mathematical-equation-mutations -p semio-s-artifact-mathematical-equation-leaf-tests -p semio-s-artifact-mathematical-equation-mut-family -p semio-s-artifact-mathematical-equation-update-graph -p semio-s-artifact-mathematical-equation`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:22)

```text
error[E0599]: no method named `absorb` found for struct `mirror::standards::v1::subsets::any::schema::diff::component::EquationDiff` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:22:11
    |
 22 |     first.absorb(EquationDiff { algorithm: Some("components".into()), ..Default::default() });
    |           ^^^^^^ method not found in `mirror::standards::v1::subsets::any::schema::diff::component::EquationDiff`
    |
   ::: 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../🦀️.rs:227:8
    |
227 |     fn absorb(&mut self, other: Self);
    |        ------ the method is available for `mirror::standards::v1::subsets::any::schema::diff::component::EquationDiff` here
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🦀️.rs:19:1
    |
 19 | pub struct EquationDiff {
    | ----------------------- method `absorb` not found for this struct
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `ColdMutationDiff` which provides `absorb` is implemented but not in scope; perhaps you want to import it
    |
  1 + use crate::dsl::ColdMutationDiff;
    |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:34)

```text
error[E0599]: no method named `absorb` found for struct `mirror::standards::v1::subsets::any::schema::diff::component::EquationDiff` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:34:12
    |
 34 |     folded.absorb(EquationDiff { points: Some(EquationPointsDelta { edits: vec![EquationPointEdit::Remove { at: 2 }] }), ..Default:...
    |            ^^^^^^ method not found in `mirror::standards::v1::subsets::any::schema::diff::component::EquationDiff`
    |
   ::: 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../🦀️.rs:227:8
    |
227 |     fn absorb(&mut self, other: Self);
    |        ------ the method is available for `mirror::standards::v1::subsets::any::schema::diff::component::EquationDiff` here
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🦀️.rs:19:1
    |
 19 | pub struct EquationDiff {
    | ----------------------- method `absorb` not found for this struct
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `ColdMutationDiff` which provides `absorb` is implemented but not in scope; perhaps you want to import it
    |
  1 + use crate::dsl::ColdMutationDiff;
    |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:38)

```text
error[E0782]: expected a type, found a trait
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:38:47
   |
38 |     let restored = protocol::apply_diff_cold(&protocol::DiffAlgebra::inverse(&insert, &base), &inserted).expect("negative diff appli...
   |                                               ^^^^^^^^^^^^^^^^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
38 |     let restored = protocol::apply_diff_cold(&<dyn protocol::DiffAlgebra>::inverse(&insert, &base), &inserted).expect("negative diff applies");
   |                                               ++++                      +
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:58)

```text
error[E0599]: no method named `absorb` found for struct `mirror::standards::v1::subsets::any::schema::diff::component::EquationDiff` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:58:9
    |
 58 |     sum.absorb(remove);
    |         ^^^^^^ method not found in `mirror::standards::v1::subsets::any::schema::diff::component::EquationDiff`
    |
   ::: 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../🦀️.rs:227:8
    |
227 |     fn absorb(&mut self, other: Self);
    |        ------ the method is available for `mirror::standards::v1::subsets::any::schema::diff::component::EquationDiff` here
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🦀️.rs:19:1
    |
 19 | pub struct EquationDiff {
    | ----------------------- method `absorb` not found for this struct
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `ColdMutationDiff` which provides `absorb` is implemented but not in scope; perhaps you want to import it
    |
  1 + use crate::dsl::ColdMutationDiff;
    |
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:59)

```text
error[E0599]: no method named `absorb` found for struct `mirror::standards::v1::subsets::any::schema::diff::component::EquationDiff` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:59:9
    |
 59 |     sum.absorb(relocate);
    |         ^^^^^^ method not found in `mirror::standards::v1::subsets::any::schema::diff::component::EquationDiff`
    |
   ::: 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/📦️packages/🦀️rust/../../🦀️.rs:227:8
    |
227 |     fn absorb(&mut self, other: Self);
    |        ------ the method is available for `mirror::standards::v1::subsets::any::schema::diff::component::EquationDiff` here
    |
   ::: 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🦀️.rs:19:1
    |
 19 | pub struct EquationDiff {
    | ----------------------- method `absorb` not found for this struct
    |
    = help: items from traits can only be used if the trait is in scope
help: trait `ColdMutationDiff` which provides `absorb` is implemented but not in scope; perhaps you want to import it
    |
  1 + use crate::dsl::ColdMutationDiff;
    |
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:61)

```text
error[E0782]: expected a type, found a trait
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs:61:43
   |
61 |     assert_eq!(protocol::apply_diff_cold(&protocol::DiffAlgebra::inverse(&sum, &base), &moved).expect("valid inverse"), base);
   |                                           ^^^^^^^^^^^^^^^^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
61 |     assert_eq!(protocol::apply_diff_cold(&<dyn protocol::DiffAlgebra>::inverse(&sum, &base), &moved).expect("valid inverse"), base);
   |                                           ++++                      +
```
