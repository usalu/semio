# Component storage-floor diagnosis — g1-m22-280

The existing floor refusal retained only the confirmed byte count and an optional lane device. It could not state which target mount was constrained, and an undefined lane was not a statement that no mount was constrained. The live source now carries the exact confirming mount sample as diagnostic evidence, with no new retry authorization, reserve reduction, placement change or partition mutation. This source is outside the coordinator's already frozen component cut.

## Why attribution and preservation can be absent

`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts:1079–1087` takes the minimum across actual compiler write mounts and, on macOS, the host. Previously its runtime watchdog confirmed only a scalar and later attempted optional lane attribution in a try/catch that silently discarded observation errors. The stage watchdog likewise emitted a reserve refusal without mount evidence.

`💾️storage-gate/🟦️.ts` requires a distinct lane, no active staging, no replay effects, a healthy host and no other deficient write mount before assigning a runtime lane. A fresh generation or started release effects can therefore intentionally keep `laneDevice` undefined even with one deficient lane. Furthermore the live caller does not supply the helper's optional `hostDevice`: if lane and backing-root devices are the same, they fail the current independence condition even when the host parent is a different healthy device. The incident log did not preserve the stage/effects state or the individual confirming mount measurements; the later 2104 MiB compiler-image and 27481 MiB host samples cannot prove the exact mount at the earlier 2046 MiB refusal.

`retryNativeBuildLaneStorageV1` can retry a matching owned lane after settlement and successful recovery. Its alternate provisional-backing path requires an observation, matching live lane, `verifyProvisional`, successful recovery or bounded wait, and re-verification. The live component watchdog supplies no provisional observation and the plugin driver supplies neither verification nor wait callbacks. The lane recovery implementation checks/evicts eligible idle same-filesystem lanes and remeasures; it is not evidence that the underlying fixed compiler image can safely grow. This change does not invent a proof or enable that retry. Fresh generation cleanup in the component owner can retire temporary build/target paths, so the failing mount cannot be reconstructed from a later sample.

## Change

The storage gate now has a closed `FloorDiagnostic` schema and a confirming-sample helper. It records compiler versus stage scope; the confirmed bytes and reserve; actual lane path/device and backing device; host path/device and free bytes when separately measured; resolved existing write-mount paths, devices and free bytes; and stage/replay state. Devices shared with the backing use the same backing correction as the pre-existing floor calculation. The helper is called inside the actual confirming read, avoiding misleading post-failure reconstruction. Optional lane or host device observation failure becomes `null`; mandatory write-mount measurement failures retain the existing failure path. The human-visible typed ENOSPC message and `diagnostic` field carry these facts.

The runtime caller still performs its existing separate conservative lane attribution after confirmation; `attributedLane` in the diagnostic reflects that later authorization observation, while the other fields describe the confirming sample. The stage path never assigns a lane. No provisional proof is constructed and no recovery semantics changed.

## Verification

- Test-first red `20261229T180117004Z-81989-0ryttf` and `20261229T180225514Z-84771-ahzi2v`: missing diagnostic and measurement helpers respectively.
- Final focused test `20261229T180407754Z-88516-70ny9x`: 3 passed / 63 assertions. Language-neutral JSON vectors and the authored schema are checked by Ajv and a SQLite attribution/minimum oracle. Cases cover same-device lane, stage/replay effects, independent lane, multiple deficient mounts, host pressure, nearest existing ancestor, backing correction, and both actual component source call sites through extracted live source.
- Existing storage-gate suite `20261229T180328701Z-87066-dskltn`: 28 passed / 2 failed / 1047 assertions. The two failures are existing source-law expectations for absent plugin-driver declarations `verifyProvisional` and `waitProvisional`; they were absent before these diagnostic edits. This identifies an unresolved integration rather than establishing a safe retry.
- No compiler, actual Flow rebuild, affected mounted storage, Windows run, or full TypeScript typecheck was performed. The accepted blocker remains open until actual owner recovery is established and a new exact-cut run validates it.

## Source receipt

Paths relative to `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass` and SHA-256:

- `🟦️.ts`: `b50e7eff85d16533dd2aa20132e13b6df93282b6bf21c2dea598861a08b3d92c`
- `💾️storage-gate/🟦️.ts`: `2c672870bd9439cbd92473203f093d543230792c8901a40b2d341336ad22a2e0`
- `💾️storage-gate/🧬️schema/🔣️.json`: `90a375dc75b13640ddf2164559d61dc42afc5dad8dca603175e5d033e282f3c8`
- `💾️storage-gate/🧪️tests/floor-diagnostic.test.ts`: `18e4bcb4366c4d7cbebc184cce8bc96a92b46852e7985dbbf00d3c56e93c9065`
- `💾️storage-gate/🧪️tests/🧫️fixtures/floor-diagnostic.json`: `ab62b2f871d9991319cb0c06bdf351561adfc83931aac3c3ae9efddbe44c70c5`
