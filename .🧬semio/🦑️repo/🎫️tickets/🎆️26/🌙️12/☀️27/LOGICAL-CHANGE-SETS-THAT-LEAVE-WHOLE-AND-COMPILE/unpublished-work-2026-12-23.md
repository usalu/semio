# Unpublished work of 23 December on five machines: what is it worth?

Judged on 28 December 2026. Read only: nothing merged, nothing run or built, no machine asked.

**How to read "finished".** It means: the new code, its schema, tests and texts are there, the paths they name resolve (in the saved set or on live), and their names are not on live. Nothing was compiled or tested. So "finished" never means "green".

**How each row was judged** (column "How"):
- **scan**: a script read every saved file of the area, collected the defined names and test titles, and searched live for them (all text files up to 2 MB under `🧰️framework`, `✏️s`, `🌎️hub`, `🎓️teaching` and a few small folders, without tickets). It also resolved the paths the files import or mount. I did not read the files myself.
- **head / samples**: scan, and I also read the beginning or some lines of a few files.
- **table**: no code found; judged from the line counts only.

"N of D names not on live" counts defined names (also local ones and JSON keys). A missing name can also be a renamed one.

## Totals

| Machine | `nowhere` | `nowhere-new` | Both | of these ticket files | Lines live lacks (without tickets) |
|---|---:|---:|---:|---:|---:|
| g1-m03 | 3,198 | 3,333 | 6,531 | 1,723 | 136,053 |
| g1-m05 | 1,949 | 1,264 | 3,213 | 1,144 | 64,646 |
| g1-m13 | 1,071 | 688 | 1,759 | 466 | 53,767 |
| g1-m06 | 647 | 569 | 1,216 | 174 | 49,216 |
| g1-m04 | 254 | 264 | 518 | 220 | 5,598 |
| **All** | **7,119** | **6,118** | **13,237** | **3,727** | **309,280** |

## The three most valuable pieces

1. **g1-m13: machine-specific tools in the process plugin, with the animated 3D rig.** About 530 files in `✏️s/🔌️plugins/🏭️process` (225 new, about 37,700 lines live lacks) and `🖱️ui/🎬️scene/🦾️rig`.
   - Why: a whole domain feature (tools, machine settings, workshop jobs, tool joints per material, machine motion) with oracles and fixtures. Live has none of `requiredCureSeconds`, `kerfSide`, `tool-joints`, `World3dRigPose`, and no rig file. The ticket `SIMULATE-MACHINE-SPECIFIC-TOOLING-AND-OPERATIONS` is still open.
   - Taking over needs: merge by hand (live has about 8,500 lines in the area the save lacks); the rig's two scene lanes into scene files live has changed; 2 unresolved paths in the artifacts and 2 in the area tests; new `Cargo.lock` and schema index; then compile and test both languages.
2. **g1-m05: the shell keeps the person's work when something goes wrong.** Session log for editors without a document, restart of a lost instance, save retry, warning before the archive limit, input backlog, with their plugin-side fixes.
   - Why: protects user work. Live has only a document actor recovery and `saveFailureTextV1`; no `SESSION_LOG_FORMAT_V1`, no archive capacity, no save retry.
   - Taking over needs: a careful merge into `ShellHost` and `PluginRuntime` (live has about 6,000 lines in the renderer area the save lacks); settle the overlap with live's document actor recovery; compile and test.
3. **g1-m03: the Rust port of the repo program.** New crates and native twins (outcome, commands, graph producer, cache GC, preflight, holder census, mount table, returns gate and many more). g1-m03 has 1,651 new files outside tickets, most of them in this work.
   - Why: the largest body of work on any machine by lines (g1-m03: 136,000 lines live lacks, not all of them the port), and the direction of the ticket `REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST`.
   - Taking over needs: the earlier plan `wave-g1-m03-layers-2026-12-23.md` (six layers by dependency; ticket `SATURATE-WORK-FLEET-…`); many compile rounds (the web/tui stage was never compiled); `Cargo.lock` and workspace members; missing fixtures; the author's answer on files changed after 23 December 14:00. It is the most expensive of the three and the least proven.

Runner-up: g1-m06 content-addressed media up to 200 MB (`🏪️store/📦️blob/🎞️media`): source complete, only two tests missing, but its renderer wiring names three modules that were not found.

## The memory gate (g1-m03, `host-capacity`)

**Size.** 321 files, 85 new, 7,483 lines live lacks, all changed on 23 December. Two trees: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity` (gate, decision, warden, cargo grant; TypeScript and Rust) and `📚️library/🏗️build/🌡️host-capacity` (command, status, disk watermark and recovery).

**Format number.** Saved: grant format **11**, oldest 10. Live: **10**, oldest 9. Live has no equal or higher number. The schema differs in 86 keys only in the save, 12 only on live, 80 changed. The tickets `FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/ledger-format-number.md` and the coordinator day log record: the sealed tools of g1-m03 still write rows of 11, live refuses them, the machine has been locked since 27 December 12:43; the next number must be 12, never 11. This folder holds the text with 11 (23 December 20:49). I did not compare it with the sealed tools on g1-m03.

**What it does that live does not** (names searched on live, not found):
- Messages that say what is spare or short and name the memory pressure (normal, raised, critical), real singular and plural forms, durations formatted with their unit, clearer "older / newer repo version" sentences.
- A message for a kernel with no readable memory counter, and for a refused (linked) capacity folder.
- A clock for requests that can never fit (`reachableHoldMilliseconds`, `HostUnreachableClockV1`) and a release time for adopted idle grants (`adoptedAfterMilliseconds`).
- Cargo pricing from the package closure for packages never measured (`cargoColdEstimatesV1`, peak sources, line counts).
- Learning from runs that were stopped or failed at a limit (`hostAtLeastPeakV1`, `estimates-learned.json`).
- Disk watermark: states "futile" and "held", warnings before a disk image runs out of room (`diskImageRoomVerdictV1`), cheap directory counts, collection of fallback builds (`claimFallbackBuildV1`).
- A reader manifest that says which format the writer may stamp (`readerManifestV1`).
- Status output written line by line in the native command (`LineSink`).

**Already on live in some form:** the service-held refusal (`serviceHeldMilliseconds`, `memoryHeldByServices`), peak hints, offload flags, a native fallback build.

**Superseded:** the proven boot identity (`identityProven`, `provenAcrossBootsV1`). Live solves the same with `startSeen` and `BootAnchor`. The record of 24 December says: live's design stays.

**Core files** (saved lines live lacks): `⌨️command/🏃️run/🦀️.rs` (352), `🛡️warden/🔁️loop/🟦️.ts` (156), `🦀️cargo-grant/📈️peaks/🦀️.rs` (154), `🧬️schema/🔣️.json` (150), `⌨️command/📋️status/📥️sections/🦀️.rs` (123), `🦀️cargo-grant/🟦️.ts` (114), `🧹️disk-watermark/🎛️controller/🟦️.ts` (113) and `🔌️real/🟦️.ts` (106), `🎫️gate/🟦️.ts` (95), `📏️decision/🟦️.ts` (76), `🎫️gate/🚪️selection/🦀️.rs` (76), `⌨️command/📖️texts/🔣️.json` (331, new).

**Complete?** As a snapshot it looks whole: 212 of the files are in test folders, schema and both languages move together, and only 3 named paths do not resolve (1 is in the content store, 2 were not found: `custody-drift.json`, `🔁️current-decision/helper.ts`). 92 test titles are not on live; some may only be reworded. It is **half as a change to take over**: an earlier merge of 23 December (`~/.local/share/semio/g1m03-layer1-merge`) left 10 host-capacity files out as "changed since 14:00, ask the author" and 8 as "not copied yet", and it was never landed as a buildable whole.

**What clashes with live's present text.** Live moved on (about 2,200 lines the save lacks; in 26 files live defines things the save does not have):
- `🎫️gate/📖️status`: live has `liftPreviousFormatGrantV1`, `hostGrantPidReusedV1`, `hostGrantBootFactsV1`.
- `🦀️cargo-grant`: live prices unmeasured work by workspace and unit kind (`cargoUnitlessPeakV1`, `UnitKind`); the save prices by package closure. One of the two must win.
- `📏️decision`, `🎫️gate`: `levelledHostMegabytesV1`; `⌨️command/🏃️run`: `write_unreachable_refusal`; disk recovery: `casRecoveryCollectionV1`.
- Live has newer modules next to these (memory peaks, ladder, lanes, liveness and more).

**Judgement:** half. Take single ideas (messages, unreachable clock, image room warnings, fallback build collection, learning from failed runs) onto live's design. Do not copy the files over, and do not take the number 11.

## Areas per machine

## g1-m03

| Area | Files | New | Lines live lacks | Judgement | Evidence | How |
|---|---:|---:|---:|---|---|---|
| build/🕸️graph | 263 | 108 | 9429 | finished | native graph producer, 108 new files; 2 fixture paths missing; 273 of 6830 names not on live | scan |
| repo/🤝️shared-worktree/🔁️replica | 297 | 75 | 9127 | old state | live has 4,644 lines the save lacks; unsaved extras are native fault tests and holder census (that part belongs to the census area); missing paths are strings inside tests; 388 of 8207 names not on live | scan |
| repo/📚️library/⚡️caching | 377 | 134 | 8115 | half | mixed; DependencyPublication*, CompilerLaunchPlanV1 not on live; 9 referenced paths not found; 245 of 8048 names not on live | scan |
| build/🔧️tools/🐙️semio | 70 | 52 | 6805 | finished | semio build engine in Rust (scheduler, remote source, channels); 52 new files; 181 of 1395 names not on live | scan |
| repo/⌨️cli/🧭️repo-cli | 123 | 44 | 5480 | finished | native Rust twin; crate/test names not on live; storeStale, runtime adoption tests; 151 of 2359 names not on live | scan |
| build/🚢️fleet-status | 141 | 60 | 4807 | half | HostInventoryV1, aiAccounts not on live; 2 fixtures missing, one file was left to the status bar; 173 of 3147 names not on live | scan |
| build/🩺️preflight | 70 | 55 | 3682 | finished | native Rust twin; crate/test names not on live (43 files of this folder are on live in TypeScript; no native command); 121 of 751 names not on live | scan |
| build/📸️snapshot | 95 | 54 | 3552 | finished | native snapshot/journal (journalComplete, laneCurrent absent); 1 referenced file missing; 68 of 1336 names not on live | scan |
| build/🧹️cache-gc | 113 | 67 | 3499 | finished | removal door, worker eligibility, CacheShortPlacesV1, PressureRemovalV1 absent on live; 131 of 1356 names not on live | scan |
| repo/📚️library/🏃️process | 105 | 30 | 3234 | old state | mostly Rust broker tests; no test title missing; 3 test files referenced but in the content store; 126 of 3212 names not on live | scan |
| build/🗂️queries | 39 | 32 | 2995 | half | native Rust twin; crate/test names not on live; 3 fixtures not found; 88 of 822 names not on live | scan |
| build/🌐️remote-cache | 94 | 38 | 2964 | finished | native Rust twin; crate/test names not on live (signature, fault tests); 100 of 1893 names not on live | scan |
| 🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog | 11 | 2 | 2802 | finished | house layout rules (DAYLIGHT_SHARE, CIRCULATION_SHARE, furnishingRules not on live); street-court-house differs both ways (live has 2,248 lines more); 56 of 687 names not on live | scan |
| build/🌐️remote-execution | 134 | 23 | 2473 | half | fleet roster and queue types absent; 30 referenced paths not found, mostly test fixtures; live has 1,789 lines the save lacks; 47 of 3773 names not on live | scan |
| fw/🏃️process/📦️artifacts/🏗️native-build | 189 | 24 | 2183 | old state | live has 1,148 lines more; few names missing (packageFolder, CopyUnitV1); 5 fixtures not found; 76 of 5094 names not on live | scan |
| repo/📚️library/🎛️commands | 140 | 30 | 2165 | finished | native commit/provisioning commands; McpProvisioningV1 absent; 33 of 2452 names not on live | scan |
| fw/🏃️process/🏗️build/📸️checkout-snapshot | 69 | 39 | 2082 | finished | stamps, build root, private key; CheckoutBuildRootCountsV1 absent; 83 of 915 names not on live | scan |
| build/⌨️command | 55 | 19 | 2023 | old state | few names missing; mostly small changes in files live developed; 65 of 1190 names not on live | scan |
| build/💥️broken | 28 | 24 | 1493 | finished | native twin of the live TypeScript sweep; 24 of 334 names not on live | scan |
| build/🏥️compile-health | 34 | 29 | 1361 | finished | native twin with parity tests; 12 of 314 names not on live | scan |
| build/🏛️sealed | 66 | 21 | 1356 | old state | live has 485 lines more; ApplyingLockV1 not on live (check before dropping); 44 of 1442 names not on live | scan |
| build/🔬️test-file | 51 | 13 | 1338 | finished | native test-file planner; 6 shared paths named in tests not found; 35 of 1101 names not on live | scan |
| build/⚖️cache-gc-decision | 7 | 7 | 1160 | finished | new native crate, referenced by 🔭️cache-gc-reader; folder absent on live; 19 of 125 names not on live | scan |
| repo/⌨️cli/📇️commands | 14 | 14 | 1132 | finished | shared command list, 14 new files; folder absent on live; 41 of 131 names not on live | scan |
| repo/⌨️cli/🚥️outcome | 11 | 11 | 1082 | finished | exit codes and sentences, referenced by 129 saved files; folder absent on live; 37 of 159 names not on live | scan |
| repo/🖥️server/🎛️coordinator | 43 | 15 | 1029 | finished | native coordinator with tests; test names absent; 39 of 582 names not on live | scan |
| repo/💻️client/🛠️developer-tools | 15 | 11 | 999 | finished | native developer tools; 11 new files; 23 of 217 names not on live | scan |
| repo/🤝️shared-worktree/🌿️git | 28 | 14 | 967 | old state | live has 2,125 lines more; some test names differ; 35 of 425 names not on live | scan |
| build/🔭️cache-gc-reader | 6 | 6 | 951 | finished | new crate, 6 files, depends on the two cache-gc crates above; 26 of 167 names not on live | scan |
| build/🏡️resident | 70 | 8 | 949 | old state | live developed further; 3 fixtures not found; 23 of 1288 names not on live | scan |
| 🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures | 1 | 1 | 947 | finished | fixture of the house layout; 1 of 20 names not on live | scan |
| repo/📚️library/🔍️discovery | 57 | 9 | 908 | old state | 3 names of 1,404 missing; 3 of 1404 names not on live | scan |
| repo/📚️library/🗄️stdio-ledger | 6 | 2 | 903 | old state | 2 names of 224 missing; 2 of 224 names not on live | scan |
| repo/💻️client/🔌️mcp | 43 | 13 | 833 | old state | mostly on live; a few release checks (releaseAuthoredPlan…) not on live; 25 of 1093 names not on live | scan |
| fw/🏃️process/🔎️holder-census | 8 | 8 | 818 | finished | new module (who holds a file), used by 49 saved files; absent on live; 44 of 135 names not on live | scan |
| build/🩺️doctor | 29 | 8 | 798 | old state | 6 names of 894 missing; 6 of 894 names not on live | scan |
| build/🏷️claims | 19 | 14 | 742 | finished | native claims, "unconfirmed" in both languages; titles absent; 23 of 183 names not on live | scan |
| build/🚀️bootstrap | 31 | 15 | 716 | half | parser preparation and install capacity absent on live; 1 referenced source missing; 19 of 355 names not on live | scan |
| build/🧰️tool-setup | 28 | 12 | 711 | finished | native tool report; test names absent; 28 of 608 names not on live | scan |
| repo/📜️statutes/📏️rules | 4 | 4 | 603 | half | 4 new Rust rules; no saved file refers to them; 12 of 83 names not on live | scan |
| repo/🤝️shared-worktree/↩️returns | 10 | 10 | 580 | finished | new returns gate, referenced by the commit command; absent on live; 9 of 82 names not on live | scan |
| repo/🤝️shared-worktree/🚶️walk | 9 | 9 | 514 | finished | new walker crate; absent on live; 14 of 65 names not on live | scan |
| repo/🤝️shared-worktree/🩺️attest | 20 | 6 | 460 | old state | live has 1,241 lines more; 26 of 730 names not on live | scan |
| fw/🏃️process/🗻️mount-table | 5 | 5 | 370 | finished | new module, used by 13 saved files (replica mesh, storage); absent on live; 13 of 43 names not on live | scan |

Not looked at: 359 smaller areas, 1459 files (391 new), 27433 lines.

## g1-m05

| Area | Files | New | Lines live lacks | Judgement | Evidence | How |
|---|---:|---:|---:|---|---|---|
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts | 1455 | 157 | 46438 | finished | vertex/face picking (startVertexId, faceTarget), add/patch dialogs, visual-job tests; 67 new folders absent on live. Live also has 9,467 lines the save lacks, so merge by hand. Part of the lines is surely old state; 1634 of 27621 names not on live | scan + samples |
| products/💻️os/📺️renderer/🧑‍🎨engine | 178 | 66 | 6579 | finished | session log, lost-instance restart, save retry, archive capacity warning, input backlog: none on live (live has only document actor recovery and saveFailureTextV1); 323 of 4978 names not on live | scan + heads |
| ✏️s/🏗️fem/⚙️engine/🧮️analyses | 27 | 4 | 1198 | finished | error estimate and adaptive loop tests absent on live; 80 of 926 names not on live | scan |
| ✏️s/🔌️plugins/🏗️fem/⚙️engine | 31 | 7 | 1061 | finished | material alpha, refusal tests absent on live; 65 of 498 names not on live | scan |
| ✏️s/🏗️fem/⚙️engine/🕸️mesh | 16 | 2 | 943 | old state | live has 782 lines more; 4 referenced text fixtures in the content store; 64 of 430 names not on live | scan |
| 🌎️hub/🧩️compositions/🏗️fem/🧩️component | 1 | 0 | 648 | old state | one manifest/generated file; no code | table |
| products/💻️os/🔌️plugin/🧪️tests | 21 | 7 | 576 | finished | tests of refused command arguments and lent steps: names absent on live; one change with the renderer row; not compiled; 44 of 559 names not on live | scan |
| products/💻️os/🔌️plugin/🪝️mounts | 4 | 1 | 547 | finished | staged context of an interrupted command: names absent on live; one change with the renderer row; not compiled; 2 of 77 names not on live | scan |
| products/💻️os/🔌️plugin/📜️declaration | 10 | 0 | 478 | finished | tool-run shared-work release: names absent on live; one change with the renderer row; not compiled; 18 of 640 names not on live | scan |
| products/💻️os/🔌️plugin/🧵️instance | 15 | 1 | 455 | finished | lease hand-over of an armed holder: names absent on live; one change with the renderer row; not compiled; 14 of 659 names not on live | scan |
| products/💻️os/♾️infinite/🌍️world | 19 | 1 | 422 | old state | 15 names of 910; live has twice as many lines on top; 15 of 910 names not on live | scan |
| products/💻️os/🔌️plugin/🎮️command | 2 | 1 | 375 | finished | close_staged_context: names absent on live; one change with the renderer row; not compiled; 2 of 64 names not on live | scan |
| products/💻️os/🔌️plugin/⚛️reactor | 4 | 1 | 318 | finished | retire unanswered command ingress: names absent on live; one change with the renderer row; not compiled; 9 of 182 names not on live | scan |
| products/💻️os/🔌️plugin/🪟️window | 9 | 4 | 318 | finished | snapshot read census, borrowed scene pages: names absent on live; one change with the renderer row; not compiled; 15 of 406 names not on live | scan |
| ✏️s/🏗️fem/⚙️engine/🔢️sparse | 16 | 1 | 277 | finished | observed PCG with progress and cancel: tests absent on live; 34 of 523 names not on live | scan |
| fw/🚪️io/⏱️control | 17 | 2 | 245 | finished | stall vs refusal receiving tests absent on live; 17 of 388 names not on live | scan |
| fw/🖱️ui/🎯️targets/🧊️wgpu | 12 | 0 | 234 | old state | small; some staged-upload names absent; 18 of 460 names not on live | scan |
| products/💻️os/🌉️mcp/🚚️transport | 1 | 0 | 166 | finished | HTTP cancel per endpoint: tests absent on live; 21 of 104 names not on live | scan |

Not looked at: 103 smaller areas, 231 files (31 new), 3368 lines.

## g1-m13

| Area | Files | New | Lines live lacks | Judgement | Evidence | How |
|---|---:|---:|---:|---|---|---|
| ✏️s/🔌️plugins/🏭️process/🗿️artifacts | 392 | 117 | 30179 | finished | machine tools, settings, workshop jobs, piece certificate (Process3dMachineSetting, requiredCureSeconds): absent on live; 2 paths unresolved; 790 of 8992 names not on live | scan + samples |
| ✏️s/🔌️plugins/🏭️process/🧩️extensions | 133 | 108 | 7545 | finished | tool joints and oracles for metal, wood, concrete, robotic; 93 of 108 new files use mostly names known elsewhere, their folders are absent on live; 265 of 2164 names not on live | scan |
| products/💻️os/📺️renderer/🧑‍🎨engine | 145 | 18 | 4340 | half | number input, local document sessions, agent replacement guard; 4 referenced modules not found; 195 of 5102 names not on live | scan |
| ✏️s/🔌️plugins/📋️forms/🗿️artifacts | 72 | 0 | 2506 | old state | no new file, live has 2,092 lines more; 18 of 720 names not on live | scan |
| fw/🧊️3d/📐️brep | 46 | 15 | 2409 | finished | 15 new files (repeated subtraction with manifold-3d oracle); 5 referenced test files never saved; 36 of 1180 names not on live | scan |
| fw/🖱️ui/🎬️scene/🧪️tests | 4 | 3 | 672 | finished | belongs to the rig; 17 of 95 names not on live | scan |
| fw/🖱️ui/🎬️scene/🦾️rig | 2 | 2 | 668 | finished | animated 3D rig, TS + Rust + schema + fixtures; no file of it on live; 59 of 114 names not on live | scan + head |
| fw/🖱️ui/🧱️elements/🌳️Tree | 16 | 2 | 407 | finished | keyboard reorder of rows, shared vectors: absent on live; 23 of 500 names not on live | scan |
| products/💻️os/🔌️plugin/🧵️instance | 27 | 2 | 339 | old state | 13 names of 1,136; live developed further; 13 of 1136 names not on live | scan |
| ✏️s/🔌️plugins/📐️cad/🗿️artifacts | 27 | 0 | 332 | old state | 2 names of 948; live developed further; 2 of 948 names not on live | scan |
| fw/🖼️assets/🔣️icons | 19 | 19 | 272 | finished | 19 new icons, probably for the tools; judged by table | table |
| products/💻️os/🏪️store/👷️worker | 10 | 2 | 271 | half | browser folder store (BrowserStoreHostV1); imports a module not found; 15 of 213 names not on live | scan |
| products/💻️os/🔌️plugin/📜️declaration | 20 | 4 | 251 | finished | document list summary, delivered-input limit: absent on live; 14 of 912 names not on live | scan |
| repo/🤝️shared-worktree/🔁️replica | 6 | 0 | 186 | superseded | emergency remount of volumes; verify against live emergency code before dropping; 8 of 483 names not on live | scan |
| fw/🖱️ui/🎯️targets/🧊️wgpu | 19 | 0 | 181 | old state | 6 names of 828; live developed further; 6 of 828 names not on live | scan |
| fw/🖱️ui/🌐️locale/🧪️tests | 3 | 2 | 176 | finished | belongs to the number law; 2 of 19 names not on live | scan |
| ✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts | 3 | 0 | 162 | old state | no name missing; live developed further; 0 of 132 names not on live | scan |
| fw/🖱️ui/🌐️locale/🔢️number | 2 | 2 | 151 | finished | localized number reading/showing, en+de, TS+Rust+fixtures; absent on live; 7 of 34 names not on live | opened head |
| fw/🖱️ui/🧱️elements/🖼️Panel | 5 | 3 | 147 | finished | panel column limit and resize: absent on live; 11 of 81 names not on live | scan |
| products/💻️os/♾️infinite/🌍️world | 14 | 0 | 140 | old state | 6 names of 833; live developed further; 6 of 833 names not on live | scan |
| fw/🖱️ui/🧱️elements/🪜️Stepper | 3 | 0 | 124 | old state | press-and-hold handlers; live has its own stepper (not compared); 12 of 53 names not on live | scan |
| products/💻️os/🔌️plugin/🧪️tests | 21 | 0 | 103 | old state | 4 names of 883; live developed further; 4 of 883 names not on live | scan |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts | 20 | 0 | 103 | old state | 1 name of 1,085; live developed further; 1 of 1085 names not on live | scan |
| products/💻️os/🔌️plugin/👷️job | 9 | 1 | 102 | old state | mostly on live; a few paid-close tests absent; 8 of 257 names not on live | scan |
| fw/🖱️ui/🧱️elements/✏️Input | 2 | 0 | 82 | finished | number field using the number law; 8 of 87 names not on live | scan |

Not looked at: 108 smaller areas, 273 files (12 new), 1919 lines.

## g1-m06

| Area | Files | New | Lines live lacks | Judgement | Evidence | How |
|---|---:|---:|---:|---|---|---|
| ✏️s/🔌️plugins/🪵️sourcing/🧩️extensions | 84 | 75 | 18413 | half | parametric typologies per building part; needs fw typology (half); 9 unit test files missing; 257 of 691 names not on live | scan |
| ✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts | 359 | 218 | 12274 | half | new curation domain (objects, images, representations); 59 referenced paths not found, among them sources of mutation change-curated-item-count; 423 of 3484 names not on live | scan |
| products/💻️os/📺️renderer/🧑‍🎨engine | 73 | 6 | 1743 | half | media URL/drop wiring; 3 referenced modules not found (Table model, World3dHost keyboard, content layout); 113 of 2298 names not on live | scan |
| ✏️s/🔌️plugins/📋️forms/🗿️artifacts | 1 | 0 | 1607 | old state | one data file, 1,607 lines, no code | table |
| 🌎️hub/🧩️compositions/🪵️sourcing/🧩️component | 2 | 0 | 1132 | old state | generated/manifest text; belongs to sourcing; 0 of 86 names not on live | table |
| products/💻️os/🏪️store/📦️blob | 17 | 17 | 1105 | finished | content-addressed media up to 200 MB in chunks, TS+Rust+schema; only 2 test files missing; 81 of 239 names not on live | scan + head |
| ✏️s/🔌️plugins/📏️layout/🗿️artifacts | 1 | 0 | 885 | old state | one data file | table |
| products/💻️os/♾️infinite/🌍️world | 24 | 0 | 727 | old state | 25 names of 1,372; live has 1,254 lines more; 25 of 1372 names not on live | scan |
| fw/🏃️process/📦️artifacts/🏗️native-build | 22 | 18 | 706 | finished | mounted creator/import evidence: absent on live; 66 of 329 names not on live | scan |
| fw/🌳️typology/🔮️oracles | 1 | 1 | 665 | half | Python oracle; no 📦️packages/🦀️rust although Cargo.toml lists it; 3 of 42 names not on live | scan |
| fw/🌳️typology/🧊️solids | 2 | 2 | 536 | half | ⭕️contours and 🔺️triangulation missing; no 📦️packages/🦀️rust although Cargo.toml lists it; 6 of 83 names not on live | scan |
| fw/🌳️typology/🎚️values | 2 | 2 | 521 | half | imports the missing 🧮️expression/🔤️syntax; no 📦️packages/🦀️rust although Cargo.toml lists it; 8 of 65 names not on live | scan |
| fw/🖱️ui/🎬️scene/📷️scene-media | 2 | 2 | 474 | finished | photo placement, PLY point clouds, look-through camera; absent on live; 34 of 86 names not on live | scan |
| fw/🌳️typology/📖️definition | 2 | 2 | 460 | half | unit test missing; no 📦️packages/🦀️rust although Cargo.toml lists it; 6 of 62 names not on live | scan |
| fw/🖱️ui/🎬️scene/🧪️tests | 3 | 3 | 438 | finished | belongs to scene-media; 17 of 67 names not on live | scan |
| fw/🌳️typology/🧮️evaluation | 2 | 2 | 423 | half | imports missing contours; no 📦️packages/🦀️rust although Cargo.toml lists it; 2 of 72 names not on live | scan |
| ✏️s/🔌️plugins/🔱️trinity/🗿️artifacts | 12 | 0 | 337 | old state | no name missing; 0 of 177 names not on live | table |
| ✏️s/🔌️plugins/🌊️flow/🧩️extensions | 9 | 0 | 335 | old state | live has 2,793 lines more | table |
| fw/🌳️typology/🧮️expression | 1 | 1 | 328 | half | typology: 🔤️syntax module missing; 14 of 60 names not on live | scan + index |
| repo/📚️library/⚡️caching | 13 | 13 | 313 | finished | mounted repository Rust restore: absent on live; 25 of 91 names not on live | scan |
| ✏️s/🔌️plugins/🔱️trinity/🏭️bridge | 1 | 0 | 288 | old state | no code | table |
| ✏️s/🔌️plugins/🖨️raster/🗿️artifacts | 1 | 0 | 286 | old state | no code | table |
| ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts | 39 | 0 | 230 | old state | no code, live has 1,540 lines more | table |
| products/💻️os/🔌️plugin/🧪️tests | 18 | 5 | 214 | finished | reactor outbox and cancelled load tests absent on live; 10 of 232 names not on live | scan |
| fw/🌳️typology/🧰️harness | 1 | 1 | 210 | half | 🖼️picture missing; no 📦️packages/🦀️rust although Cargo.toml lists it; 5 of 42 names not on live | scan |
| products/📓️print/🖋️latex | 2 | 2 | 193 | finished | 2 new files, judged by table | table |
| ✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts | 3 | 0 | 173 | old state | no code, live has 1,402 lines more | table |
| fw/🧩️contribution-store | 2 | 2 | 163 | half | 3 files; unit test missing; wired in Cargo.toml and shell; 7 of 29 names not on live | scan |

Not looked at: 171 smaller areas, 341 files (32 new), 4014 lines.

## g1-m04

| Area | Files | New | Lines live lacks | Judgement | Evidence | How |
|---|---:|---:|---:|---|---|---|
| repo/🤝️shared-worktree/👷️worker-status | 16 | 12 | 1271 | finished | Linux client and installer for the status indicator (installWorkerStatusLinuxClientV1): absent on live; check against the later status bar landing; 24 of 186 names not on live | scan |
| products/💻️os/📺️renderer/🧑‍🎨engine | 24 | 8 | 730 | finished | one identity per browser tab, stale-turn retry, suggestion menu owner: absent on live; 26 of 867 names not on live | scan |
| fw/🏃️process/📦️artifacts/🏗️native-build | 18 | 6 | 274 | finished | no-progress clock with shared fixture: absent on live; 9 of 806 names not on live | scan |
| 🌎️hub/🧩️compositions/🧩️puzzle/🧩️component | 1 | 0 | 241 | old state | one file without code | table |
| repo/📚️library/⚡️caching | 13 | 1 | 231 | old state | 5 names of 577 (host busy quantum); 5 of 577 names not on live | scan |
| products/💻️os/🧑‍💻dev/🧪️tests | 8 | 4 | 215 | finished | time-travel candidates and folder documents: absent on live; 8 of 202 names not on live | scan |
| ✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts | 23 | 1 | 203 | old state | 7 names of 522; live has 1,998 lines more; 7 of 522 names not on live | scan |
| ✏️s/🔌️plugins/🧩️puzzle/🧪️tests | 15 | 0 | 179 | old state | 6 names of 795; 6 of 795 names not on live | scan |
| build/🚢️fleet-status | 15 | 4 | 139 | old state | 11 names of 1,076; 11 of 1076 names not on live | scan |
| products/💻️os/🔌️plugin/🧪️tests | 2 | 1 | 127 | finished | 2 tests absent on live; 2 of 47 names not on live | scan |
| build/🧾️store-receipt | 7 | 0 | 126 | old state | 6 names of 163; 6 of 163 names not on live | scan |
| fw/⏪️time-travel/🧪️testing | 4 | 0 | 119 | finished | test helpers absent on live; 4 of 154 names not on live | scan |
| products/💻️os/🏪️store/🧪️tests | 5 | 1 | 106 | finished | replay ring tests absent on live; 4 of 163 names not on live | scan |
| build/🏛️sealed | 4 | 0 | 93 | old state | 2 names of 567; 2 of 567 names not on live | scan |
| fw/🖱️ui/🧱️elements/🌳️Tree | 3 | 0 | 90 | old state | 4 names of 172; 4 of 172 names not on live | scan |
| repo/📚️library/🎛️commands | 1 | 0 | 75 | old state | no name missing; 0 of 40 names not on live | scan |
| products/💻️os/🧑‍💻dev/🔌️vite-plugins | 5 | 1 | 72 | finished | folder document listing and blob bound: absent on live; 6 of 113 names not on live | scan |
| build/🗓️scheduler | 5 | 2 | 72 | finished | follower takes over a dead leader: absent on live; 3 of 282 names not on live | scan |
| build/🧭️invocation | 1 | 0 | 71 | finished | goes with the scheduler row; 3 of 81 names not on live | scan |
| build/🏡️resident | 8 | 0 | 61 | old state | 2 names of 648; 2 of 648 names not on live | scan |

Not looked at: 54 smaller areas, 116 files (10 new), 1074 lines.
## Ticket folders of g1-m03

Sorted by file ending only; I did not open them and do not judge them.

| Ticket folder | Files | New | What they are |
|---|---:|---:|---|
| `12/21 REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST` | 1,637 | 1,637 | 563 scripts or code, 293 reports, 560 generated output (logs, tables, diffs), 191 JSON, 30 other; mostly under `ports/<topic>` |
| `12/10 SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY` | 32 | 21 | 25 scripts, 7 reports |
| `12/22 COMPLETE-ANDROID-APP-FOR-THE-REPO-DASHBOARD` | 24 | 24 | 16 scripts or code, 7 reports, 1 JSON |
| `11/30 STAFFAGE-STYLES-LIBRARY-ROLL-OUT-…` | 19 | 0 | 19 scripts |
| `12/06 REPO-RUST-CONTROL-PLANE-END-TO-END` | 8 | 0 | 4 scripts, 4 reports |
| `12/17 SATURATE-WORK-FLEET-…` | 1 | 0 | 1 report |
| `05/30 PLAYGROUND-STATIC-IFRAME-SITES`, `05/25 FIX-OUTDATED-NX-DEV-CONFIGS` | 2 | 0 | 2 JSON |

## The 969 dashboard files (`left-to-statusbar`)

- **They are not lost.** All 969 are in an earlier copy, `~/.local/share/semio/unpublished-edits-2026-12-23/g1-m03-dashboard-20261223T1859Z/tree`, with the sizes the list states.
- Today 335 of them are identical to live. 634 differ or are not on live (511 paths do not exist on live).
- **No sign that they were taken over.** `g1m03-web-tui-stage` (171 files, 121 of them from this list) was prepared on 24 December; its note says "not for landing", never compiled. None of its files is identical to live. `statusbar-dashboard-stage` is about the worker status indicator, not the dashboard module (4 of its 5 files equal live). Of the listed files, only one changed on live after 23 December 21:00.

## Not looked at

- The smaller areas named under each table (359 on g1-m03, 103 on g1-m05, 108 on g1-m13, 171 on g1-m06, 54 on g1-m04). The scan covered them, but I gave no judgement.
- Contents of all ticket files, on all five machines (3,727 files). For g1-m05, g1-m13, g1-m06 and g1-m04 not even sorted by folder.
- Whether anything compiles or passes. Whether a missing name is only renamed (except the cases named above).
- Binary files and files over 2 MB.
- The machines themselves, the content store, and the other folders in `~/.local/share/semio` beyond the few named here.
- The saved files marked as absent from the folders: the coordinator checked this; none is absent.
