# RAT2 result (wave 1213)

## Done

1. Shared statfs reader
   - New dependency-free module `framework/modules/process/free-space/statfs-reader` (node builtins only, schema, fixtures, Python `os.statvfs` oracle test).
   - Used by the storage facade `nativeStatfsSyncV1`, `free-space`, the replica boot entry (installed as `💽️statfs/🟨️.mjs` next to boot.mjs/boot.sh/boot.ps1, `bootVersionV1` 39 -> 40, manifest and `BootChannel` schema require it, channel staging verifies and stages it, gate restore/refresh re-put it) and the mesh sidecar (provisioned next to mesh.mjs).
   - statfs unknown-sites ratchet: kept list shrank 14 -> 13, nothing raised.
2. Publication/funding entanglements
   - `NativeStorageOperationsV1.publication` (per backend; `NativeStoragePublicationOperationsV1`, envelope handle type) implemented by both adapters; registry functions `nativeStoragePublicationV1`, `nativeStoragePublicationReceiptViolationsV1`, `nativeStoragePublicationEnvelopeV1`; neutral `PublicationReceipt` definition in the backends schema; envelope/metadata modules reclassified to directory-partition, `initial` to mounted-image.
   - `publication/observation`, `publication/platform`, `publication/owner`, `funding/replacement/backing` no longer import backend modules. Laws script: found 25, base 25, new 0, gone 0 (was 18 new). Laws fixture needed no change.
   - New test `backends/tests/publication` (closed operations list, receipt core vs Python reading).
   - Stub ports of `publication/observation/tests` updated to the new port names; also renamed its `statfsSync` stub to `nativeStatfsSyncV1` (the observation source was already switched by another lane).
3. mounted-read (strict existing-image read)
   - Platform: `withNativePlatformExistingImageReadV1`, `requireNativePlatformExistingImageReadV1`, `NativeExistingImageReadV1` (no port, shared guard held, journal observed fresh, `recheckJournal` compares journal sha).
   - State: new `state/existing` module (schema-first `🧬️schema/🔣️.json`, fixture, tests): `captureNativePersistentStateExistingBackingContentV1`, `streamNativePersistentStateExistingBackingV1` (optional progress), `requireNativePersistentStateExistingBoundBackingV1`, `withNativePersistentStateExistingDataV1`, `withNativePersistentStateExistingMountedBoundBackingV1`, plus `captureNativePersistentStateTreeContentsV1`; re-exported from `state/🟦️.ts`.

## Verified by

- statfs reader 2, entry 62, boot-channel 11, mesh 25, statfs ratchet 6, statfs contract 4: pass.
- backends laws 7, selection 4, publication 2, funding replacement 10, owner/initial 2, observation 10, fixed 3, read-plan 9: pass.
- mounted-read (real hdiutil, darwin) 2 pass; `state/existing` tests 2 pass (tree digest equals Python oracle).
- Typechecks of backends, owner, platform, observation, backing, envelope, state/existing, stage, platform facade, mounted-read test: 0 errors (earlier pre-existing `.d.mts` drift in other lanes' files only).

## Not done

- No cargo run: entry `🧪️tests/🦀️.rs` manifest edit (4th file key) is uncompiled and unrun.
- Stage test (`state/handoff/stage/tests`) still fails at import: `persistentStateHandoffLayoutV1` is not exported by `state/layout` (another feature, not one of the 8 functions). Transfer imports the same name. Stage/transfer not run green.
- Reservation test not run.
- Detached-backing check uses device comparison of the mount point versus the backing file, not a kernel inventory.
- Nothing promoted/landed; the sealed snapshot does not contain these edits yet.

INSTALL REQUEST (RAT2): see coordination line.
