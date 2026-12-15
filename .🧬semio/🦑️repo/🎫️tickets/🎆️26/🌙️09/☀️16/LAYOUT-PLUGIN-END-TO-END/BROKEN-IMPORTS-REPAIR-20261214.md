# Broken Relative Imports Repair 2026-12-14

Scanner: `broken-relative-imports.ts` (bun + TypeScript compiler API; `TRIAGE=1` adds lost-copy and elsewhere lookup). Merge helper: `merge-missing-declarations.ts` (appends only the missing declarations plus absent helpers; re-reads the current file right before writing).

## Scan results

- First scan: 85 broken value import occurrences, 389 type-only, 62 unresolved non-TS specifiers (css/glob/asset queries, ignored).
- 29 occurrences were false positives: targets doing `export * from "@semio-tech/..."` (package re-exports the scanner cannot follow). The scanner now treats a non-relative `export *` as opaque.
- Last scan: 55 broken value occurrences (41 unique symbols), none with a lost copy and none of them a deletion (see below).

## Fixes (merged into the current file, never overwritten)

| File | Symbol(s) | Source |
| --- | --- | --- |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts` | `componentCapacityDecisionV1`, `nativeBuildCompletedCompilationsV1` | lost `1797247170232-000000-g1-m15` (fixes `repo ./📜️script.ts dev playground layout react prototype`) |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts` | `reapOrphanGrantFilesV1` | lost `1797050112126-000000-g1-server` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts` | `compilerTemporaryOwnerV1` (+ `mkdtempSync` import) | lost `1797267928515-000000-g1-server` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts` | `nxAuthorizerCapturedStructureV1`, `capturedStructures` | lost `1797049995811-000000-g1-server` |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts` | `cargoSourceLinesV1`, `CargoSourceLinesObservationV1`, `fingerprint`, `canonical`, `observations`, `Entry` (+ `createHash` import) | lost `1797246173560-000000-g1-server` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️surface-switch/📄️document/🟦️.ts` | `transferDocumentSurfaceV1`, `DocumentSurfaceTransferV1` | `git show HEAD:<path>` (no lost copy; current file was older than its importer) |

## Partial repairs

- `nxAuthorizerCapturedStructureV1`: the `capturedStructures` WeakMap is declared but the current capture code never calls `.set`, so the getter returns `undefined` until the populating code is restored by the owner (lost copy line 365 had it). The self-heal `.mjs` test asserts a structure.
- `cargoSourceLinesV1`: the observation store is declared but the current `actualCargoSourceAdmissionPortV1` no longer calls `clear/stage/record` (the whole line-observation wiring is gone from the current file). `📏️lines/🟦️.ts` and its test still import `clearCargoSourceLinesV1`, `stageCargoSourceLinesV1`, `recordCargoSourceLinesV1`, which are not exported anywhere; restoring that feature is a design decision for its owner.

## Not fixed (not deletions)

No lost copy and no export elsewhere in the repo or in HEAD; the importers are newer (2026-12-13/14) than the targets, i.e. importer-ahead or test-first work in progress. Includes: `withPeerWrittenArtifactRelativeDirectoryV1`, `bindLayoutDrawingCodec`, `LAYOUT_BACKGROUND_DRAWING`, `machineStateIdentityKeyV1`, `machineResolvedPathV1` (private in HEAD, imported by a test), `host*V1` capacity views, `settleGraphPlanDecisionV1`, `postLinkRendererColdBytesV1`, `requireNativeStorageDisjointQuotaV1`, `laneGrowMinimumFreeBytesV1`, `laneStorageGrowPortV1`, the retained-component-claim family, `runSourceWgpuCargoSelectionV1`, `resolveVitePackageV1`, `pathLeadsToRoots`, `allowServeProductionV1`, `requireServeInstanceProjectedPathsV1`, `publishWindowBodiesV1`, `windowUiHeadsV1`, `canvas2dGumballGhost`, `createUiIntakeSliceV1`, `PLUGIN_UI_INTAKE_SLICE_MS`, `hostCancellationAdmissions`, `wgpuCancellationAdmissions`, `resolveHeldV1`, `parseEn1998TankShell*`, `parseType5Evidence`, `architectProgramSnapshotGuardReject` (private in HEAD), `openCommandRow`, `EditableSvgTextPathCursor`, `stage/record/clearCargoSourceLinesV1`.

Full current list: run `bun broken-relative-imports.ts`.
