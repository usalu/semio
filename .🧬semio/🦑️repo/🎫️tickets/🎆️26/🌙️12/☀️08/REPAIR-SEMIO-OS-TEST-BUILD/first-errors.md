# 🩹 First Errors of `semio-os` (tests)

Workspace `Cargo.toml`, revision `tree-20261227T1200`, checked on g1-m16 at 2026-12-27T22:14:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os -p semio-os-host-workflow -p semio-os-host-media-raster -p semio-os-host-registry -p semio-os-component -p semio-os-host-instance -p semio-os-scale-fixture -p semio-framework-print -p semio-framework-print-tectonic-custody -p semio-framework-print-tests -p semio-framework-course -p semio-framework-course-presence -p semio-framework-course-primitives-tests -p semio-framework-course-tests-runs -p semio-framework-course-tests -p semio-framework-course-tests-support -p semio-framework-course-schema -p semio-framework-server -p semio-framework-server-authority -p semio-framework-server-presence -p semio-framework-server-storage -p semio-framework-server-throttle -p semio-framework-server-policy -p semio-framework-server-contract`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:12)

```text
error[E0063]: missing field `utility_groups` in initializer of `semio_framework::AppDefinition`
  --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:12:24
   |
12 |             apps: vec![AppDefinition {
   |                        ^^^^^^^^^^^^^ missing `utility_groups`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:78)

```text
error[E0063]: missing field `utility_groups` in initializer of `semio_framework::AppDefinition`
  --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:78:24
   |
78 |         let draw_app = AppDefinition {
   |                        ^^^^^^^^^^^^^ missing `utility_groups`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:128)

```text
error[E0063]: missing field `utility_groups` in initializer of `semio_framework::AppDefinition`
   --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:128:24
    |
128 |         let note_app = AppDefinition {
    |                        ^^^^^^^^^^^^^ missing `utility_groups`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🛟️rollback-contributions-and-recovery/🦀️.rs:6)

```text
error[E0063]: missing field `utility_groups` in initializer of `semio_framework::AppDefinition`
 --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🛟️rollback-contributions-and-recovery/🦀️.rs:6:24
  |
6 |         let draw_app = AppDefinition {
  |                        ^^^^^^^^^^^^^ missing `utility_groups`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🧰️host-fixtures/🦀️.rs:6)

```text
error[E0063]: missing field `utility_groups` in initializer of `semio_framework::AppDefinition`
 --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🧰️host-fixtures/🦀️.rs:6:9
  |
6 |         AppDefinition {
  |         ^^^^^^^^^^^^^ missing `utility_groups`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🧩️extension-install-laws/🦀️.rs:43)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🧩️extension-install-laws/🦀️.rs:43:18
    |
 43 |         block_on(store::extension::pack(&manifest, &component, &[])).expect("pack a valid sample .sxt")
    |                  ^^^^^^^^^^^^^^^^^^^^^^                        --- argument #3 of type `&ExtensionPackageEvidence` is missing
    |
note: function defined here
   --> ./🧰️framework/🛍️products/💻️os/🔨️modules/🧩️extension/🦀️.rs:302:14
    |
302 | pub async fn pack(manifest: &ExtensionPackageManifest, component_wasm: &[u8], evidence: &ExtensionPackageEvidence, assets: &[(Strin...
    |              ^^^^
help: provide the argument
    |
 43 |         block_on(store::extension::pack(&manifest, &component, /* &ExtensionPackageEvidence */, &[])).expect("pack a valid sample .sxt")
    |                                                                ++++++++++++++++++++++++++++++++
```

## Error 7 (🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🧩️extension-install-laws/🦀️.rs:89)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/../../🔌️plugin-host/../🧪️tests/🔬️host-unit/🧩️extension-install-laws/🦀️.rs:89:46
    |
 89 | ...es_source = block_on(store::extension::pack(&mismatched_manifest, b"\0asm\x01\x00\x00\x00x", &[])).expect("pack a structurally-v...
    |                         ^^^^^^^^^^^^^^^^^^^^^^                                                  --- argument #3 of type `&ExtensionPackageEvidence` is missing
    |
note: function defined here
   --> ./🧰️framework/🛍️products/💻️os/🔨️modules/🧩️extension/🦀️.rs:302:14
    |
302 | pub async fn pack(manifest: &ExtensionPackageManifest, component_wasm: &[u8], evidence: &ExtensionPackageEvidence, assets: &[(Strin...
    |              ^^^^
help: provide the argument
    |
 89 |         let manifest_bytes_source = block_on(store::extension::pack(&mismatched_manifest, b"\0asm\x01\x00\x00\x00x", /* &ExtensionPackageEvidence */, &[])).expect("pack a structurally-valid but contract-violating .sxt");
    |                                                                                                                      ++++++++++++++++++++++++++++++++
```
