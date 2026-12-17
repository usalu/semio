# Handover re-merge of today's fixes (2026-12-14, g1-m06)

Source of truth for the lost copies: newest `.cache/f/lost/<hlc>-*` dir born after 09:50 (`compare-displaced-b.py`, re-run: 99 files, `🗑️generated/compare-b.txt`). About 60 of them have a lost mtime of Dec 14; the rest (lost@ times of Dec 12/13: broker, fleet-fetch, UI, renderer, plugin-app-impl, mesh, xlsx, ...) are stale pre-fleet copies.
Test runner: `repo tools exec --light bun -- test` was broken at the start (sealed trampoline `policy.texts` crash while the tree was half synced) and works again at the end; the tests below ran with the pinned bun binary of the same version (1.4.2) directly, one file at a time. Rust twins are NOT compiled (no cargo).

Decision key: (a) ported, (b) superseded by the fleet / stale, kept live, (c) unclear or recorded only.

## Step 1: launch blocker (`📜️script.ts`)
- The fleet has not delivered `residentGrantMegabytesV1` (the resident-servers module at 06:09 still has the table-driven `rootCommandParentMegabytesV1` / `rootCommandReservationV1`, and `withRootCommandCapacityV1` still has `learnParent`).
- Decision: the live `script.ts` hunk is fleet work awaiting its module (the displaced local one used `rootCommandReservationV1` plus `learnParent`). Implemented the missing export the way the fleet caller uses it: `residentGrantMegabytesV1(args, rows?)` in `🛰️resident-servers/🟦️.ts` returns the authored `parentMegabytes` of the row (the megabytes the root command books for its own process, `undefined` for flat-grant commands). `script.ts` is untouched (live caller kept). Test added to the resident corpus test (equals the Python oracle answer per row). 11 pass.
- Consequence (c): the live caller does not pass `learnParent`, so the learned root peak (`rootCommandReservationV1`) is no longer used on the launch; the authored 2816 MB prior with the elastic minimum is used. If the learned reservation is wanted back, change the caller to `rootCommandReservationV1` and `learnParent: rootCommandLineageV1(args)` (both still exported and tested).

## Launch path

| File | Decision | Notes |
|---|---|---|
| `🛰️resident-servers/🟦️.ts` (+ tests) | (a) new export | see Step 1 |
| `native-build/🎟️admission/🔁️tempfail/🟦️.ts` | (a) union | Live (fleet) had only `failureLineV1` and the typed evidence. Now: fleet evidence kept, plus `ADMISSION_BOUNDS_V1`, `onlyTempfailV1`, `tempfailPauseV1`, `retryWhenTempfailV1` (budget counted from the first tempfail, `began??=now()`), `cargoArtifactBuildFailureLinesV1`, `isArtifactCompilerTempfailV1` (typed evidence on the cause OR tempfail lines), `retryOnTempfailLinesV1`, `retryArtifactCompilerTempfailV1`. New (derived from the contract of the fleet's wasm-build and its test, which import them from this module but no module delivered them): `AdmissionTempfailErrorV1`, `TempfailFactsV1`, `recordFinishedUnitsV1`, `finishedUnitsV1`. Tests: admission tempfail 7 pass, component-pass tempfail 6 pass, wasm-build tempfail 2 pass. |
| `native-build/🟦️.ts` | (a) hunk | `buildCargoArtifacts` wrapped in `retryArtifactCompilerTempfailV1`; fleet's typed evidence/disk-full kept. The older imports and removed evidence functions of the lost copy are stale (b). Module loads. |
| `native-build/🧩️component-pass/🟦️.ts` | (a) 3 hunks, (b) rest | ported: `elideLineV1` in the stderr tail (middle elision), `admitSerially` around `admitPassStorageV1` (lane-image-growth). Kept live: fleet's typed tempfail (`passTempfail`, `cargoAdmissionTempfailEvidenceV1`), versus the lost `ComponentPassFailedErrorV1` design. |
| `native-build/🧯️warden-retry/🟦️.ts` | (a) hunk | `componentPassWardenDiagnosticV1` (used by the live warden-retry test): 12 pass. Live `componentPassTempfailOnlyV1` kept. |
| `native-build/💾️storage/📜️journal/🟦️.ts` | (a) hunks | `maximumPersistentBytes?` on the policy type and `requireNativeStorageDisjointQuotaV1` (imported by live `💾️storage/🟦️.ts` and its test: 4 pass). Fleet's sibling-funding journal lines kept. |
| `native-build/💾️storage/🧹️cleanup/🎛️command/{🟦️,🐚️shell/🟦️,🐚️shell/🧪️tests/🟦️}.ts` | (b)/(c) | The live shell heals into a quarantine itself (fleet design); the lost files carry the earlier `nativeQuarantineDirectoryV1(home)` design of `receiver-quarantine-dec14.md`. Two designs for one root cause; not merged. (c): decide which one stays. |
| `native-build/📥️source/🎟️admission/🟦️.ts`, `🎟️admission/🧬️schema/🔣️.json` | (b) | Lost copies are older (embedded budgets, evidence schemas are newer live). |
| `routing/📥️invocation/🏃️process/🟦️.ts` | (a) hunk, (b) rest | Fleet solved the contained-retry poisoning with its own `track` bypass; `lineageV1` NOT applied (superseded). Added the missing export `captureContainedAttemptV1` (imported by the live `🔒️lease-task`). |
| `…/☣️retry-after-tracked-failure/🟦️.ts` | (a) | Added my two tests (parent/derived/snapshot route, uncontained failure still closes); they pass against the fleet's mechanism too. 14 pass. |
| `plugin/🏗️build/🧩️driver-stages/🟦️.ts` | (a) hunk | `laneStorageGrowPortV1` import, `growStorage` const and `...growStorage` into `runNativeBuildDriverV1` (lane-image-growth). Fleet factory/retry structure kept; the lost `retryComponentPassTempfailV1` placement is (b). Module loads. |
| `driver-stages/📸️plan/🏁️completion/👓️reading/🟦️.ts` | (b) | lost is older than the fleet's factory group completion. |
| `host-capacity/📏️decision/🟦️.ts` | (a) wholesale | every live-only line is the pre-fix form of today's fixes (elastic largest-fit `topUpHostLaneV1`, lane-loan persistent/owners/aging, removal of the `reserved` flag, unreachable head). Tests: lane-loan 1+1, elastic-largest-fit 5, unreachable-head 2, persistent-holder 2, hold-and-wait 17, light-lane 3 all pass. |
| `host-capacity/📏️decision/🛤️light-lane/🦀️.rs` | (a) wholesale | Rust twin of the above (uses `queue::persistent_grant`, present live). NOT compiled. |
| `host-capacity/📏️decision/🦀️.rs` | (a) hunk | `top_up_lane` call; the live schema path (`🗜️runtime`) kept. NOT compiled. |
| `host-capacity/🧪️tests/🛤️light-lane/🧫️fixtures/🔣️.json` | (c) | Live fixture (with `loanAdmits`) is what the live test code reads; the lost one lacks `loanAdmits`. The lost case "heavy requests cannot consume the lane while a small grant runs" is not in the live fixture. Recorded only. |
| `host-capacity/🎫️gate/🦀️.rs`, `🎫️gate/🚪️selection/🦀️.rs` | (b) | gate: pure reorder of a `pub use`. selection: the live monitor/idle release and the `waited` refactor are the fleet's newer form. |
| `host-capacity/🛡️warden/🟦️.ts` | (a) hunk | `unadmittedWardenRootsV1` `waitingLightMegabytes` (root-grant-gating). Fleet's `ownGrant`/growth pids kept (b). "unadmitted" warden test 1 pass, grant-covers-life 7 pass. |
| `…/🛡️warden/🧪️tests/🧫️fixtures/🔣️.json` | (a) | the 8 lost-only `unadmitted` cases appended as JSON (live-only cases kept). |
| `build/🏠️machine-state/🟦️.ts` | (a) hunks | products-scope / dependencies state API (`machineStatePathDeclarationV1`, `machineDependenciesStateDirectoryV1`, `machineStateIdentityKeyV1`, exported `machineResolvedPathV1`, scoped `machineSharedRootV1`) used by live callers; the fleet's `image-not-mounted` bare-directory check kept. 23 + 2 pass. |
| cargo-grant schema (`pack_typst_font_assets` 114 MB) | already live | verified. |
| reset schema `Partition` `"state"` | already live | verified. |
| storage schema `maximumArtifactBytes` minimum 0 | already live | `maximumPersistentBytes` stays minimum 1 (c): the disjoint-quota function and its test require persistent at least 1. |
| `🌎️hub/Cargo.toml`, three sourcing `Cargo.toml` (package, editor, viewer) | (a) | The live sourcing Rust sources use `semio_s_artifact_stdio_semio_kit_member`, but the manifests lacked the dependency: added the workspace entry and swapped the dependency in the three packages. NOT built. Cargo.lock files are cargo output and are regenerated (c). |
| `📜️script.ts` | see Step 1 | |

## Related caching and test files
| File | Decision | Notes |
|---|---|---|
| `⚡️caching/…/native-build/💽️recovery/🟦️.ts` | (a) one line | imports `ADMISSION_BOUNDS_V1`/`retryWhenTempfailV1` from the shared admission tempfail module (the unit-cache `refused-unit` module no longer exports them). Fleet's typed `isComponentPassTempfailV1`, `runContainedArtifactAttemptV1` kept. |
| `…/🧪️tests/💽️recovery/🟦️.ts` | (a) | same import; two budget expectations changed to the budget counted from the first tempfail (one rerun instead of none): 12 pass. |
| `…/🧪️tests/💽️recovery/🔣️.json` | (b) | fleet's typed-evidence fixture kept. |
| `⚡️caching/…/native-build/🟦️.ts` | (b) | live wraps `runContainedArtifactAttemptV1`; the lost older call is stale. Module loads. |
| `plugin/📇️registry/📽️projection/🟦️.ts` | (a) hunks | catalog-refresh-memory: roots passed to `discoverCatalogPackages`, component source registry evaluated once. Constructor field style of the fleet kept. Module loads. |
| `host-capacity/🧹️disk-recovery/🧪️tests/🟦️.ts` | (c) | lost adds two `land-overlays` tests (fseventsd work) whose writer is not in the live disk writers; not ported. |
| `build/🏡️resident/🧬️schema/🔣️.json` | (c) | lost adds `HostBootPhase`, `bootCpuAdvanceMilliseconds`, `bootProgressMilliseconds` and drops a text the fleet added; no today report names it. |
| replica `⚙️engine/🦀️.rs`, `🛬️follow/🦀️.rs`, `🛬️engine-follow/🦀️.rs`, `⚙️engine/🧪️tests/🦀️.rs` | (a) hunks | receive-only guard: `written_after_head` (engine), `Follower` trait method and impl, `older` in `put`, plus the Rust test (fixture already present). The fleet's applied-row `edited_after_rebaseline` kept. NOT compiled: run `repo cargo --store=shared --configuration=prototype -- test -j 1 retired_origin` from `⚙️engine/📦️packages/🦀️rust`. |
| replica `🥾️entry/🟨️.mjs`, `🥾️entry/🧪️tests/🟦️.ts`, `🧷️sidecars/🕸️mesh/🟨️.mjs` | (b) | lost copies are older (boot version 40 versus 42). |

## Rest (not today's documented fixes, kept live)
- (b) stale or fleet-newer, kept live: all `Cargo.lock` (cargo output, 24 files), `Cargo.toml` (root, SUB), xlsx editor/base/tests files, os renderer/ui/infinite/world/PluginRuntime files, `repo-cli replica-verify`, `plugin-app-impl`, `📦️install` fleet-fetch files and schema, pruning budget test, `cargo/native` broker, broker tests and lanes tests, `package-manifest` rs, `🚧️limits` rs, `📇️book`, `🔌️reactor surfaces/native.rs`, `app-window-kits`, `window-kits/table`, `Tree row-alignment`, `ShellHost` effects, `Canvas2dHost` pointer-lane, `handle-turn-drive`, `module-loader`, `wgpu` files.
- (c) not verified hunk by hunk because no report names them: `package-manifest/🦀️.rs` (+56 -17, lost 06:07), `🚧️limits/⌨️command/🦀️.rs`, `plugin-app-impl` (measured admission, lost 02:40), `replica-verify` (lost 06:17), `Tree row-alignment`/UI files (lost 03:26-03:29). Their lost copies come from Dec 14 early hours; a hunk review is still open.

## Verification
- Module loads (`bun -e "await import(...)"`): resident-servers, admission tempfail, native-build, component-pass, driver-stages, projection, caching recovery, machine-state, warden, decision: all ok.
- Tests (one file each): resident-servers 11/0; admission tempfail 7/0; component-pass tempfail 6/0; wasm-build tempfail 2/0; storage persistent-quota 4/0; warden-retry 12/0; retry-after-tracked-failure 14/0; light-lane 3/0; lane-loan 1/0 and 1/0; elastic-largest-fit 5/0; unreachable-head 2/0; persistent-holder 2/0; hold-and-wait 17/0; warden "unadmitted" 1/0; grant-covers-life 7/0; machine-state 23/0 and 2/0; caching recovery 12/0; refused-unit 16/0.
- Known failing, not caused by this merge: `🚪️root-command` "managed artifact producer captures the live resident grant after admission" (`runContainedArtifactAttemptV1 is not defined`: the test hand-builds bindings of the script slice and lacks the fleet function; 16 pass, 1 fail; the same family as `root-command-tests-dec14.md`).
- Typecheck: see the end of this file.

## Open
- Rust edits are uncompiled (`light-lane`, `decision`, replica guard, hub manifests).
- Decide the receiver-quarantine design (fleet versus `nativeQuarantineDirectoryV1`).
- Decide whether the learned root reservation returns to `script.ts`.
- The light-lane fixture case and the disk-recovery overlay tests remain only in the lost copies.
- The unreviewed (c) files above.

## Typecheck (targeted, not the whole repo)
`repo tools exec --light bun -- x tsc -p 🗑️generated/tsconfig-remerge.json` (the root config with `files` = the 17 touched TS modules and tests plus their import closure; log `🗑️generated/remerge-tsc.log`): exit 2, 51 errors, none in the code this merge added or changed:
- `🛰️resident-servers/🧪️tests/🟦️.ts` 171 and 179: `string[]` versus `RootHeavyPhaseV1[]` in the heavy-phase test written earlier today (test typing only, bun passes it).
- `driver-stages/🟦️.ts` 276 and 293: an implicit `any` and `report` is not a key of the options of the capacity call: fleet code against a callee that does not have it yet (not the `growStorage` lines).
- `📜️script.ts` 57: `freshCapabilities` return type of the fleet's caller.
- Everything else is outside the touched files: `erasableSyntaxOnly` (replica `🟦️.ts`, `module-hold`), activation `📸️prepared`, run `handoff` (`withRetained...` export the fleet's retained module does not yet have), unit-cache fleet/uploader, compile-health, remote-execution scheduler/ready, graph-state server, `🚧️limits/🦀️crates`, ui scene lanes.

