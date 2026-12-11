# 🩹 First Errors of `semio-s-artifact-bim-model-inferences` (tests)

Workspace `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T12:51:00Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml --jobs 1 -p semio-s-artifact-bim-model-viewer -p semio-s-artifact-bim-model-examples -p semio-s-artifact-bim-model-gbxml -p semio-s-artifact-bim-model-svg -p semio-s-artifact-bim-model-ifc -p semio-s-artifact-bim-model-ifc-2x3-stdio -p semio-s-artifact-bim-model-sheets -p semio-s-artifact-bim-model-ifc-2 -p semio-s-artifact-bim-model-io -p semio-s-artifact-bim-model-sqlite-schema -p semio-s-artifact-bim-model-spaces -p semio-s-artifact-bim-model-storey-levels -p semio-s-artifact-bim-model-costs -p semio-s-artifact-bim-model-inferences -p semio-s-artifact-bim-model-incremental-tests -p semio-s-artifact-bim-model-family-tests -p semio-s-artifact-bim-model-plan-linework -p semio-s-artifact-bim-model-tests-4 -p semio-s-artifact-bim-model-ramp-runs -p semio-s-artifact-bim-model-tests-3 -p semio-s-artifact-bim-model-curtain-walls -p semio-s-artifact-bim-model-tests-5 -p semio-s-artifact-bim-model-quantities -p semio-s-artifact-bim-model-wall-layout`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:195)

```text
error[E0576]: cannot find method or associated constant `retire_projection` in trait `ColdMutationDiff`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:195:69
    |
195 |                     <ModelDiff as ColdMutationDiff<ModelSnapshot>>::retire_projection(broken);
    |                                                                     ^^^^^^^^^^^^^^^^^ not found in `ColdMutationDiff`
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130)

```text
error[E0277]: the trait bound `session::SnapshotStamp: RetireOwned` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130:10
    |
130 | #[derive(semio_framework_value::RetireOwned)]
    |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `RetireOwned` is not implemented for `session::SnapshotStamp`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:36:1
    |
 36 | pub struct SnapshotStamp(pub [u8; 32]);
    | ^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 2332 others
    = note: required for `std::option::Option<session::SnapshotStamp>` to implement `RetireOwned`
note: required by a bound in `semio_framework_value::retirement::Deferred`
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🦀️.rs:749:23
    |
749 | pub struct Deferred<T:RetireOwned>{original:ManuallyDrop<Option<T>>}
    |                       ^^^^^^^^^^^ required by this bound in `Deferred`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdd9eb/debug/build/semio-s-artifact-bim-model-inferences/45044e4351fb0a8c/out/semio_s_artifact_bim_model_inferences-45044e4351fb0a8c.long-type-15798592682730210313.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130)

```text
error[E0277]: the trait bound `session::SnapshotStamp: RetireOwned` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130:10
    |
130 | #[derive(semio_framework_value::RetireOwned)]
    |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `RetireOwned` is not implemented for `session::SnapshotStamp`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:36:1
    |
 36 | pub struct SnapshotStamp(pub [u8; 32]);
    | ^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 2332 others
    = note: required for `std::option::Option<session::SnapshotStamp>` to implement `RetireOwned`
    = note: required for `semio_framework_value::retirement::Deferred<std::option::Option<session::SnapshotStamp>>` to implement `RetirementCursor`
    = note: 4 redundant requirements hidden
    = note: required for `RetirementFieldsPair<RetirementFieldsPair<_, _>, _>` to implement `RetirementCursor`
    = note: required for the cast from `&RetirementFieldsPair<RetirementFieldsPair<_, _>, _>` to `&dyn RetirementCursor`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdd9eb/debug/build/semio-s-artifact-bim-model-inferences/45044e4351fb0a8c/out/semio_s_artifact_bim_model_inferences-45044e4351fb0a8c.long-type-15798592682730210313.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130)

```text
error[E0277]: the trait bound `session::SnapshotStamp: RetireOwned` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130:10
    |
130 | #[derive(semio_framework_value::RetireOwned)]
    |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `RetireOwned` is not implemented for `session::SnapshotStamp`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:36:1
    |
 36 | pub struct SnapshotStamp(pub [u8; 32]);
    | ^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 2332 others
    = note: required for `std::option::Option<session::SnapshotStamp>` to implement `RetireOwned`
    = note: required for `semio_framework_value::retirement::Deferred<std::option::Option<session::SnapshotStamp>>` to implement `RetirementCursor`
    = note: 4 redundant requirements hidden
    = note: required for `RetirementFieldsPair<RetirementFieldsPair<_, _>, _>` to implement `RetirementCursor`
    = note: required for the cast from `&mut RetirementFieldsPair<RetirementFieldsPair<_, _>, _>` to `&mut dyn RetirementCursor`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdd9eb/debug/build/semio-s-artifact-bim-model-inferences/45044e4351fb0a8c/out/semio_s_artifact_bim_model_inferences-45044e4351fb0a8c.long-type-15798592682730210313.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130)

```text
error[E0277]: the trait bound `session::SnapshotStamp: RetireOwned` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130:10
    |
130 | #[derive(semio_framework_value::RetireOwned)]
    |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `RetireOwned` is not implemented for `session::SnapshotStamp`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:36:1
    |
 36 | pub struct SnapshotStamp(pub [u8; 32]);
    | ^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 2332 others
    = note: required for `std::option::Option<session::SnapshotStamp>` to implement `RetireOwned`
note: required by a bound in `field_birth_demand`
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🧱️record/🦀️.rs:9:29
    |
  9 | pub fn field_birth_demand<T:RetireOwned>(value:&T)->Result<RetirementDemand,ValueError>{let mut demand=retirement_cursor_birth_dema...
    |                             ^^^^^^^^^^^ required by this bound in `field_birth_demand`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdd9eb/debug/build/semio-s-artifact-bim-model-inferences/45044e4351fb0a8c/out/semio_s_artifact_bim_model_inferences-45044e4351fb0a8c.long-type-15798592682730210313.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130)

```text
error[E0277]: the trait bound `session::SnapshotStamp: RetireOwned` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130:10
    |
130 | #[derive(semio_framework_value::RetireOwned)]
    |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `RetireOwned` is not implemented for `session::SnapshotStamp`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:36:1
    |
 36 | pub struct SnapshotStamp(pub [u8; 32]);
    | ^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 2332 others
    = note: required for `std::option::Option<session::SnapshotStamp>` to implement `RetireOwned`
note: required by a bound in `admit_field_with`
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🧱️record/🦀️.rs:19:34
    |
 19 | pub unsafe fn admit_field_with<T:RetireOwned>(value:*const T,effect:&mut RetainedAllocationEffect<'_>,take:impl FnOnce()->T)->Retir...
    |                                  ^^^^^^^^^^^ required by this bound in `admit_field_with`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdd9eb/debug/build/semio-s-artifact-bim-model-inferences/45044e4351fb0a8c/out/semio_s_artifact_bim_model_inferences-45044e4351fb0a8c.long-type-15798592682730210313.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130)

```text
error[E0277]: the trait bound `session::SnapshotStamp: RetireOwned` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130:10
    |
130 | #[derive(semio_framework_value::RetireOwned)]
    |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `RetireOwned` is not implemented for `session::SnapshotStamp`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:36:1
    |
 36 | pub struct SnapshotStamp(pub [u8; 32]);
    | ^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 2332 others
    = note: required for `std::option::Option<session::SnapshotStamp>` to implement `RetireOwned`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdd9eb/debug/build/semio-s-artifact-bim-model-inferences/45044e4351fb0a8c/out/semio_s_artifact_bim_model_inferences-45044e4351fb0a8c.long-type-15798592682730210313.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130)

```text
error[E0277]: the trait bound `session::SnapshotStamp: RetireOwned` is not satisfied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:130:10
    |
130 | #[derive(semio_framework_value::RetireOwned)]
    |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
    |
help: the trait `RetireOwned` is not implemented for `session::SnapshotStamp`
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/./././././././../../🕸️model-graph/📡️session/🦀️.rs:36:1
    |
 36 | pub struct SnapshotStamp(pub [u8; 32]);
    | ^^^^^^^^^^^^^^^^^^^^^^^^
    = help: the following other types implement trait `RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 2332 others
    = note: required for `std::option::Option<session::SnapshotStamp>` to implement `RetireOwned`
note: required by a bound in `semio_framework_value::retirement::Deferred`
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🦀️.rs:749:23
    |
749 | pub struct Deferred<T:RetireOwned>{original:ManuallyDrop<Option<T>>}
    |                       ^^^^^^^^^^^ required by this bound in `Deferred`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/pdd9eb/debug/build/semio-s-artifact-bim-model-inferences/45044e4351fb0a8c/out/semio_s_artifact_bim_model_inferences-45044e4351fb0a8c.long-type-15798592682730210313.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```
