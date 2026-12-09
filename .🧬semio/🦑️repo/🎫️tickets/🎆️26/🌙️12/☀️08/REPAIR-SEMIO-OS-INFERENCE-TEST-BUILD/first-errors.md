# 🩹 First Errors of `semio-os-inference` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:44:46Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-canonical-json -p semio-os-store-operation-wire -p semio-os-store-document -p semio-os-store-child -p semio-os-store-ephemeral -p semio-os-inference -p semio-os-directory -p semio-os-directory-client -p semio-os-directory-client-tests -p semio-os-directory-binary -p semio-os-directory-access-policy -p semio-os-directory-tests-1 -p semio-os-directory-tests-2 -p semio-os-directory-browser-actor -p semio-os-directory-check-in -p semio-os-directory-schema -p semio-os-playbook-contract -p semio-framework-artifact-playbook-playbook -p semio-os-spr-cli -p semio-os-command -p semio-os-command-tests -p semio-os-history-codec -p semio-os-history -p semio-os-history-identity`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482)

```text
error[E0277]: the trait bound `SharedAllocation<Vec<i64>>: semio_framework_value_retirement::RetireOwned` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482:35
    |
482 | #[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_framework_value_retirement::RetireOwned` is not implemented for `SharedAllocation<Vec<i64>>`
    |
    = help: the following other types implement trait `semio_framework_value_retirement::RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 484 others
note: required by a bound in `semio_framework_value_retirement::retirement::Deferred`
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🦀️.rs:749:23
    |
749 | pub struct Deferred<T:RetireOwned>{original:ManuallyDrop<Option<T>>}
    |                       ^^^^^^^^^^^ required by this bound in `Deferred`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p4b1bb/debug/build/semio-os-inference/89b4422878152923/out/semio_os_inference-89b4422878152923.long-type-887330638223038023.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482)

```text
error[E0277]: the trait bound `SharedAllocation<Vec<i64>>: semio_framework_value_retirement::RetireOwned` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482:35
    |
482 | #[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_framework_value_retirement::RetireOwned` is not implemented for `SharedAllocation<Vec<i64>>`
    |
    = help: the following other types implement trait `semio_framework_value_retirement::RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 484 others
    = note: required for `semio_framework_value_retirement::retirement::Deferred<SharedAllocation<Vec<i64>>>` to implement `semio_framework_value_retirement::retirement::RetirementCursor`
    = note: required for the cast from `&semio_framework_value_retirement::retirement::Deferred<SharedAllocation<Vec<i64>>>` to `&dyn semio_framework_value_retirement::retirement::RetirementCursor`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p4b1bb/debug/build/semio-os-inference/89b4422878152923/out/semio_os_inference-89b4422878152923.long-type-887330638223038023.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482)

```text
error[E0277]: the trait bound `SharedAllocation<Vec<i64>>: semio_framework_value_retirement::RetireOwned` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482:35
    |
482 | #[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_framework_value_retirement::RetireOwned` is not implemented for `SharedAllocation<Vec<i64>>`
    |
    = help: the following other types implement trait `semio_framework_value_retirement::RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 484 others
    = note: required for `semio_framework_value_retirement::retirement::Deferred<SharedAllocation<Vec<i64>>>` to implement `semio_framework_value_retirement::retirement::RetirementCursor`
    = note: required for the cast from `&mut semio_framework_value_retirement::retirement::Deferred<SharedAllocation<Vec<i64>>>` to `&mut dyn semio_framework_value_retirement::retirement::RetirementCursor`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p4b1bb/debug/build/semio-os-inference/89b4422878152923/out/semio_os_inference-89b4422878152923.long-type-887330638223038023.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482)

```text
error[E0277]: the trait bound `SharedAllocation<Vec<i64>>: semio_framework_value_retirement::RetireOwned` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482:35
    |
482 | #[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_framework_value_retirement::RetireOwned` is not implemented for `SharedAllocation<Vec<i64>>`
    |
    = help: the following other types implement trait `semio_framework_value_retirement::RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 484 others
note: required by a bound in `field_birth_demand`
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🧱️record/🦀️.rs:9:29
    |
  9 | pub fn field_birth_demand<T:RetireOwned>(value:&T)->Result<RetirementDemand,ValueError>{let mut demand=retirement_cursor_birth_dema...
    |                             ^^^^^^^^^^^ required by this bound in `field_birth_demand`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p4b1bb/debug/build/semio-os-inference/89b4422878152923/out/semio_os_inference-89b4422878152923.long-type-887330638223038023.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482)

```text
error[E0277]: the trait bound `SharedAllocation<Vec<i64>>: semio_framework_value_retirement::RetireOwned` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482:35
    |
482 | #[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_framework_value_retirement::RetireOwned` is not implemented for `SharedAllocation<Vec<i64>>`
    |
    = help: the following other types implement trait `semio_framework_value_retirement::RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 484 others
note: required by a bound in `admit_field_with`
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🧱️record/🦀️.rs:19:34
    |
 19 | pub unsafe fn admit_field_with<T:RetireOwned>(value:*const T,effect:&mut RetainedAllocationEffect<'_>,take:impl FnOnce()->T)->Retir...
    |                                  ^^^^^^^^^^^ required by this bound in `admit_field_with`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p4b1bb/debug/build/semio-os-inference/89b4422878152923/out/semio_os_inference-89b4422878152923.long-type-887330638223038023.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482)

```text
error[E0277]: the trait bound `SharedAllocation<Vec<i64>>: semio_framework_value_retirement::RetireOwned` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482:35
    |
482 | #[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_framework_value_retirement::RetireOwned` is not implemented for `SharedAllocation<Vec<i64>>`
    |
    = help: the following other types implement trait `semio_framework_value_retirement::RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 484 others
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p4b1bb/debug/build/semio-os-inference/89b4422878152923/out/semio_os_inference-89b4422878152923.long-type-887330638223038023.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482)

```text
error[E0277]: the trait bound `SharedAllocation<Vec<i64>>: semio_framework_value_retirement::RetireOwned` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482:35
    |
482 | #[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_framework_value_retirement::RetireOwned` is not implemented for `SharedAllocation<Vec<i64>>`
    |
    = help: the following other types implement trait `semio_framework_value_retirement::RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 484 others
note: required by a bound in `semio_framework_value_retirement::retirement::Deferred`
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🦀️.rs:749:23
    |
749 | pub struct Deferred<T:RetireOwned>{original:ManuallyDrop<Option<T>>}
    |                       ^^^^^^^^^^^ required by this bound in `Deferred`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p4b1bb/debug/build/semio-os-inference/89b4422878152923/out/semio_os_inference-89b4422878152923.long-type-887330638223038023.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482)

```text
error[E0277]: the trait bound `SharedAllocation<Vec<i64>>: semio_framework_value_retirement::RetireOwned` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:482:35
    |
482 | #[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
    |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `semio_framework_value_retirement::RetireOwned` is not implemented for `SharedAllocation<Vec<i64>>`
    |
    = help: the following other types implement trait `semio_framework_value_retirement::RetireOwned`:
              &'static semio_framework_dsl_token::UnitSpec
              &'static str
              ()
              (A, B)
              (A, B, C)
              (A, B, C, D)
              (A, B, C, D, E)
              (A, B, C, D, E, F)
            and 484 others
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p4b1bb/debug/build/semio-os-inference/89b4422878152923/out/semio_os_inference-89b4422878152923.long-type-887330638223038023.txt'
    = note: consider using `--verbose` to print the full type name to the console
    = note: this error originates in the derive macro `semio_framework_value::RetireOwned` (in Nightly builds, run with -Z macro-backtrace for more info)
```
