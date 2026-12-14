# 🩹 First Errors of `semio-os-kernel-db-artifact-contract` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:32:05Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-db-storage-sqlite -p semio-os-kernel-db-compact -p semio-os-kernel-db-artifact-engine -p semio-os-kernel-db-artifact-history -p semio-os-kernel-db-artifact -p semio-os-kernel-db-artifact-contract -p semio-os-kernel-db-fault-testing -p semio-os-kernel-neural-engine-budgeted -p semio-os-kernel-neural-engine-registry -p semio-os-kernel-neural-engine -p semio-os-kernel-neural-engine-model -p semio-os-extension -p semio-os-semio -p semio-os-host-space -p semio-framework-artifact-space-collection -p semio-framework-artifact-space-space -p semio-os-space-testing-sqlite-preflight -p semio-os-space-testing-sqlite-oracle -p semio-os-space-testing-sqlite-native-caller -p semio-os-space-sqlite-cells -p semio-os-list-delta -p semio-os-identity -p semio-os-host-codec-abi -p semio-os`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/🧬️contract/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:16)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/🧬️contract/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:16:108
   |
16 | ..., payload: encode_pathmap(&DslValue::Object(object)).await },
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `PagedBytes<9223372036854775807>`, found `Vec<u8>`
   |
   = note: expected struct `PagedBytes<9223372036854775807>`
              found struct `Vec<u8>`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/🧬️contract/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:17)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/🧬️contract/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:17:114
   |
17 | ..., payload: encode_pathmap(&DslValue::Object(vec![])).await },
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `PagedBytes<9223372036854775807>`, found `Vec<u8>`
   |
   = note: expected struct `PagedBytes<9223372036854775807>`
              found struct `Vec<u8>`
```
