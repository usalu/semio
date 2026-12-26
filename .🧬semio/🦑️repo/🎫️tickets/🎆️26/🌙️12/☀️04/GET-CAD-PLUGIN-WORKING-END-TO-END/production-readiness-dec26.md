# CAD production readiness

The requested Claude models were unavailable in this session. Native agents handled implementation and audits. The fleet handled declared build requests where it could admit them, with local builds used when dispatch failed.

The Pages checkout at `/Users/ueli/Documents/cad.semio-tech.com` started clean. Its entry point initially selected `b62e9e71c9b6`, the previously staged v19.1 candidate. The existing static checker passed on this checkout with zero findings, 2,643 files, 214.2 MB and 240 checked references.

The exact staged build opened 15 objects in 10.6 s under concurrent local work. The box preview responded to pointer movement in 219 ms, escaped without changing the model, and the same new object ID survived commit, undo, redo and reload.

The v19.2 diagnostic build `6ec01ca2c6c5` passed static validation with zero findings, 1,522 files, 128.2 MB and 127 checked references. It passed browser smoke, 20 bilingual searches, and import feedback for a 99-object picked file, a refused 101-object file and a 50-object dropped file. Its visible backup and export buttons produced archives in fault-injection cases. The last-picture test did not pass because Chrome closed before the first screenshot. A test of 415 objects duplicated them to 830 in 12.7 s, then failed on the next duplicate with “staged batch read lease registry is busy, saturated, or exhausted.” The editor recovered after 40 s, produced a new box, and reopened all 831 objects. This guest was kept out of the Pages checkout.

## Interim Pages build

The first update to `/Users/ueli/Documents/cad.semio-tech.com` selected `e129d1ee3ac5`. It included the production viewport overlay fix that avoids building a full intermediate mesh for empty or small vertex selections. Its guest WebAssembly matched the prior `b62e9e71c9b6` build byte-for-byte, and the previous release stayed in the checkout for cached entry points.

Before staging, the new candidate passed the static checker with zero findings and passed the packed-browser object identity test. Repeating after staging against the actual checkout also passed. First opening showed 15 objects in 9.6 s and preview update was observed in 223 ms. These are single measurements with concurrent machine work. The eight focused renderer tests verify the allocation behavior independently of browser timing.

The staged checkout passed the static checker with zero findings, 2,643 files, 214.3 MB, 240 checked references and both packed cores. SHA-256 comparison matched the new and previous release trees to their respective build folders and matched the staged entry page to the candidate’s entry page.

The longest staged path outside `.git` was 207 UTF-16 code units including its absolute checkout prefix. The publication script uses `/` for staged relative URLs consistently across platforms.

The staged checkout also passed both browser JSON import cases. The House import showed 15 objects and the small import showed 17. Drawing a box, undoing, redoing and reloading worked in each case.

Against the staged checkout, the reload snapshot appeared at 170 ms and handed over to the live viewport at 5.3 s with the same window positions and counts of 16, 15, 0 and 6 objects. A fresh browser context opened in 3.6 s without a snapshot. These two scenarios passed in one run (`20261226T140005475Z-1283-36q2o7`). Screenshot capture is optional in the test harness, and a failed handover now exits nonzero.

The staged checkout also passed five keyboard checks (`20261226T140719320Z-29459-csvpi7`). With reduced motion enabled, Tab reached the named File menu and the Shape viewport. Enter opened the menu and Escape returned focus to its trigger. After tabbing into the viewport, Select All and Escape worked, and Shift+B opened Box with Escape returning to idle without changing the model. The Box shortcut did not activate while focus remained on the File trigger. This does not cover keyboard-only point placement or a real screen reader.

Native Windows and Linux test requests found no eligible workers and fell back to the Mac. Those fallback runs were cancelled because the Mac suite had already passed. Fleet blocker `g1-m16-910` records the missing platform coverage.

The installer now prepares a complete replacement separately, writes a recovery journal before changing the checkout, and atomically replaces the entry point after installing its assets. Fourteen static-site tests passed, including visibility of the old entry during asset installation, a failed directory replacement, a second interruption during rollback, and parsing the new entry point against the installed files.

A run may replace its prior uncommitted staging with `SITE_REPLACE_DIGEST` only if all checkout entries outside `.git` match the supplied digest, and the checkout still matches immediately before installation. Python independently reproduced the digest `0f3312cb8ef919d4b94356feeab994f085ab635403166ebc8bb4f37f521b1159` for the staged checkout. An invalid digest refused the update before installation.

## Live release route

`repo dev playground cad react release` initially threw because `withOrchestratorCapacityV1` was imported by the workspace launcher and absent from the host-capacity module. Its existing contract test failed at collection. The restored function keeps a quiet resident grant for the coordinator and leaves children to obtain their own grants. The two orchestrator tests and twenty root-command tests pass, including the independent Python sizing comparison.

The retry found a second failure. Catalog readmission read the descriptor of every plugin before selecting the CAD closure. A missing Nest descriptor aborted CAD startup. Missing descriptor rows now contribute their declared dependencies without invalidating unrelated apps, and a selected component with a missing descriptor is rebuilt. The current catalog also uses the existing hosted-playground root selection. The four readmission tests passed. A live retry proceeded into CAD extension preparation, where the native Cargo preparation child reported expiry of its 10-second resource loan. Fleet blocker `g1-m16-904` tracks that run. A warm retry passed that stage and started compiling the unpublished release descriptor emitter.

A preview-only repack attempt was stopped after confirming the first renderer fix targets a separate TypeScript editor that the Pages entry does not import. The four copied source files in the frozen page tree were restored byte-for-byte. The Pages checkout entry point was never changed by that attempt.

The checked-in static-site registry currently declares Forms and Flow. The existing CAD production scripts package the CAD release separately, retain the previous published release, and verify packed files before a checkout update.

A separate candidate build reuses the exact prior diagnostic guest source and compiler cache. Both large-edit changes were ported into that isolated source, with the original files and component preserved. Run `20261226T140222285Z-7229-bit2un` was submitted for compilation. The managed release snapshot preceded those changes and was cancelled during descriptor compilation to release its grants to the repaired candidate. The candidate has its own staging destination.

Both modified Rust crates compiled successfully in the isolated guest run. The follow-on job uses the matching page source, preserves a named core for diagnosis, strips the copied release core before generating its receipts, and validates the isolated packed site before browser tests. The exact large duplicate check now requires unique object IDs, retains the complete prior set after each batch, and checks their persistence after reload.

The continuation reached the final WebAssembly component, where the memory guard cancelled the Cargo tree with 5,222 MB resident at critical pressure. The compiler cache retained the completed dependency artifacts. The retry inherited a 4,100 MB grant, used one job and one linker thread, and produced a new named component of 742,442,789 bytes. Packaging and exact browser qualification follow.

Browser materialization and the descriptor probe passed. Stripping the copied core removed 400,607,115 bytes of symbol names and produced a 338,981,155-byte runtime core. The diagnostically named core is held separately from the Pages candidate.

Exact packed candidate `3c5f0a81d422` is under `/Users/ueli/.sbc/site-v192r`. The static check found zero problems in 1,521 files and 127 references, with one packed core and 110.4 MB total (`20261226T144639151Z-995-8qgc7w`). Its four compressed parts reconstruct a runtime core with SHA-256 `eaa067e4bc69ead9acb13ec05660f875af5cd4598973805f324c8e4bc1f2cc02`.

Browser stress test `20261226T144627096Z-562-xmczxb` passed on that exact directory. It opened 415 objects, duplicated them to 830 in 8.4 s, then duplicated again to 1,660 in 26.7 s. Reload preserved the set of 1,660 unique committed IDs. This is the workload that trapped on the previous diagnostic guest.

For the same package, strict acceptance run `20261226T144952069Z-6381-wxhlc5` passed all nine cases. Preview movement, cancellation, commit, undo, redo, reload and all five keyboard checks passed. Both JSON round trips restored 15 or 17 objects and supported further edits. Simulating failed saves and blocked site data confirmed both recovery buttons produced archives. The saved picture handed over with the same window positions and counts. The closed-window case reopened without a saved picture. The import banner appeared immediately, stayed through arrival of all 99 picked or 50 dropped objects, and cleared after the refused input. All 20 bilingual searches passed. Copying 500 objects into the document took 7 seconds and copying 1,000 took 19 seconds. Both reopened with the same exact object snapshots and IDs. Both copies now fail acceptance if they regress.

The focused orchestrator and plugin readmission suites passed together again (`20261226T141447009Z-44498-qzks27`, 6 tests). Fleet retries for the construction-plane and layer-lock Cargo suites timed out uploading their actions to `g1-m21` and `g1-m11` (`g1-m16-917`). Neither worker started compilation. The independent camera and layer-lock fixture checks passed.

The installed Prettier resolver returned a missing-tool error (`g1-m16-911`). The source formatter now reports the failed command and its status for any tool exit. The edited path passed `git diff --check`; the launcher has yet to be rebuilt with that diagnostic change.

Under disk pressure, three superseded generated sites (`site-oldbridge`, `site-v192n`, `site-v191`) and one reproducible named-core derivative were removed. The verified named component, prior packed diagnostic, staged Pages checkout, and new packed candidate were preserved.

## Current Pages build

Run `20261226T150838552Z-48817-b83o24` staged `3c5f0a81d422` in `/Users/ueli/Documents/cad.semio-tech.com`, with `b62e9e71c9b6` retained from `origin/HEAD`. The entry point was replaced last. The checkout contains 2,643 files totalling 204.4 MiB. No commit or push was made.

The installed release's 1,120 files match the tested package by SHA-256. The 1,123 retained Git blobs match the upstream tree, and the longest checkout path is 207 UTF-16 code units. A local HTTP server served all four packed parts for both current and cached releases (`20261226T150957045Z-52430-biy8dv`).

Static validation of the installed checkout found zero problems across 240 references and two packed cores (`20261226T150919701Z-50741-tejcex`). A separate large edit browser run on the identical package duplicated to 830 objects in 8.0 seconds and changed the layer of all 830 in 1.8 seconds, preserving the object count.

A fresh Chrome session served directly from the installed checkout opened 15 objects in 8.9 seconds. Transient box geometry updated in 124 ms and cleared on Escape. Commit, undo, redo and reload preserved exact IDs (`20261226T151055316Z-54580-t7tvi5`). A second installed-checkout run imported two JSON copies and a STEP file, each adding 15 objects. Cancelling a file choice preserved the document, and another box and repeated import succeeded (`20261226T151134831Z-54579-u8a02j`). These timing observations are single local runs. Both temporary HTTP servers were stopped after verification.

The production build contains the repaired guest and viewport overlay change. The construction-plane command and locked annotation and plane changes remain in the shared source tree outside this frozen guest. Their independent fixture checks passed. After browser verification, the focused construction-plane Rust retry (`20261226T151314892Z-60447-giyypt`) found the test and waited for compiler storage. The case-sensitive partition was unavailable. The fallback could not admit its 4,096 MiB lane even after other lanes finished, with 15,056 MiB free and 411 MiB of idle lanes eligible for reclaim. The retry was cancelled before compilation. Native integration results and Windows and Linux execution remain open. The [native packaging audit](cad-pages-native-packaging-audit.md) documents the gap between the portable generic packer and the CAD Pages workflow used here.

## Release gates

- Run the browser checks against the exact packed directory that would be copied.
- Verify draw, undo, redo, reload, search in English and German, import feedback, recovery buttons and a representative large document.
- Treat a failed large copy or reload as a release-gate failure.
- Preserve the known-good release and the Pages checkout metadata when promoting a candidate.
- Record import, recovery, preview and platform gaps that remain.
