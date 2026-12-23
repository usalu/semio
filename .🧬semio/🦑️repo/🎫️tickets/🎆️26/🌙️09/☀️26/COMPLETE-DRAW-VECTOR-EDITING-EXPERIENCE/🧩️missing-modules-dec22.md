# 🧩️ Missing modules and names for the draw playground, 22.12. 18:35

## Failures first

- Update, later run: `keepPendingEditsPersistent` resolves now; 8 names remain, none of them a value import on the React path. The rows about it below describe the earlier state.
- Not all imports resolve: 9 names are still unresolved on this Mac (table below), and 1 file is absent that only a test imports.
- One of the 9 is a value import on the React path: `keepPendingEditsPersistent`. The importer here is outdated: g1-m14 and g1-m20 already import `notePendingEdits`, which the fetched page module exports. Until that file syncs, the backbone worker does not load.
- Nothing was run in a browser; this is a static check (`check-imports.cjs`, TypeScript parser, all re-export hops, package `exports` maps). Run it once more right before the first browser start.
- Peers hold newer files that this Mac has not received (g1-m14 since about 15:08 for the dock shell entries). That looks like stuck publishing on that machine, not checked further.

## Fetched (read only, sha256 checked, nothing overwritten)

| File (under `🧰️framework/🛍️products/💻️os/🔨️modules`) | From |
| --- | --- |
| `📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔍️view-fit/🟦️.ts` | g1-m20, g1-server or g1-m08 (`fetch-missing.py`) |
| `🏪️store/👷️worker/📮️hub-outbox/📄️page/🟦️.ts` | g1-m18, the only one of 18 asked that has it |
| `📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📬️artifact-opening/⚖️merge-notice/🟦️.ts` | g1-m18, the only one |

## Not missing after all

- `🔮️oracles/👥️presence-scope/🟦️.ts`: a string inside an assertion of the directory oracle, not an import.
- `hubDeviceInstanceIdV1`: defined in `🧰️framework/🔨️modules/📇️directory/🔐️sign-in/🟦️.ts` line 289. The file holds NUL bytes, so `grep` without `-a` treats it as binary.
- Effect names of pixels compositing: both barrels list them now (fixed by others or the coordinator).

## Fixed here

- `📦️packages/🟦️typescript/🎭️actor/🖼️wire-turn/🟦️.ts` now re-exports `decodeActorSurfaceViewReceipt` (value import; the same line exists on g1-m05).

## Unresolved

| Name | Kind | State |
| --- | --- | --- |
| `keepPendingEditsPersistent` | value | importer outdated here, see above |
| `DockSkeleton`, `DockTab` (`framework/shell`) | type, erased | g1-m14's shell entry has them |
| `PersistedAnchor` (`@semio-tech/framework`) | type, erased | g1-m14's root entry has it |
| `DockState` (`@semio-tech/ui-react`) | type, erased | no definition found; g1-m14's importer no longer asks for it |
| `SpawnedWorkspaceStoreV1` | type, erased | defined in `🪟️spawned-program/🗂️workspace`, not re-exported; g1-m14 has a newer `spawned-program` without it either |
| `CapabilityText` | type, erased | listed by the SDK shell entry, no definition found |
| `cancelIsolatedJobByLedgerKey`, `requestPageCanvasOriginalDecode` | value | wgpu target only, not loaded by the React playground; no definition found, same on g1-m14 and g1-m20 |

The files with a newer peer version were left alone so that the sync does not get conflicting edits.
