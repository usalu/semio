# 🩹 First Errors of `semio-os-host-workflow` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-08T23:43:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-kernel-neural-engine-model -p semio-os-extension -p semio-os-semio -p semio-os-host-space -p semio-framework-artifact-space-collection -p semio-framework-artifact-space-space -p semio-os-space-testing-sqlite-preflight -p semio-os-space-testing-sqlite-oracle -p semio-os-space-testing-sqlite-native-caller -p semio-os-space-sqlite-cells -p semio-os-list-delta -p semio-os-identity -p semio-os-host-codec-abi -p semio-os -p semio-os-host-workflow -p semio-os-host-media-raster -p semio-os-host-registry -p semio-os-component -p semio-os-host-instance -p semio-os-scale-fixture -p semio-framework-print -p semio-framework-print-tectonic-custody -p semio-framework-print-tests -p semio-framework-course`

## Error 1 (🧰️framework/🛍️products/💻️os/🖥️host/🔀️workflow/📦️packages/🦀️rust/../../../🧪️tests/🔬️workflow-unit/🦀️.rs:32)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🖥️host/🔀️workflow/📦️packages/🦀️rust/../../../🧪️tests/🔬️workflow-unit/🦀️.rs:32:73
   |
32 | ...e: semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected a text native payload"), d...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `NativeSnapshotFailure`, found `ValueError`
   |
help: call `Into::into` on this expression to convert `JsonBorrowError` into `NativeSnapshotFailure`
   |
32 |                 return Err(semio_framework::io_schema::IoError { cause: semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "expected a text native payload").into(), diagnostics: Vec::new() });
   |                                                                                                                                                                                                        +++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🖥️host/🔀️workflow/📦️packages/🦀️rust/../../../🧪️tests/🔬️workflow-unit/🦀️.rs:34)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🖥️host/🔀️workflow/📦️packages/🦀️rust/../../../🧪️tests/🔬️workflow-unit/🦀️.rs:34:120
   |
34 | ...cause: semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string()), diagnost...
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `NativeSnapshotFailure`, found `ValueError`
   |
help: call `Into::into` on this expression to convert `JsonBorrowError` into `NativeSnapshotFailure`
   |
34 |             let value: Value = serde_json::from_str(json).map_err(|error| semio_framework::io_schema::IoError { cause: semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string()).into(), diagnostics: Vec::new() })?;
   |                                                                                                                                                                                                                                        +++++++
```
