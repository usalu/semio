# 🩹 First Errors of `semio-os-store-initialization-runtime` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:21:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-engine -p semio-os-store-engine-derived -p semio-os-store-engine-stage -p semio-os-store-engine-close -p semio-os-store-engine-core -p semio-os-store-engine-bundle -p semio-os-store-envelope -p semio-os-store-config -p semio-os-store-projection -p semio-os-store-one-item -p semio-os-store-one-item-publication -p semio-os-store-initialization-runtime -p semio-os-store-engine-owners -p semio-os-store-initialization-replay -p semio-os-store-presence -p semio-os-presence-native-snapshot -p semio-os-store-mutation-report -p semio-os-store-ledger -p semio-os-store-message-ledger -p semio-os-store-space -p semio-os-store-space-history -p semio-os-store-codec-factory -p semio-os-store-codec-registry -p semio-os-store-owned-schema-decode`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🏃️runtime/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:14)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🏃️runtime/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🦀️.rs:14:250
    |
 14 | ...erve_backing(||index.retire_step(g).unwrap());assert_eq!((allocated,released),(step.progress().retained_capacity_bytes,step.prog...
    |                         ----------- ^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                         |
    |                         arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🏃️runtime/📦️packages/🦀️rust/../../📥️lifted/🏪️store/🦀️.rs:113:12
    |
113 |     pub fn retire_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueEr...
    |            ^^^^^^^^^^^           ---------------------------------------------------------------
```
