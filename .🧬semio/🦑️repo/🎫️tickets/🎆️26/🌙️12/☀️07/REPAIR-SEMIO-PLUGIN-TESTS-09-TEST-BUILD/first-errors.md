# 🩹 First Errors of `semio-plugin-tests-09` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:22:16Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09 -p semio-plugin-tests-20 -p semio-plugin-tests-07-3 -p semio-plugin-tests-05-3 -p semio-plugin-child -p semio-plugin-instance-ladders -p semio-plugin-window-kits`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:99)

```text
error: cannot find macro `app_commands` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:99:5
   |
99 |     app_commands! {
   |     ^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:34)

```text
error: cannot find macro `app_commands` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:34:5
   |
34 |     app_commands! {
   |     ^^^^^^^^^^^^
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:8)

```text
error[E0433]: cannot find `semio_framework_dsl_record` in the crate root
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:8:99
  |
8 | ...ned, semio_framework_dsl_record_derive::DslRecord)]
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ could not find `semio_framework_dsl_record` in the list of imported crates
  |
  = note: this error originates in the derive macro `semio_framework_dsl_record_derive::DslRecord` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:24)

```text
error[E0433]: cannot find `semio_framework_dsl_record` in the crate root
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:24:99
   |
24 | ...ned, semio_framework_dsl_record_derive::DslRecord)]
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ could not find `semio_framework_dsl_record` in the list of imported crates
   |
   = note: this error originates in the derive macro `semio_framework_dsl_record_derive::DslRecord` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:78)

```text
error[E0433]: cannot find `semio_framework_dsl_record` in the crate root
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:78:106
   |
78 | ...ned, semio_framework_dsl_record_derive::DslRecord)]
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ could not find `semio_framework_dsl_record` in the list of imported crates
   |
   = note: this error originates in the derive macro `semio_framework_dsl_record_derive::DslRecord` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:91)

```text
error[E0433]: cannot find `semio_framework_dsl_record` in the crate root
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:91:106
   |
91 | ...ned, semio_framework_dsl_record_derive::DslRecord)]
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ could not find `semio_framework_dsl_record` in the list of imported crates
   |
   = note: this error originates in the derive macro `semio_framework_dsl_record_derive::DslRecord` (in Nightly builds, run with -Z macro-backtrace for more info)
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:8)

```text
error[E0433]: cannot find `semio_framework_dsl_record` in the crate root
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:8:99
  |
8 | ...ned, semio_framework_dsl_record_derive::DslRecord)]
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ could not find `semio_framework_dsl_record` in the list of imported crates
  |
  = note: this error originates in the derive macro `semio_framework_dsl_record_derive::DslRecord` (in Nightly builds, run with -Z macro-backtrace for more info)
help: consider importing this struct
  |
7 +         use semio_framework_value::native_decoding::owned::machine::RecordSpec;
  |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:8)

```text
error[E0433]: cannot find `semio_framework_dsl_record` in the crate root
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🫐️tests-09/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🎯️app-commands/../../../../🧪️tests/🔬️app-app-commands/🦀️.rs:8:99
  |
8 | ...ned, semio_framework_dsl_record_derive::DslRecord)]
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ could not find `semio_framework_dsl_record` in the list of imported crates
  |
  = note: this error originates in the derive macro `semio_framework_dsl_record_derive::DslRecord` (in Nightly builds, run with -Z macro-backtrace for more info)
help: consider importing one of these structs
  |
7 +         use crate::store::TextError;
  |
7 +         use semio_framework::TextError;
  |
7 +         use semio_framework_diagnostic::TextError;
  |
7 +         use semio_os_kernel::TextError;
  |
```
