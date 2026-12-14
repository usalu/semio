# 🩹 First Errors of `semio-framework-native-storage-verification` (tests)

Workspace `Cargo.toml`, revision `tree-20261212T1200`, checked on g1-server at 2026-12-12T16:20:08Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-pack-json-source -p semio-framework-kernel-json -p semio-framework-capacity-growth-client -p semio-framework-capacity-ledger -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-child -p semio-framework-capacity-decision -p semio-framework-capacity-run-request -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-capacity-lanes -p semio-framework-host-capacity-growth-tests -p semio-framework-host-capacity-tests -p semio-framework-capacity-schema -p semio-framework-process-machine-state -p semio-framework-process-metrics -p semio-framework-repo-run-record -p semio-framework-repo-compiler-scheduler -p semio-framework-native-storage-verification -p semio-framework-native-storage-mount-directory -p semio-framework-native-storage-platform-contract -p semio-framework-native-storage-birth`

## Error 1 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/⏱️verification/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:26)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/⏱️verification/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:26:104
   |
26 | ...).keys().collect::<Vec<_>>()), (vec!["mounted-image"], vec!["directory-partition"]));
   |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `(Vec<&String>, Vec<&String>)`, found `(Vec<&str>, Vec<&str>)`
   |
   = note: expected tuple `(Vec<&std::string::String>, Vec<&std::string::String>)`
              found tuple `(Vec<&str>, Vec<&str>)`
```
