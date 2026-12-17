# arev34 resolution of the 42 merge conflicts

Method: per file, diff of the newest lost local copy (`.cache/f/lost/newer-code-20261215*`) against the live (store) file. The `<` side was local, the `>` side the store. Rule: the store wins where it refactored or superseded (the callers were updated); a local-only feature is kept or ported. Helper: `arev34-diff.sh <index>`.

## Import and policy fixes that blocked promotion
| File | Decision | Why |
|---|---|---|
| `🚉️land/🎭️stage-run/🟦️.ts`, `🚉️land/🧭️flow/🟦️.ts`, `🚉️land/🧪️tests/🟦️.ts`, `🧺️fleet-collect/🧪️tests/🟦️.ts` | import `landOverlayBaseV1` from `🚉️land/🏠️overlay-base/🟦️.ts` | the store moved it out of `🚉️land/🟦️.ts` into its own leaf |
| `🚉️land/🧭️flow/🟦️.ts`, `📸️snapshot/🧪️tests/🪞️overlay-direct/🟦️.ts` | import `snapshotRetireBaseV1`/`snapshotOverlayRootV1` from `📸️snapshot/🪨️lane-store/🟦️.ts` | the store moved them into the lane store |
| `🚉️land/🟦️.ts` | dropped the now unused `checkoutShortParentV1` import | follows the move |
| `🌡️host-capacity/🧹️disk-watermark/🔣️.json` | added `admission.censusReuseMilliseconds: 120000` | the store schema and `💽️disk/physical.rs` require it, the store policy lacked it; value from the lost local copy |

## The 42 conflicts
| # | File (shortened) | Decision | Why |
|---|---|---|---|
| 1 | filesystem/🔌️store-gate/🧬️schema/🔣️.json | live | store adds `maximumIdleProbeWorkers`, superset |
| 2 | manifest/🤖️generated/🪪️manifest/🟦️.ts | local | the generated `IconName` list was stale: the live Rust source `🎟️rows-h-t/🦀️.rs` names all 291 icons (live file had 250), the lost copy has exactly those; only that line differs |
| 3 | manifest/🤖️generated/📜️ui-contract/🟦️.ts | live | store adds `presentation` field |
| 4 | native-build/🎟️admission/🏗️artifact/🟦️.ts | local | `acquirePostLinkLeaseV1` is a local feature the store lacks |
| 5 | native-build/🎟️admission/🟦️.ts | live plus 2 local ports | store: first-asks aging (`firstAsksV1`), `timedOut` growth, workspaceRoot wrapper env; ported from local: `postLinkExclusive` option and its heartbeat block, `refuseNativeBuildV1("invalid","admission.unknown-worker-class")` |
| - | admission/🛠️post-link/🧬️schema/🔣️.json | local numbers and `exclusiveFromMegabytes`, store `forecastFamilies` kept | local corpus and Python oracle (Dec 14 20:54) pin 38 MiB per MiB and the measured 6239 MB peak; the store's 24 and 2048 MB budget are the older figures. Store function `postLinkRendererColdBytesV1` stays (its test is oracle based and passes) |
| - | admission/🏔️ceiling/🟦️.ts and 🧬️schema/🔣️.json | local (from `afr15-local-backup`, Dec 14 20:53) | not among the 42 and not in the lost directories, but the local post-link design needs its `postLinkMegabytes` 7800 and `driverMegabytes`; the store copy (6144/2048) predates the measurement. `🏔️ceiling/🦀️.rs` and older fixtures with 6144 are untouched |
| - | admission/🔁️tempfail, admission/🧬️schema | live | store adds the parent-memory tags, local never had them |
| - | admission/🛠️post-link/🧪️tests/🟦️.ts | kept local tests; the 4 lease tests were re-written compactly after a step I reverted, heartbeat test uses a 100 ms bound | file passes, 11 tests |
| 6 | native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts | live | store extracts `verifyChildRowsV1` and adds `sweepOrphanSiblingDirectoriesV1` |
| 7 | .../🧹️cleanup/📥️receiver/🧬️schema/🔣️.json | live | store adds `orphanSweepAgeMilliseconds` |
| 8 | checkout-snapshot/💽️volume/🔣️.json | live | store creates a UDSP image with `hdiutil` (`create`), local used `diskutil` ASIF; live TS, json and schema are one design; the local test stub and its plist answer were adapted to it |
| 9 | checkout-snapshot/💽️volume/🧬️schema/🔣️.json | live | same, schema requires `create` |
| 10 | host-capacity/📏️decision/🟦️.ts | live | one docstring line differs, code identical |
| 11 | host-capacity/🎫️gate/🤝️handover/🟦️.ts | live | store: schedule port (`realHostScheduleV1`), `requireHostGrantV1` |
| 12 | host-capacity/🛡️warden/🪓️memory-safety/🟦️.ts | live | same ample-memory law, plus `speculative` ranking |
| 13 | build/📜️run-record/🟦️.ts | live | store adds `referenced` runs and `runReferencedIdsV1` (used by disk-recovery) |
| 14 | process/🔖️identity/🟨️.mjs | live | store adds exact millisecond `darwinTimevalMillisecondsV1` |
| 15 | image-detach/🧬️schema/🔣️.json | live | store adds busy retry fields |
| 16 | image-detach/🟦️.ts | live | store adds `force` and `isBusyDetachFailureV1` (used by volume) |
| 17 | cargo/📥️request/🧬️schema/🔣️.json | live | store adds a description only |
| 18 | graph-state/🙋️wanted/⏱️backoff/🟦️.ts | live | store adds `reachMegabytes` cap |
| 19 | disk-recovery/🔌️real/🟦️.ts | live | store keeps referenced runs of open tickets and passes `home` |
| 20 | 🚉️land/🟦️.ts | live | `landOverlayBaseV1` moved to its leaf, callers updated |
| 21 | remote-cache/🪦️dropped-keys/🟦️.ts | live | style only |
| 22 | remote-cache/🖥️server/🚨️refusals/🟦️.ts | live | store adds `volume-healing` refusal |
| 23 | remote-execution/🚀️offload/🚦️admission/🟦️.ts | live | store adds decay of the offload overhead |
| 24 | remote-execution/🛰️sidecar/🪜️priority/🟦️.ts | live | store reads priority classes from the shared `🪜️priority` module |
| 25 | 🏛️sealed/🔀️partition/📌️retention/🟦️.ts | live | store makes `readPartitionPinV1` a pure read |
| 26 | 📸️snapshot/🥂️bless/🟦️.ts | live | type import from lane-store |
| 27 | 📸️snapshot/🧊️frozen/🟦️.ts | live | same |
| 28 | 📸️snapshot/🪨️lane-store/🟦️.ts | live | store adds the `home` parameter of `snapshotBaseV1` |
| 29 | 🔬️typecheck/🛂️capacity/🟦️.ts | live | store adds the small-selection lineage and `typecheckSelectionFilesV1` |
| 30 | unit-cache/🛰️fleet/📤️uploader/🟦️.ts | live | store uses the injected clock everywhere |
| 31 | ⚡️caching/.../🪟️policy/🟦️.ts | live | store adds `planSupersededProgressRetirementV1` |
| 32 | 🧼️workspace-cleanup/🏠️local-outputs/🧬️schema/🔣️.json | live | store adds `abandonedOpenIdleMilliseconds` |
| 33 | replica/🧳️change-sets/🚦️gate/🟦️.ts | live | store adds set conditions, disk guard, `unverified` marks |
| 34 | replica/🧳️change-sets/🟦️.ts | live | store adds `ids()` |
| 35 | replica/🥾️entry/🟨️.mjs | live | store boot version 45 with `adopt-store` order |
| 36 | replica/🛬️materialise/🟦️.ts | live | `unverified` and `stampMs` |
| 37 | mesh/🛡️detach/🟨️.mjs | live | bundle of image-detach (15, 16) |
| 38 | mesh/🟨️.mjs | live | store adds unit-cache uploader orphans |
| 39 | mesh/🧬️schema/🔣️.json | live | same |
| 40 | replica/🟦️.ts | live plus local port of the head-vouching | store: set counts, disk guard, `createdBeforeEditsV1`, echo `writeMs`; ported from local: `vouched` in `PathRingV1` (reset on head change, persisted, restored), `sawHeadV1`, `vouchHead` call in `ingest`, 6-argument `ringVerdictV1` call with `reassert` |
| 41 | tiers/🧬️schema/🔣️.json | live plus local `RingCase` | `sawHead` and `reassert` restored in `RingCase` (Rust twin `ring_holds`, fixtures and Python oracle still use them); store `writeMs`/`stampMs` kept |
| 42 | tiers/🟦️.ts | live plus local `ringVerdictV1` | local 6-argument verdict restored (matches Rust, tests, fixtures); store `echoRevertVerdictV1(writeMs)` kept; the shared echo fixtures got `writeMs` and `stampMs` (equal, so verdicts are unchanged for the Rust twin) |

## Callers updated after the store moved symbols (found by scanning every static and dynamic import)
- `snapshotBaseV1`, `snapshotTakeLaneV1`, `snapshotPruneV1`, `snapshotPruneBackingV1`, `snapshotPruneInodesV1`, `snapshotPruneStagesV1`, `snapshotPruneOrphansV1`, `snapshotMachineStateUnindexedV1`, `snapshotRetireBaseV1`, `snapshotOverlayRootV1` and `SnapshotPolicyV1` now come from `📸️snapshot/🪨️lane-store/🟦️.ts` in: `🧹️cache-gc/⌨️command` (a runtime import, not caught by promotion), `🌡️host-capacity/🧹️disk-recovery/🧪️tests`, `📸️snapshot/🧪️tests` (+ `🔒️lane-in-use`, `🏠️host-pressure` x2, `🧹️orphans`, `📋️inventory` x2, `🎯️source`, `🧭️closure`, `⏩️advance`, `🪞️overlay-direct`), `🥀️stale`, `🚪️door`, `🧹️lanes`.
- `landOverlayBaseV1` now comes from `🚉️land/🏠️overlay-base/🟦️.ts` in: `🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🧪️tests`, `💽️volume/🧪️tests`, `📸️snapshot/🔑️unit-key/🧪️tests`, `🧹️lanes`.
- `📸️snapshot/🧹️lanes/🟦️.ts` has no importer any more (the store's `🪨️lane-store` replaces it); left in place, imports fixed.

## Open
- The Rust twin of the echo verdict (`writeMs`, `stampMs`) is not implemented in `🎣️tiers/🦀️.rs`; the store did that in TypeScript and schema only.
- The `.asif` backing names in `🌡️host-capacity/🧹️disk-watermark/🔣️.json` stay `.sparseimage` and `.sparsebundle` (store), but `🧪️tests/🛟️floor` and `💿️image-detach/🧪️tests` still mention `.asif` and `cas.dmg` from the local line.
