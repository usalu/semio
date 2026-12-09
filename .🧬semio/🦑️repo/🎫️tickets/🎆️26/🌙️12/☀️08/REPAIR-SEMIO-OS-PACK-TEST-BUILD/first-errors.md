# 🩹 First Errors of `semio-os-pack` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:14:53Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-flow-host -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow -p semio-framework-artifact-flow-flow-snapshot-laws -p semio-framework-artifact-flow-flow-model -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document -p semio-os-flow-component -p semio-os-flow-extensions-laws -p semio-os-flow-extensions -p semio-os-vcs-history-page-stack -p semio-os-vcs -p semio-os-vcs-owned-apply -p semio-os-vcs-entity-identity -p semio-os-vcs-tests -p semio-os-pack-tools -p semio-os-pack -p semio-os-run -p semio-os-store-retirement -p semio-os-store-engine-checkpoint-graph -p semio-os-store-engine-branch -p semio-os-store-engine-live`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🌉️bridge/🌱️original/🧪️.rs:8)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🌉️bridge/🌱️original/🧪️.rs:8:2567
    |
  8 | ...ons_on_this_thread(||encoder.advance(&borrowed,BorrowedWireValue::RECORD,&mut output,g).unwrap());assert_eq!((heap.requested_byt...
    |                                 ------- arguments to this method are incorrect          ^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/📦️packages/🦀️rust/../../🦀️.rs:347:12
    |
347 |     pub fn advance(&mut self, source: &dyn FieldProjectionSource, spec: BorrowedRecordSpec, output: &mut [u8], effect: &mut Retaine...
    |            ^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🌉️bridge/🌱️original/🧪️.rs:8)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🌉️bridge/🌱️original/🧪️.rs:8:3212
    |
  8 | ...n_this_thread(||encoder.close(g).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress.retained_capacit...
    |                            ----- ^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                            |
    |                            arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/📦️packages/🦀️rust/../../🦀️.rs:765:12
    |
765 |     pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<BorrowedProjectedPackProgress, BorrowedProjectedPa...
    |            ^^^^^
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🌉️bridge/🌱️original/⚠️diagnostics/🧪️.rs:6)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🌉️bridge/🌱️original/⚠️diagnostics/🧪️.rs:6:1970
    |
  6 | ..._on_this_thread(||cursor.advance(&source,BorrowedDiagnosticsWireValue::RECORD,&mut output,g).unwrap());assert_eq!((heap.requeste...
    |                             ------- arguments to this method are incorrect                   ^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/📦️packages/🦀️rust/../../🦀️.rs:347:12
    |
347 |     pub fn advance(&mut self, source: &dyn FieldProjectionSource, spec: BorrowedRecordSpec, output: &mut [u8], effect: &mut Retaine...
    |            ^^^^^^^
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🌉️bridge/🌱️original/⚠️diagnostics/🧪️.rs:6)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🌉️bridge/🌱️original/⚠️diagnostics/🧪️.rs:6:2630
    |
  6 | ...on_this_thread(||cursor.close(g).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress.retained_capacit...
    |                            ----- ^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                            |
    |                            arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/📦️packages/🦀️rust/../../🦀️.rs:765:12
    |
765 |     pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<BorrowedProjectedPackProgress, BorrowedProjectedPa...
    |            ^^^^^
```
