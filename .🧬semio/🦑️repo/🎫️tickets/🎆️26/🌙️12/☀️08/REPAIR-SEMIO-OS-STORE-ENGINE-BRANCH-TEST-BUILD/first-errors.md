# 🩹 First Errors of `semio-os-store-engine-branch` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:14:53Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-flow-host -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow -p semio-framework-artifact-flow-flow-snapshot-laws -p semio-framework-artifact-flow-flow-model -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document -p semio-os-flow-component -p semio-os-flow-extensions-laws -p semio-os-flow-extensions -p semio-os-vcs-history-page-stack -p semio-os-vcs -p semio-os-vcs-owned-apply -p semio-os-vcs-entity-identity -p semio-os-vcs-tests -p semio-os-pack-tools -p semio-os-pack -p semio-os-run -p semio-os-store-retirement -p semio-os-store-engine-checkpoint-graph -p semio-os-store-engine-branch -p semio-os-store-engine-live`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🌿️branch/📦️packages/🦀️rust/../../📜️transitions/ids-tests.rs:5)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🌿️branch/📦️packages/🦀️rust/../../📜️transitions/ids-tests.rs:5:1760
   |
 5 | ...n_this_thread(||owner.close_step(g).unwrap().progress());assert_eq!((h.requested_bytes,h.released_bytes),(p.retained_capacity_byt...
   |                          ---------- ^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                          |
   |                          arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🌿️branch/📦️packages/🦀️rust/../../📜️transitions/ids.rs:24:9
   |
24 |  pub fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{...
   |         ^^^^^^^^^^           ---------------------------------------------------------------
```
