# Wasm prerequisite journal refusal and spatial session alias

## A. Native storage journal line 4 refused

- Journal: `.cache/b/n/m/storage-events.jsonl` (Nx store, 255 lines, last written 2026-12-08). Line 4 is a `namespace-created` event from before the sibling-namespace refactor; the current `NativeStorageEvent` schema (`💾️storage/🧬️schema/🔣️.json`) has no such branch. Reproduced read-only with the current projection reader (`📜️journal`): only this journal of the seven under `.cache/b/*/m` is refused.
- Reader: `createNativeStorageJournalProjectionV1` (`💾️storage/📜️journal/🟦️.ts`) behind `readCleanupJournal` (`💾️storage/🟦️.ts`).
- Why the obsolete record stayed: the existing healing (`readHealedCleanupJournalV1`, `🩹️stale`) ran only inside the ordinary `storageCustodyV1` transaction. The three protected observers (`observeNativeStorageJournalV1`, `observeNativeStorageMaintenanceJournalV1`, `observeNativeStorageMaintenanceJournalPresenceV1`) take the same exclusive `native-storage:<identity>` lease but read strictly, so the Nx store initialisation (protected observation) propagated the refusal and nothing ever retired the stale generation; the journal mtime never moved after the helper was introduced.
- Root fix: the three observers now read through `readHealedCleanupJournalV1` under their exclusive lease. A schema-refused, fully read journal retires its nested namespaces (detach, remove) and the journal itself, nothing is converted, and a localized notice `storage.stale-native-journal-retired` (en/de, `📖️texts/🔣️.json`) is said through `sayNativeBuildV1`. Strict reads stay for original allocation custody, accepted cleanup and the shared (non exclusive) readers, because there an allocation exists and a refusal is a real defect. `observeNativeStorageMaintenanceJournalPresenceV1` then reports `absent`; the two existing-journal observers refuse once with `storage.protected-existing-native-journal-is-missing` and the next opener starts fresh.
- Regression test: `💾️storage/🩹️stale/🧪️tests/🟦️.ts` (new test) with JSON cases `observers` in `🩹️stale/🧪️tests/🔣️.json`; the existing JSON corpus plus SQLite oracle tests stay. 6 tests pass.

## B. Spatial session wasm package alias

- Single owner: `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️staged/🟦️.ts` (`readStagedSpatialSessionV1`, `spatialSessionAliasV1`). Schema first: `🧬️schema/📦️store-record.json` (the products-store record the wasm target publishes, `.🧾️store/wasm.json`) next to the existing `🧬️schema/📦️wasm.json` (package declaration). It imports no generated package, so it loads before the package exists, refuses with `spatial-session.<reason>` (en + de text with the repo command to run).
- Consumers: dev CAD vitest config (replaces the env handoff alias), and the aec-building, aec-building-structure and spatial-shape extension configs. `openOwnedSpatialSessionV1` takes the staged package when no holding test owner sets `SEMIO_CAD_SPATIAL_SESSION`; the script owner path stays digest-checked.
- Targets: the three extension `test` targets now `dependsOn` `@semio-tech/s-spatial-kernel-semio-session-rs:wasm` (dev CAD already did) and list the owner in their default inputs.
- Tests: `🌊️session/🧪️tests/📦️staged/🟦️.test.ts` + `🔣️.json` (8 JSON cases, Ajv agreement oracle), routing test `🧭️vitest-routing` updated.

## Verification
Native (bun 1.4.2 / vitest 4.1.12, no cargo, no env handoff):
- dev CAD vitest config: 12 files, 368 tests pass (includes the six in-source suites and the owned-session kernel tests).
- Extension configs spatial-shape, aec-building, aec-building-structure: 3 files, 6 tests pass (2 each).
- Staged-package owner: 3 tests (8 JSON cases, Ajv oracle) pass; stale-journal suite 6 tests pass (observer regression added); vitest-routing 4 pass; publication 5 pass.

`repo test-file` (default Nx tool) for the spatial-shape suite was started but never left the queue: capacity admission waited about 10 minutes behind the concurrent Hub release build and graph plans, then `Planning 1 targets` stayed in the shared graph service for more than 40 minutes (service generation hand-over, 688 wait lines). It was interrupted by me; no managed verdict exists yet, and the stale `.cache/b/n/m` journal is not yet retired (it retires on the first Nx store open after the new implementation is promoted: `SEMIO_REPO_SEAL=promote repo test-file`). Rerun when the host is idle: `repo test-file -- <extension suite>` and the dev CAD files.

## Follow-up: fourth strict reader (nx:storage-planning)

Managed run 20261214T020204246Z-26057-5wxqs5 failed in `nx:storage-planning` with `Native storage journal ... unreadable: ... line 4 refused`. Only `readCleanupJournal` produces "unreadable". Its callers in `💾️storage/🟦️.ts`, after this change:

| Reader | Lease | Now |
|---|---|---|
| `custody.transaction` (via `observeNativeStorageStateV1`) | exclusive | heals (existing) |
| `custody.read` | shared | retries through the transaction (existing) |
| `observeNativeStorageJournalV1`, `...MaintenanceJournalV1`, `...MaintenanceJournalPresenceV1` | exclusive | heal (first fix) |
| `withNativeStorageReadCustodyV1` (the borrowed original-allocation read used by retention snapshots and the borrower, "Native borrowed operation") | shared | NEW: on the unreadable refusal, after its shared lease is released, `healStaleNativeStorageJournalV1` retires the stale generation under the exclusive lease and the read is retried once |
| `withNativeStorageCleanupV1`, `retireNativeStorageChildChargeV1`, `isNativeStoragePersistentDescendantV1`, `readNativeStorageMountedChildV1` | accepted cleanup writer or mapping read of an existing allocation | stay strict on purpose: they run inside held writer custody (a second exclusive request would deadlock) and for an allocation that must have been readable at birth, so a refusal there is a defect, not an obsolete generation |

I could not capture a stack for the failing frame (the run log has none), so which of the shared readers fired is inferred; `withNativeStorageReadCustodyV1` is the only remaining lease-holding reader reachable from borrowed tooling reads. The regression JSON cases `observers` cover the three exclusive observers; the shared-read retry has no fixture because it needs a live reservation (not added).

Stale journal: retired by hand through the stale helper (53 namespaces plus `.cache/b/n/m/storage-events.jsonl`; `manifests`, `nx`, `nx.json`, `tmp` kept).

Managed confirmation: `SEMIO_REPO_SEAL=promote repo test-file -- <spatial-shape suite>` (candidate 635eb711a7e6) was started twice. The first was killed by my own `timeout 500` (exit 130, nothing promoted); the second waited in graph planning behind the shared graph service for over 15 minutes and has no verdict yet.
