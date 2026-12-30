# Set-aside edits (`lost-read-b.json`): 252 edits of 208 files

Read and compared by a three-way merge of live, the nearest earlier journal text and the edit. Nothing was run.

## `🏃️process` (39 edits)

Stages: `set-aside-process-stage` (3), `set-aside-process-waits-bring-stage` (5), `set-aside-tools-stage` (3, only read). Counts: there 4, unsure 14, superseded 6, real 15.

| machine, written | path (end) | verdict | what it meant | what happened | tool fault it would explain |
|---|---|---|---|---|---|
| m01 28 05:36 | `🌡️host-capacity/📏️decision/🟦️.ts` | there | `describeHostHolderCommandV1` exists. | - | - |
| m01 28 11:08 | `🧩️component-pass/🧮️stage-memory/🟦️.ts` | unsure | `acquireOptimizerMemoryV1` has no caller on live or in the list. | - | - |
| m01 28 19:09 | `🧪️tests/🛡️grant-covers-life/handoff.json` | unsure | Three different new fixtures of one law (rows 8, 158, 208); each needs test code that is not in the list. | - | - |
| m01 29 04:28 | `🍎️image/🔁️detach/🟦️.ts` | superseded | Made the system census optional; today's join restored it as default. | - | - |
| m02 24 10:08 | `💾️storage-gate/🧪️tests/reclaim-ladder.test.ts` | real | Run owner named by machine identity, not host name (test). | staged, waits m02-bring | as row 22 |
| m02 24 10:08 | `🏃️run-owner/🧪️tests/🟦️.ts` | real | Its tests. | staged, waits m02-bring | as row 22 |
| m02 24 10:08 | `🏃️run-owner/🧬️schema/🔣️.json` | real | Its schema, version 2. | staged, waits m02-bring | as row 22 |
| m02 24 10:08 | `🧩️component-pass/🏃️run-owner/🟦️.ts` | real | The implementation. | staged, waits m02-bring | a renamed host makes its own runs look foreign, so they are never cleaned |
| m03 27 01:52 | `🏗️native-build/🎟️admission/🟦️.ts` | real | Admission: unit history under a lease, stall rescue. Names absent on live. | NOT joined: conflicts | live tests of the capacity program are red or absent behaviour |
| m03 27 01:53 | `🌡️host-capacity/📏️decision/🟦️.ts` | real | Decision: `fundedHostPlanV1`. The live test `💰️funded-plan` imports it and it is not there. | NOT joined: conflicts | `💰️funded-plan` test fails to import (read); `🚏️grant-standing` wants `hostGrantStandingV1` in the ladder, which no listed edit has |
| m03 27 01:53 | `🌡️host-capacity/🎫️gate/🟦️.ts` | real | Gate: grant standing, service clock, funded plan. Names absent. | NOT joined: conflicts | as above |
| m03 27 01:53 | `🎫️gate/📖️status/🟦️.ts` | real | Status: identity proven across boots. Absent. | NOT joined: with 49 to 51 | a grant from before a reboot is judged by process number alone |
| m03 27 01:54 | `🏗️native-build/💾️storage/🟦️.ts` | there | `nativeImageBackingMatchesReceiptV1` exists. | - | - |
| m03 27 01:54 | `💾️storage/🌐️platform/🟦️.ts` | superseded | Backends are selected through `🔌️backends`. | - | - |
| m03 27 01:54 | `💾️storage/🌐️platform/funded-retirement.test.ts` | superseded | Test of row 64. | - | - |
| m03 27 01:57 | `🛡️warden/🔁️loop/🟦️.ts` | real | Warden loop: start record and back-off, idle unadmitted roots. Absent. | NOT joined: conflicts | a warden that cannot start is retried without back-off |
| m03 27 01:57 | `🧹️cleanup/🎛️command/🟦️.ts` | unsure | Holder census part was solved by `🔎️holder-census`; `discardSupersededFundedRetirementV1` is nowhere. Settles: the capacity owner reading it against that module. | - | - |
| m03 27 02:02 | `🎛️command/🪦️funded-retirement/🟦️.test.ts` | unsure | Test of row 60; conflicts. | - | - |
| m03 27 02:02 | `🎛️command/🪦️funded-retirement/continuation.test.ts` | unsure | New continuation tests of row 60. | - | - |
| m03 27 02:02 | `🎛️command/🪦️funded-retirement/replay.test.ts` | real | Tests write below the hermetic toolchain artifacts directory; the helper exists. | staged | - |
| m03 27 02:02 | `🍎️image/🔁️detach/🟦️.ts` | superseded | Holder census now lives in `🔎️holder-census`. | - | - |
| m03 27 02:02 | `🪦️death-note/🧬️schema/🔣️.json` | unsure | As row 52. | - | - |
| m03 27 02:02 | `🎛️owned-execution/🪦️death-note/🟦️.ts` | unsure | Kill journal one line per record. Needs its oracle and vectors (`🧫️kill-journal`) rewritten, which no list has, and `quantity` from m03-bring. | - | - |
| m03 27 02:12 | `🎛️command/🧪️tests/🟦️.ts` | unsure | Asserts the `reported` field of row 60. | - | - |
| m03 29 00:11 | `🧬️record-schema/🧪️tests/🦀️.rs` | real | Test follows the shared uniqueness cases. | staged, waits m03-bring | - |
| m06 27 05:20 | `🔁️detach/🔬️census/🟦️.ts` | unsure | Census rewritten through the runtime native port; needs `🔬️census/🧬️schema`. Rival of rows 187 and 193; live census works. Settles: picking one author's set. | - | - |
| m06 28 09:14 | `🌡️host-capacity/🛡️warden/🟦️.ts` | real | Warden classifies agent tools, expires observe mode, acts on a blind reading. | tools stage | an agent's memory-hungry tool is never a warden subject; a forgotten `observe` mode never expires; a starved host stops being judged |
| m06 28 09:14 | `🛡️warden/🔁️loop/🟦️.ts` | real | Its loop; one import line resolved by hand. | tools stage | as row 124 |
| m08 29 02:23 | `📦️artifacts/🏗️native-build/🟦️.ts` | real | Compiler resource files are matched to units without keeping every message and file set. | staged | memory held by the artifact reader |
| m11 28 21:20 | `🧪️tests/🛡️grant-covers-life/handoff.json` | unsure | As row 8. | - | - |
| m17 27 01:19 | `🧹️cleanup/🎛️command/🟦️.ts` | superseded | Live binds identities with `bindCreatorRetirementIdentitiesV1`. | - | - |
| m17 27 01:38 | `💾️storage/🌐️platform/funded-retirement.json` | superseded | Vectors of row 185. | - | - |
| m17 27 04:37 | `🔁️detach/🔬️census/🟦️.ts` | unsure | As row 106. | - | - |
| m17 27 07:29 | `🔬️census/🧪️tests/🟦️.ts` | unsure | Tests of row 187. | - | - |
| m17 28 05:31 | `🌡️host-capacity/📏️decision/🟦️.ts` | there | As row 3. | - | - |
| m17 28 11:08 | `🧩️component-pass/🧮️stage-memory/🟦️.ts` | unsure | `estimate()` has no caller. | - | - |
| m17 28 16:15 | `📦️artifacts/📤️publication/🟦️.ts` | real | Empty branches of a republished artifact destination are removed. | staged | empty directories stay in published artifacts |
| m17 28 19:05 | `🧪️tests/🛡️grant-covers-life/handoff.json` | unsure | As row 8. | - | - |
| m22 29 02:34 | `🎟️admission/⏱️overhead-cooldown/🟦️.ts` | there | Renamed fields only. | - | - |

## `📚️course` (23 edits, all g1-m02, 24 December 10:08)

One group, **real**: every file still has the text the edit was made on (measured), so the edit applies as it is. It meant: phone layouts (even grids for choices, bars, legal links without a second frame), record tables, keyboard and focus, a locked step opens the nearest allowed one above, and the styles for these. Needs `🎛️preferences/🍱️columns/🟦️.ts` and `🧫️fixtures/🐾️phone-pets`, both only in `m02-bring-products-stage`, which also has the matching new tests. Stage `set-aside-course-stage` (23); relative imports and names checked by reading, nothing run.

| file | verdict |
|---|---|
| `🎯️targets/⚛️react/🟦️.tsx` | real |
| `🧪️tests/⌨️task-keyboard/🟦️.tsx` | real |
| `🧪️tests/🔓️access/🟦️.tsx` | real |
| `🧪️tests/📐️adaptive-layout/🟦️.tsx` | real |
| `🧪️tests/🖱️pointer-and-focus/🟦️.tsx` | real |
| `🎛️preferences/🪟️panel/🟦️.tsx` | real |
| `🧭️session/🔭️attention/🟦️.ts` | real |
| `🐾️pets/🎪️stage/🟦️.tsx` | real |
| `🪟️chrome/📏️scrollport/🟦️.ts` | real |
| `🪟️chrome/🧱️cards/🟦️.tsx` | real |
| `⚖️legal/🔏️notice/🟦️.tsx` | real |
| `🐾️pet-companions/🟠️layer/🟦️.tsx` | real |
| `🎨️styles/🗃️record-tables/🎨️.css` | real |
| `🎨️styles/🎚️controls/🎨️.css` | real |
| `🎨️styles/📊️plots-and-crowd/🎨️.css` | real |
| `🎨️styles/🏠️chrome-and-home/🎨️.css` | real |
| `🎨️styles/🤏️drag-and-spider/🎨️.css` | real |
| `🎨️styles/🧩️task-layouts/🎨️.css` | real |
| `🎨️styles/🪙️tokens/🎨️.css` | real |
| `🎨️styles/👋️onboarding/🎨️.css` | real |
| `🎨️styles/🖥️mockups/🎨️.css` | real |
| `🎨️styles/🔝️bars-and-status/🎨️.css` | real |
| `🎨️styles/⚖️footer-and-forced-colors/🎨️.css` | real |

## Stdio and the rest (190 edits)

Counts: unsure 153, there 11, real 18, superseded 8.

Joined only where the file is untouched since the edit was made and the names it needs were found (read); no Rust was compiled. **`unsure` here is mostly "not verified", not "judged doubtful": these were screened by machine (merge result, removed and missing names) and not read one by one.** The four `📚️course` teaching tests were added to `set-aside-course-stage` (27 files now).

| # | machine, written | path (end) | verdict | why / what was done |
|---|---|---|---|---|
| 88 | m06 27 03:00 | `.claude/launch.json` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 179 | m17 28 19:53 | `.claude/launch.json` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 96 | m06 27 03:05 | `✏️s/Cargo.toml` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 84 | m06 27 03:04 | `🧪️tests/🔬️unit/🦀️.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 14 | m02 24 10:07 | `🔌️plugins/🌀️procedural/README.md` | unsure | nobase |
| 182 | m17 26 18:09 | `📦️packages/🦀️rust/🦀️.rs` | unsure | removes obj_leaf/gltf_leaf, which other live files use. Settles: the callers' half. |
| 142 | m11 28 21:27 | `🧫️fixtures/🧰️map-tools/🔣️.json` | there | Number formatting only (400.0 to 400). |
| 242 | m22 29 02:34 | `🧲️transform/🕸️component-vertices/🦀️.rs` | unsure | needs 🧪️tests/🦀️.rs, which live lacks and no bring stage has. |
| 85 | m06 27 03:04 | `🧪️tests/🔬️unit/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 159 | m11 29 00:43 | `✏️editor/🖌️session/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 212 | m20 26 20:32 | `🧪️tests/🧫️fixtures/🔣️numeric-input.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 234 | m22 29 02:34 | `🧪️tests/🧫️fixtures/🔣️numeric-input.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 213 | m20 26 20:32 | `🧪️tests/🧫️fixtures/🔣️numeric-default.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 235 | m22 29 02:34 | `🧪️tests/🧫️fixtures/🔣️numeric-default.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 101 | m06 27 02:57 | `🪟️windows/▶️try/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 98 | m06 27 02:59 | `🪟️windows/📊️results/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 228 | m20 27 18:28 | `🧪️tests/🧫️fixtures/🔣️addresses.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 102 | m06 27 02:56 | `🪟️windows/▶️try/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 180 | m17 24 23:34 | `📦️packages/🦀️rust/Cargo.toml` | real | joined, `set-aside-rest-stage` |
| 126 | m08 27 19:39 | `🔌️plugins/📕️norm/Cargo.toml` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 10 | m01 29 00:44 | `✏️editor/🫧️transient/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 178 | m15 29 02:16 | `📦️packages/🦀️rust/Cargo.toml` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 170 | m15 28 05:49 | `📸️snapshot/🌧️portable-weather/🧪️.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 171 | m15 28 05:47 | `📸️snapshot/🌧️portable-weather/🧪️.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 79 | m06 27 03:05 | `🧪️tests/🔬️document-retirement/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 81 | m06 27 03:04 | `🌳️typed/📜️rule/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 83 | m06 27 03:04 | `🧪️tests/🔬️rule-application/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 82 | m06 27 03:04 | `🔨️modules/▶️rule-application/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 87 | m06 27 03:03 | `✏️editor/🕹️play-app/🦀️.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 174 | m15 28 05:41 | `🚪️io/📄️natural/⏳️writer.rs` | real | joined, `set-aside-stdio-stage` |
| 200 | m17 28 04:22 | `🚪️io/📄️natural/⏳️writer.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 173 | m15 28 05:41 | `🚪️io/📄️natural/🌧️capture.rs` | real | joined, `set-aside-stdio-stage` |
| 175 | m15 28 06:51 | `🧪️tests/🔬️unit/🧪️capture.rs` | real | joined, `set-aside-stdio-stage` |
| 224 | m20 27 13:08 | `✳️any/✏️editor/name-stage-body.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 230 | m20 27 20:33 | `🧪️tests/🧫️fixtures/interaction-scopes.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 139 | m11 28 21:27 | `✏️editor/📚️worksheet-name/🦀️.rs` | unsure | needs 📚️worksheet-name/blank-original.rs, which live lacks and no bring stage has. |
| 225 | m20 27 13:08 | `✏️editor/🔎️find/view.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 163 | m15 28 06:22 | `🧪️tests/🧫️fixtures/engagement.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 164 | m15 28 06:21 | `🪟️windows/🪟️main/cartesian-geometry.rs` | superseded | Live has the fuller chart geometry of g1-m10; names the edit drops are used. |
| 226 | m20 27 13:08 | `🪟️windows/🪟️main/cartesian-geometry.rs` | superseded | As above. |
| 240 | m22 29 02:34 | `🪟️windows/🪟️main/cartesian-geometry.rs` | superseded | As above. |
| 165 | m15 28 06:20 | `🪟️windows/🪟️main/pie-geometry.rs` | superseded | As above (pie geometry). |
| 143 | m11 28 21:27 | `📌️worksheet-pin/🧪️tests/open-link-intent.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 144 | m11 28 21:27 | `💡️inferences/📘️workbook/cell-lexemes.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 239 | m22 29 02:34 | `📦️packages/🦀️rust/🦀️.rs` | unsure | needs 🧩️worksheet-primitives/attribute.rs, which live lacks and no bring stage has. |
| 120 | m06 27 20:34 | `💡️inferences/🧭️cell-address/relationship-owner-selection.json` | real | joined, `set-aside-stdio-waits-bring-stage` |
| 166 | m15 28 06:50 | `🧭️cell-address/🪟️sheet-pane/frozen-grid-fixture.tsv` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 115 | m06 27 18:50 | `🧬️schema/📘️workbook-selection/relationship-owner.rs` | real | joined, `set-aside-stdio-waits-bring-stage` |
| 116 | m06 27 18:32 | `🧬️schema/📸️snapshot/package-part-names.rs` | real | joined, `set-aside-stdio-waits-bring-stage` |
| 140 | m11 28 17:29 | `🧬️schema/🔺️diff/worksheet-insert-inventory.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 167 | m15 28 06:16 | `🔺️diff/🪡️worksheet-cells/pane-test.rs` | superseded | Test of a signature live does not have. |
| 227 | m20 27 18:05 | `🔺️diff/🪡️worksheet-cells/pane-test.rs` | superseded | As row 167. |
| 117 | m06 27 18:31 | `🧬️schema/🗣️vocabulary/worksheet-title.rs` | real | joined, `set-aside-stdio-waits-bring-stage` |
| 153 | m11 28 21:27 | `🧬️schema/🧬️mutations/🛰️.proto` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 241 | m22 29 02:34 | `🧬️mutations/🧭️canonical-edit/sheet-slot-identity.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 141 | m11 28 21:27 | `📝️text/📸️snapshot/utf16-write.rs` | real | joined, `set-aside-stdio-stage` |
| 181 | m17 25 09:46 | `🎬️scene/🧱️hatch/🦀️.rs` | superseded | Live mounts the scene as `mod scene`; the edit uses the paths of another layout. |
| 154 | m11 28 21:27 | `🎞️retained-import/👷️file-work/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 155 | m11 28 21:24 | `♾️any/🚪️io/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 129 | m08 28 18:50 | `🧬️schema/🧱️records/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 128 | m08 27 10:30 | `🧬️schema/🧱️document-records/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 92 | m06 29 05:29 | `📦️packages/🦀️rust/Cargo.toml` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 217 | m20 27 07:08 | `🏗️builder/🌐️vite/📦️release.ts` | superseded | Live exports `createBimDevConfigV1` with the site data; the edit is an earlier form. |
| 6 | m01 28 13:44 | `🏗️builder/🌐️vite/🧩️common.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 152 | m11 28 21:27 | `🏗️builder/🌐️vite/🧩️common.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 176 | m15 28 13:44 | `🏗️builder/🌐️vite/🧩️common.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 206 | m17 28 13:44 | `🏗️builder/🌐️vite/🧩️common.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 156 | m11 28 21:27 | `📋️forms/🌐️site/forms.svg` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 233 | m20 28 18:14 | `📋️forms/🌐️site/forms.svg` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 146 | m11 28 21:27 | `📋️forms/🌐️site/🔣️.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 172 | m15 28 05:44 | `📋️forms/🌐️site/🔣️.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 147 | m11 28 21:27 | `🔋️energy/🌐️site/🔣️.json` | real | joined, `set-aside-rest-stage` |
| 89 | m06 27 03:53 | `📦️packages/🦀️rust/Cargo.toml` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 73 | m06 27 03:53 | `🔱️trinity/🪆️graph/🦀️.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 74 | m06 27 03:05 | `✏️editor/🔎️query-ownership-and-examples/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 75 | m06 27 03:05 | `✏️editor/🖼️scene-rendering-and-text-edit/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 76 | m06 27 03:05 | `🧪️tests/✏️editor/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 77 | m06 27 03:05 | `🧪️tests/📏️app-size/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 78 | m06 27 03:05 | `🧪️tests/🗂️layout/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 160 | m15 27 02:21 | `🚀️entry/📴️lifetime/🟦️.ts` | there | Live already keeps the editor across a history restore. |
| 103 | m06 27 02:56 | `🏗️bootstrap/🧠️state/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 70 | m06 27 03:11 | `🪞️pair-blobs/📨️routes/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 197 | m17 27 14:53 | `🗄️stdio/🧩️composition/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 184 | m17 26 20:24 | `🧩️extensions/📄️documents/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 133 | m11 27 01:20 | `📦️packages/🦀️rust/Cargo.toml` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 209 | m17 28 22:17 | `📦️packages/🦀️rust/Cargo.toml` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 104 | m06 27 02:56 | `🧰️testkit/🏗️test-states/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 18 | m02 24 10:08 | `🎭️e2e/🚶️learner/🟦️.ts` | real | joined, `set-aside-course-stage` |
| 17 | m02 24 10:08 | `🐕️pet-walk/🧰️pet-kit/🟦️.ts` | real | joined, `set-aside-course-stage` |
| 13 | m02 24 10:08 | `🧪️tests/📰️host-document/🟦️.ts` | there | Most of the text is on live. |
| 15 | m02 24 10:08 | `🧪️tests/📱️phone/🔣️.json` | real | joined, `set-aside-course-stage` |
| 16 | m02 24 10:08 | `🧪️tests/📱️phone/🟦️.ts` | real | joined, `set-aside-course-stage` |
| 67 | m03 27 05:09 | `🧪️tests/🚀️mount-archive/🟦️.tsx` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 94 | m06 27 03:05 | `🏢️semio-tech/🎡️play/📋️project.json` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 71 | m06 27 03:05 | `🧪️tests/🕸️release-job-graph/🔣️.json` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 72 | m06 27 03:05 | `🧪️tests/🕸️release-job-graph/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 188 | m17 27 18:36 | `📜️script.ts` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 55 | m03 27 01:51 | `🧰️framework/Cargo.toml` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 99 | m06 28 19:13 | `🧰️framework/Cargo.toml` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 107 | m06 27 06:08 | `🧮️memory/🎚️grant/🟦️.ts` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 229 | m20 27 18:28 | `🎨️r3f/🎬️canvas/camera-receipt.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 11 | m01 29 03:14 | `🎨️r3f/🎬️canvas/🟦️.tsx` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 111 | m06 27 07:37 | `📷️camera-view/📏️clip-planes/🟦️.ts` | there | `setWorldCameraOwned` exists. |
| 162 | m15 27 10:42 | `📷️camera-view/📏️clip-planes/🟦️.ts` | there | As row 111. |
| 218 | m20 27 07:25 | `📷️camera-view/📏️clip-planes/🟦️.ts` | there | As row 111. |
| 137 | m11 28 21:27 | `🧪️tests/📏️clip-planes/ownership.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 191 | m17 27 07:25 | `🧪️tests/📏️clip-planes/ownership.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 145 | m11 28 21:27 | `🧪️tests/📏️clip-planes/🟦️.test.ts` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 192 | m17 27 07:25 | `🧪️tests/📏️clip-planes/🟦️.test.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 219 | m20 27 07:25 | `🧪️tests/📏️clip-planes/🟦️.test.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 48 | m02 24 10:08 | `📣️notice/🧪️tests/🦀️.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 95 | m06 27 02:59 | `✍️editor/⌨️host-impl/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 93 | m06 27 02:59 | `✍️editor/🌐️wasm-session/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 243 | m22 29 02:34 | `📦️packages/🦀️rust/📜️script.ts` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 97 | m06 27 02:59 | `🧪️tests/🔬️unit/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 118 | m06 27 18:46 | `🌱️value/📋️list/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 201 | m17 28 05:12 | `📦️paged/📖️read/🔤️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 247 | m22 29 02:34 | `🧳️owned/🏗️record-machine/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 250 | m22 29 02:34 | `⏳️cursor/🧪️tests/🦀️.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 69 | m03 29 00:11 | `🧫️fixtures/🌧️native-chunks/🔣️.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 177 | m15 28 14:02 | `🧫️fixtures/🌧️native-chunks/🔣️.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 232 | m20 28 18:25 | `📦️document/🪟️window/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 251 | m22 29 02:31 | `📦️document/🪟️window/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 105 | m06 27 03:09 | `🎠️kernel/🎛️activation-registry/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 90 | m06 27 03:00 | `🎠️kernel/🏷️notice-labels/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 91 | m06 27 03:00 | `🎠️kernel/📜️history/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 148 | m11 28 13:14 | `📦️packages/🟦️typescript/🟦️.ts` | real | joined, `set-aside-rest-stage` |
| 121 | m06 27 22:12 | `🔌️plugin-source/🧬️schema/📦️extension-snapshot.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 138 | m11 28 04:08 | `🔌️plugin-source/🧬️schema/📦️extension-snapshot.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 199 | m17 27 22:10 | `🔌️plugin-source/🧬️schema/📦️extension-snapshot.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 149 | m11 28 21:27 | `🎠️kernel/🗄️file-open-import/🟦️.ts` | real | joined, `set-aside-rest-stage` |
| 100 | m06 27 02:58 | `🧪️tests/📦️package-assets/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 125 | m06 28 12:00 | `🧪️tests/🔬️contributions-delivery/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 122 | m06 27 22:18 | `🧪️tests/🧪️createturnoutcomebroadcast/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 86 | m06 27 03:04 | `🧫️fixtures/🧫️framework-notices/🔣️.json` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 157 | m11 28 21:22 | `📨️messages/🧬️unadopted/🔣️.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 108 | m06 27 06:18 | `📮️shard-client/🧊️core-modules/🟦️.ts` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 214 | m20 27 06:09 | `📮️shard-client/🧊️core-modules/🟦️.ts` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 109 | m06 27 06:18 | `🧊️core-modules/🧪️tests/🟦️.ts` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 110 | m06 27 06:18 | `🧊️core-modules/🧬️schema/🔣️.json` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 215 | m20 27 06:08 | `🧊️core-modules/🧬️schema/🔣️.json` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 2 | m01 28 03:33 | `💾️binary/🧊️stream/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 56 | m03 27 02:02 | `📁️filesystem/🏷️file-claims/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 4 | m01 28 08:43 | `⚙️codec/🛬️retained/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 249 | m22 29 02:34 | `🎮️mutation/🧱️byte-reference/🦀️.rs` | there | `parse_byte_file_url` and its scheme exist. |
| 248 | m22 29 02:34 | `🧱️byte-reference/🧪️tests/🦀️.rs` | real | joined, `set-aside-rest-stage` |
| 194 | m17 27 09:06 | `📄️command-page-behavior/🎟️paid/🦀️.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 221 | m20 27 09:06 | `📄️command-page-behavior/🎟️paid/🦀️.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 238 | m22 29 02:34 | `📄️command-page-behavior/🎟️paid/🦀️.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 114 | m06 27 10:18 | `🧩️incremental/🔗️bound/tests.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 0 | m01 27 09:21 | `🎟️paid/🧩️incremental/🦀️.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 112 | m06 27 09:14 | `📨️envelope-and-rejection-behavior/🎟️single-batch/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 195 | m17 27 09:06 | `📨️envelope-and-rejection-behavior/🎟️single-batch/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 222 | m20 27 09:06 | `📨️envelope-and-rejection-behavior/🎟️single-batch/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 113 | m06 27 09:14 | `🗃️page-set-and-reader-behavior/📥️owned-page/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 196 | m17 27 09:06 | `🗃️page-set-and-reader-behavior/📥️owned-page/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 223 | m20 27 09:06 | `🗃️page-set-and-reader-behavior/📥️owned-page/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 220 | m20 27 09:06 | `🚚️batch-driver-behavior/🎟️paid-page/🦀️.rs` | unsure | removes complete_command_source_step/terminal_source_demand, which other live files use. Settles: the callers' half. |
| 119 | m06 27 18:46 | `🧪️tests/🔬️unit/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 207 | m17 28 17:38 | `📷️png/📥️decode/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 205 | m17 28 11:32 | `📸️jpeg/📥️decode/🎟️entropy.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 198 | m17 28 11:32 | `📸️jpeg/📥️decode/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 189 | m17 27 06:49 | `🖼️image/🧼️metadata/🦀️.rs` | unsure | removes view/read_at, which other live files use. Settles: the callers' half. |
| 236 | m22 29 02:34 | `🖼️image/🧼️metadata/🦀️.rs` | unsure | removes finish_image/view, which other live files use. Settles: the callers' half. |
| 190 | m17 27 06:49 | `🧼️metadata/🧪️tests/🦀️.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 237 | m22 29 02:34 | `🧼️metadata/🧪️tests/🦀️.rs` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 9 | m01 28 19:08 | `🧪️tests/🧫️fixtures/🌅large.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 80 | m06 27 17:01 | `🖼️canvas/🎨️react-renderer/🟦️.tsx` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 134 | m11 28 04:08 | `🔨️modules/🗃️portable-document-archive/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 135 | m11 28 21:27 | `🗃️portable-document-archive/🧬️schema/🔣️.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
| 150 | m11 28 21:25 | `🗜️deflate/🎒️zip/🦀️.rs` | there | `parse_with_entry_limit` exists. |
| 151 | m11 28 21:27 | `🧪️tests/🔬️unit/🦀️.rs` | real | joined, `set-aside-rest-stage` |
| 7 | m01 28 15:22 | `🎒️zip/🧵️stream/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 246 | m22 29 02:34 | `🗜️deflate/🚰️inflater/🦀️.rs` | there | `reserve_retained_history_funded` exists. |
| 231 | m20 28 20:43 | `🧬️schema/🛫️encode/🦀️.rs` | unsure | Live changed the file since; merges cleanly but neighbours were not compared. Settles: a compile of the merged text. |
| 169 | m15 28 05:53 | `🛫️encode/🧪️tests/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 244 | m22 29 02:34 | `📦️packages/🦀️rust/📜️script.ts` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 168 | m15 28 06:12 | `🧪️tests/🧩️suite/paint-packages.test.ts` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 132 | m11 27 02:00 | `🛂️manifest/🏷️plugin-tags/🟦️.ts` | there | `validPluginTags` exists. |
| 161 | m15 27 02:19 | `🛂️manifest/🏷️plugin-tags/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 183 | m17 27 01:51 | `🛂️manifest/🏷️plugin-tags/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 210 | m20 26 19:21 | `🛂️manifest/🏷️plugin-tags/🟦️.ts` | there | As row 132. |
| 131 | m11 26 20:21 | `🧪️tests/🏷️plugin-tags/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 211 | m20 26 18:51 | `🧪️tests/🏷️plugin-tags/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 136 | m11 27 01:48 | `📨️worker-messages/🛑️close-receipt/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 127 | m08 27 04:30 | `🧬️schema/🧬️vendor-annotation-vocabulary/🔣️.json` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 1 | m01 27 18:37 | `👷️worker/🎟️authority/🦀️.rs` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 216 | m20 27 06:26 | `🪢️wire-contracts/📦️archive/🟦️.ts` | unsure | Live changed the same lines since. Settles: the author reading both. |
| 30 | m02 24 10:08 | `🧪️tests/🤏️pet-handling/🟦️.tsx` | unsure | Applies cleanly to an untouched file; its callers or crates could not be checked without a compiler. Settles: a compile. |
| 19 | m02 24 10:08 | `🧫️fixtures/📡️surface-survey/🔣️.json` | unsure | Data or fixture; the code or test reading the new shape was not found. Settles: running its test. |
