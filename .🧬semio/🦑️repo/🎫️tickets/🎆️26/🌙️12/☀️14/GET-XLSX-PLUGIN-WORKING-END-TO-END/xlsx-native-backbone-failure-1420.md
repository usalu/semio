# Native XLSX clipboard run stopped in Store backbone

Managed run `20261229T135623137Z-70046-vt23li` captured `cf93736e47ba` with the repaired causal helper and the current clipboard source. The base unit target failed upstream while building the OS Store backbone. The integration target had no result. There were zero executed clipboard cases. The related live dependency API and constant ownership need to be reconciled before the next release capture. The managed site request was stopped while it was waiting on the dependency-bindings lease and had yet to capture source.

```text
error[E0432]: unresolved import `semio_os_spr::OriginalWireSourceIdentity`
 --> /Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/📦️packages/🦀️rust/../../replay-large-source.rs:3:57
  |
3 | use semio_os_spr::{CausalPayload,RetainedWireByteSource,OriginalWireSourceIdentity};
  |                                                         ^^^^^^^^^^^^^^^^^^^^^^^^^^ no `OriginalWireSourceIdentity` in the root

error[E0432]: unresolved import `semio_os_spr::OriginalWireSourceIdentity`

error[E0432]: unresolved import `semio_os_spr::OriginalWireSourceIdentity`
 --> /Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/📦️packages/🦀️rust/../../replay-source.rs:4:43
  |
4 | use semio_os_spr::{RetainedWireByteSource,OriginalWireSourceIdentity};
  |                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^ no `OriginalWireSourceIdentity` in the root

error[E0432]: unresolved import `semio_os_spr::OriginalWireSourceIdentity`

error[E0432]: unresolved import `semio_os_spr::OriginalWireSourceIdentity`
 --> /Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/📦️packages/🦀️rust/../../replay-ordinary.rs:3:126
  |
3 | ...::RetainedCausalBatchReceiver,OriginalWireSourceIdentity};
  |                                  ^^^^^^^^^^^^^^^^^^^^^^^^^^ no `OriginalWireSourceIdentity` in the root

error[E0425]: cannot find value `BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES` in this scope

error[E0425]: cannot find value `BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES` in this scope
   --> /Users/ueli/.l/3f08/s/repo/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/📦️packages/🦀️rust/../../📥️atomic-inbox.rs:211:13
    |
211 |     if size>BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES{return Err(invalid())}let prefix=[1,1,0,1,0,8];
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
    |
help: consider importing this constant
test-file: FAILED, 0 passed, 1 failed, 0 SKIPPED (not passed), 1 not run, 1365.8 s
1 of the 2374 files this command used changed on the live tree while it ran (first: 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🔣️policy.json): the result describes the snapshot; run again to check the live tree.
Result is bound to source snapshot sha256:cf93736e47ba (root).
First failure (rustc) in semio-os-store-backbone: error: could not compile `semio-os-store-backbone` (lib) due to 4 previous errors; 42 warnings emitted / Erster Fehler (rustc) in semio-os-store-backbone: error: could not compile `semio-os-store-backbone` (lib) due to 4 previous errors; 42 warnings emitted
```

## Live owner repairs and restart

Independent readback verified that the shared worktree now exports `OriginalWireSourceIdentity` at the SPR root via its existing protocol codec, and that the atomic inbox imports the backbone’s defined `BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES` bound. SPR live SHA-256 `4a9677efd7e7297f9e75793297766cf20bffe8e4fa27c645646d71bff87937d0` differs from the frozen source SHA-256 `9652fc29a06100fc6500474e93f181e902de2c08d924197b7fe0eb94e60810ca`. The current source resolves the four reported name mismatches at source level. I restarted the canonical release as session 79286 and the paired native test as session 53832 after these readbacks. Both still need runtime results.
