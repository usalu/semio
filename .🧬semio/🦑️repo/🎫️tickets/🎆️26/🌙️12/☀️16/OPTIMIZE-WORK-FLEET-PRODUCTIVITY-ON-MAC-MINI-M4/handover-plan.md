# Handover plan (phase 1, read only)

Order: g1-m03, g1-m21, g1-m10, g1-m17. Saved copies refreshed at 20:07 with `unpublished-refresh.py`; newest version per path (repo list, whole tree, newer list). Planner: `handover-plan.py`, renderer: `handover-report.py`. Nothing was written to the tree.

## Rules applied

- Excluded until after the install: all of 🧰️framework/🛍️products/🦑️repo (includes 🎛️dashboard) and 🧰️framework/🔨️modules, root files, workspace crate manifests (Cargo.lock), every module root of a crate that `cargo metadata --no-deps` shows as a path dependency (transitively) of those crates, and every TS/MJS file reached by relative imports from non-test install code. A set (same module directory, or same ticket) with any such file is excluded as a whole.
- Clash: the live file differs from the worker file and from the newest fleet version before the worker saved it (or no such base exists and a fleet file is present). Clashes are listed even where the path is inside the install.
- Ignored: generated files, logs, `.jsonl`, `__pycache__`, the OPTIMIZE ticket summary.md. Files that the fleet deleted. Files whose live sha already equals the worker sha are not repeated.

## Numbers

| worker | landable sets | landable files | excluded (install) | clashes | already in fleet | fleet-deleted | ignored |
|---|---|---|---|---|---|---|---|
| g1-m03 | 2 | 4 | 133 | 74 | 121 | 0 | 1 |
| g1-m21 | 3 | 3 | 70 | 28 | 17 | 0 | 1 |
| g1-m10 | 2 | 3 | 26 | 11 | 9 | 0 | 0 |
| g1-m17 | 4 | 10 | 23 | 14 | 18 | 0 | 1 |

## Landable sets

### g1-m03

- set `REPO-RUST-CONTROL-PLANE-END-TO-END` (1 files)
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/dec20-control-plane-status-brief.md` 9f2a2daf 12-20 20:53:48 changed
- set `UNIFY-FLEET-DASHBOARD-MODES-AND-NATIVE-APPS` (3 files)
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/UNIFY-FLEET-DASHBOARD-MODES-AND-NATIVE-APPS/console-browser.cjs` 583e5c1b 12-20 19:22:58 new
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/UNIFY-FLEET-DASHBOARD-MODES-AND-NATIVE-APPS/integration.cjs` 7c28b5ee 12-20 19:16:34 new
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/UNIFY-FLEET-DASHBOARD-MODES-AND-NATIVE-APPS/🎫️ticket.json` 13a80752 12-20 18:48:40 new

### g1-m21

- set `SHOOTING-PLUGIN-END-TO-END` (1 files)
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END/wgpu-mounted-raster-recovery.md` 0fa84d4d 12-20 19:46:48 new
- set `GENERATED-RECORD-CODECS-WITH-ROUND-TRIP-LAWS-AND-A-FIRST-OPEN-SPEED-FLOOR` (1 files)
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️28/GENERATED-RECORD-CODECS-WITH-ROUND-TRIP-LAWS-AND-A-FIRST-OPEN-SPEED-FLOOR/stage-grant-record/tree/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💾️grant-record/🤖️generated/🟦️.ts` e9232e1b 12-17 12:09:04 new
- set `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/·` (1 files)
  - `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/Cargo.toml` cd19db70 12-20 18:06:03 changed

### g1-m10

- set `DRAW-PLUGIN-END-TO-END` (1 files)
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-end-to-end-dec20.md` 408f75aa 12-20 20:28:06 changed
- set `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/📜️formats/·` (2 files)
  - `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/📜️formats/📦️packages/🦀️rust/Cargo.toml` bd1c1e50 12-20 18:09:27 changed
  - `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/📜️formats/🦀️.rs` a1c05b73 12-20 18:09:27 changed

### g1-m17

- set `LAYOUT-PLUGIN-END-TO-END` (2 files)
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/LAYOUT-VERIFICATION-20261220.md` 3863488e 12-20 20:25:07 changed
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/SETTLED-COMPONENT-LOG-ARCHIVE-20261220.md` 731a7e69 12-20 20:25:22 new
- set `FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION` (6 files)
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H105/stage4-uploader-spill/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧪️tests/💧️spill/🟦️.ts` 7b7a334d 12-04 01:36:56 new
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H105/stage4-uploader-spill/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts` a995b567 12-04 01:36:56 new
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/R25/new/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🧪️tests/🪟️publication-window/🟦️.ts` a742633d 12-04 01:36:56 new
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/R30/payload/base/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/♻️retirement/🧬️schema/🔣️.json` 00d55c66 12-04 01:36:56 new
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/R45/new/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🌐️remote-exchange/🧪️tests/🧹️lost-leaves/🟦️.ts` dadce143 12-04 01:36:56 new
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/R5/new/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🗓️scheduling/🧪️tests/🧭️boundary/🧬️schema/🔣️.json` a96ee8d0 12-04 01:36:56 new
- set `GENERATED-RECORD-CODECS-WITH-ROUND-TRIP-LAWS-AND-A-FIRST-OPEN-SPEED-FLOOR` (1 files)
  - `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️28/GENERATED-RECORD-CODECS-WITH-ROUND-TRIP-LAWS-AND-A-FIRST-OPEN-SPEED-FLOOR/stage-grant-record/tree/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💾️grant-record/🤖️generated/🟦️.ts` e9232e1b 12-04 01:36:59 new
- set `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/·` (1 files)
  - `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🖼️frame/👥️batch/🔺️output/🦀️.rs` 14915856 12-20 18:17:01 changed

## Excluded until after the install

### g1-m03

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/warden-admission.test.ts` 90451722 (install tree)
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts` dbc0ab19 (install tree)
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📖️process/🟦️.ts` 685752de (install tree)
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/📖️state-skew/🟦️.test.ts` 9facf895 (install tree)
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🛡️warden-hold/🟦️.ts` 5b590048 (install tree)
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️tests/📊️native-progress/🧫️fixtures/typed-receiving.json` 73b913fd (install tree)
- `🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️state/🦀️.rs` 5ab7fc2b (install tree)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/serving.ts` ecb1d8ef (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧪️tests/serving.json` f415ebb5 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧪️tests/serving.test.ts` 43ed34d1 (crate/module dependency of install)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs` 98499d15 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🔖️version/🦀️.rs` b4282f10 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/README.md` c54c51c2 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/⌨️usage/🦀️.rs` 99ccb532 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/README.md` feef9e22 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/cases.json` 3397800a (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/contract.json` ca90844c (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/control.rs` 99d4c436 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/host.rs` cc0ce61a (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/host/linux.rs` 40a8673d (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/host/macos.rs` b41ed910 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/host/windows.rs` 7f53c217 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/http.rs` 6ff1ed74 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/index.html` a8d6ad5b (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/journal.rs` a0a8a599 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/mod.rs` 654f3a2f (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/terminal.rs` dc0a465e (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/tls.rs` 2166667f (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📦️packages/🦀️rust/Cargo.toml` 67beceb3 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/.gitignore` 90164202 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/Gradle.ts` 4be9c711 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/app/build.gradle.kts` a772fbee (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/app/src/main/AndroidManifest.xml` da4e6b24 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/app/src/main/java/fleet/Fleet.kt` c98758b1 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/app/src/main/java/fleet/FleetActivity.kt` ac9d3765 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/app/src/main/res/values-de/strings.xml` c37390a0 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/app/src/main/res/values/strings.xml` d1bcc15b (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/app/src/test/java/fleet/ContractTest.kt` 3e828776 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/gradle-distribution.json` 4decd982 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/gradle.properties` 531b9ff1 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/android/settings.gradle.kts` f059bce8 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/ios/.gitignore` e5823609 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/ios/Dashboard.swift` af541343 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/ios/Fleet.swift` 31caa9cb (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/ios/Fleet.xcodeproj/project.pbxproj` e52859d9 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/ios/Fleet.xcodeproj/xcshareddata/xcschemes/Fleet.xcscheme` 0840d439 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/tests/Contract.swift` ff1252a6 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/tests/expected.json` 4be07d00 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/tests/state.json` f8774984 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/📋️project.json` 2789005c (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/📜️script.ts` 41047e4c (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🦀️.rs` 1134dcff (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/host-telemetry.json` 7b16c8ca (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/identity_macos.rs` f82f7fbb (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🧪️tests/identity.json` 76093b44 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/authored-progress.json` 1857f484 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/authored-progress.test.ts` f428d48a (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/plan-handoff.json` b57b3b5f (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/plan-handoff.test.ts` 65432091 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/production-preflight.json` b1e5f01c (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/production-preflight.test.ts` e2ee329b (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/🟦️.ts` b404af3c (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📊️backing/🟦️.ts` bde2fd62 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📊️backing/🧪️tests/🔣️.json` 769b7fde (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📊️backing/🧪️tests/🟦️.test.ts` cbfbab43 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📊️backing/🧬️schema/🔣️.json` 306ff97f (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts` 4a7c4716 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧪️tests/release-preflight.test.ts` b714ef8f (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/retained-check.json` f132058c (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/retained-check.test.ts` 7bbb4956 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧰️native/🟦️.ts` f4c488fb (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts` 25dc7f59 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts` a50d5904 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔐️compiler-delivery/🟦️.ts` f216ec77 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/📜️entry/delivery-fixture.rs` ed92eaef (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/📜️entry/delivery.test.ts` 9448d3bb (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/mcp-catalog-stage.ts` afc83596 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🧪️tests/compiler-birth.tsv` 447d4ed8 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🔣️stall.json` e964a142 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🔣️warden.tsv` a31ecbe9 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧰️native-helpers/🟦️.ts` afc26b86 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/✈️flight/🦀️.rs` eac5eac6 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🤝️release/🧪️tests/🐍️oracle.py` 1ec625cf (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🤝️release/🧪️tests/🔣️.json` 162f8309 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🤝️release/🧪️tests/🦀️.rs` 77ad51bb (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🔌️keep-alive/📤️request-extent/🟦️.ts` 460fbd50 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🔌️keep-alive/📥️response-limit/🟦️.ts` 5e10d964 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🔐️sealed/🟦️.ts` 91d606b3 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🖥️server/🧪️tests/demand-authorization.json` 7d658723 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🖥️server/🧪️tests/demand-authorization.test.ts` 641c62be (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗄️content/🟦️.ts` 70fbbdee (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/📣️demand/🟦️.ts` ddf77778 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📦️artifacts/📤️publication/🟦️.ts` 40c535dc (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📦️artifacts/🟦️.ts` 73e46b71 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/exact-rust-authority.test.ts` 99c0cb60 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/artifacts.json` 61f751ea (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/artifacts.test.ts` 4f96e371 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/sealed-receive.json` a7cf412f (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/sealed-upload.json` 764f28f4 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/sealed-upload.test.ts` 278b88b7 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/stream-download.json` 0a0d5d23 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/stream-download.test.ts` 49516724 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/stream-upload.json` ecffcd22 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/stream-upload.test.ts` af891b04 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🧪️tests/demand-report.json` 3c4ea62a (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🧪️tests/🟦️.ts` 064ae2cf (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️agent/🎟️lease/🟦️.ts` b6071440 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/💔️silence/🟦️.ts` 46ab0957 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/🎟️lease/stop-transfer.json` a1b5eeb3 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/🎟️lease/stop-transfer.test.ts` 4b351d91 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/📣️demand-policy/🔣️.json` a774a589 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/📣️demand-policy/🟦️.ts` bb05bacf (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🔭️named-exports/on-demand.json` 59337ea5 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🔭️named-exports/🟦️.ts` c39d1756 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🪟️windows/🔌️abi/🦀️.rs` a1f56d0a (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🚀️start/🔣️.json` faa5f2cd (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🚧️consent-blocked/identity-collection.json` 26a068cc (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🩺️status-native/🦀️.rs` 3f3bc59c (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/🦀️.rs` 054bf9a0 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/📡️live/🦀️.rs` b5ec5e40 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🔌️context/🦀️.rs` 2a9677e6 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🧪️tests/🦀️.rs` 3a73de29 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🧪️tests/🟦️.ts` 53876744 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🧪️tests/🦀️.rs` f652c83e (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/📸️retained/🚚️transport/🚦️qualification/🟦️.ts` 084fdaf4 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧮️task-model/🔎️module-references/🟦️.ts` 3ff3c898 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🟨️status.mjs` b2cb5215 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💽️engine-persist/🦀️.rs` dc87ba88 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/📸️checkpoint/🦀️.rs` 7296da65 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/🧪️tests/🦀️.rs` c5df9e13 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/🧬️schema/🔣️.json` 3ffcf162 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📇️book/📥️load/🦀️.rs` 29515d22 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📇️book/🧪️tests/🦀️.rs` a87e0f85 (install tree)

### g1-m21

- `🧰️framework/🔨️modules/🌱️value/📝️shared-utf8/🦀️.rs` 94ab74fc (install tree)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️owned-growth/📨️delivery/🦀️.rs` 3d46d959 (install tree)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️owned-growth/📨️delivery/🧪️tests/🔣️.tsv` 5cdcf508 (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/📨️messages/♻️retire/🧪️tests/🦀️.rs` 63654f95 (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🎯️target/🦀️.rs` b99c64ea (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/📋️list/🦀️.rs` f60c21f4 (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/📝️text/🦀️.rs` 9713afe3 (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🔢️number/🦀️.rs` 67825d51 (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🔤️utf8/🦀️.rs` d6dfe2e9 (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🦀️.rs` 3e7d6ea7 (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🧩️parts/🦀️.rs` 93e14e1a (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🧪️tests/🧭️composition/🦀️.rs` 3ac5bb4a (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🧪️tests/🪧️details/🦀️.rs` c1388ebb (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🧭️segments/🦀️.rs` d6f29c17 (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🧵️message/🦀️.rs` e6ca75b5 (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🧿️owned-target/🦀️.rs` d42d0197 (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🪪️slot/🦀️.rs` 8863ec43 (install tree)
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/Cargo.toml` b9ad7483 (install tree)
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🖼️raster-finalizer/🦀️.rs` 0f9627c5 (install tree)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/📦️component-models/⏳️catalog-stage/🧪️tests/🔣️.json` 271927ea (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎨️scene-canvas2d/📦️packages/🦀️rust/Cargo.toml` c6445c8c (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎭️scene-state/📦️packages/🦀️rust/Cargo.toml` 6316a7b0 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎭️scene-state/🦀️.rs` ee52e0b6 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🙋️agent-elements/📦️packages/🦀️rust/Cargo.toml` e5005154 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚰️shell-frame-pumps/📦️packages/🦀️rust/Cargo.toml` eefb4847 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🤝️contracts/📥️lifted/🗃️scene-state/🧪️birth.json` 91b83088 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🤝️contracts/📥️lifted/🗃️scene-state/🧪️birth.rs` d54d4d08 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🤝️contracts/📥️lifted/🗃️scene-state/🪣️birth.rs` 5cd3c54e (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🤝️contracts/📦️packages/🦀️rust/Cargo.toml` 4a445698 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📮️mailbox-impl/⏳️pending-work-deadlines-and-spawns/🦀️.rs` d4edcca8 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📮️mailbox-impl/📥️renderer-asset-steps/🦀️.rs` c0e1ebfa (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/🧯️surface-state-and-retirement/🦀️.rs` 88f4b131 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/📦️packages/🦀️rust/Cargo.toml` e39b82d4 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/📨️offer.rs` c17abd50 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/📨️raster-data.rs` f5555360 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/🚦️pressure.rs` 7a0dd500 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/🛤️decode.rs` 47315699 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/🦀️.rs` 53ef8d9b (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/🧩️codec.rs` 46545a2b (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/🧪️tests/raster-data.json` 308b5faf (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/🧪️tests/ready-cache.json` ee90da91 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/🧾️ready.rs` aba83d00 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/🪣️slot.rs` 918c545a (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/🪪️checked.rs` 90b7fd40 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️escaped-source.rs` 5c808b89 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🦀️.rs` 322fa6a4 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🪪️row.rs` 0eea809b (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🪪️surface.rs` 5e93f894 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-raster-frame-cost/🦀️.rs` d1c44ba4 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🖼️mounted-raster.rs` 8ea3b95a (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs` 42939f43 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🧪️tests/🔣️mounted-source.json` 3a7b7879 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🧾️mounted-parser.rs` 67f334c6 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🪟️mounted-surface.rs` a82901ce (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🪡️list-delta/🦀️.rs` 4ea1d276 (crate/module dependency of install)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/📦️packages/🦀️rust/Cargo.toml` a5652a71 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔏️signed/🧪️tests/🟦️.ts` c56f9c05 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🟦️.ts` 353a8f08 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/✈️flight/🦀️.rs` 3543519a (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/retained_test.rs` 3d4ac1dd (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🔖️attempt/🦀️.rs` bd78d92a (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/exact-source.json` eba835d7 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/exact-source.test.ts` e9454b0f (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/✅️verified-capture/exact-capture.json` 21e3f497 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/✅️verified-capture/🟦️.ts` e222f6e3 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.d.mts` 3f7eeba1 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs` 611f0d09 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts` 7c1fd6b1 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔐️workspace-lock/🔣️.json` 7697aa2b (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔐️workspace-lock/🟦️.ts` b7feb7ac (install tree)

### g1-m10

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests/🟦️.ts` f1ef11d1 (install tree)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/funded-retirement.test.ts` 1ef091c5 (install tree)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/settled.json` 51a5c39e (install tree)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/settled.test.ts` da94dc75 (install tree)
- `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/📈️progress/release-units.json` 8a69ebf7 (install tree)
- `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/📈️progress/release-units.test.ts` 30bea59b (install tree)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️packages/🦀️rust/Cargo.toml` 44b78f67 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📸️projection/📦️packages/🦀️rust/Cargo.toml` de367eca (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📸️projection/🦀️.rs` bfd4c572 (crate/module dependency of install)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs` 7971ed00 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🧪️tests/🔣️.json` b0d29615 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🪪️session/🦀️.rs` 9ca8d4ba (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔏️signed/🧪️tests/cache.test.ts` 6f9e97ed (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔣️.json` 71c83d60 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/retained-plan-inspect.json` a91c3234 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/retained-plan-inspect.test.ts` 5671a73f (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/🟦️.ts` 04a665f6 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/🧪️tests/playground-capacity.json` 82ea6afe (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/🧪️tests/🟦️.test.ts` dea86b04 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.d.mts` 59125407 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs` cc508c16 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🧪️tests/fingerprint.test.ts` 019e1487 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🧬️schema/🔣️.json` e20faac9 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔒️leases/⌨️command/📦️packages/🦀️rust/Cargo.toml` e059aa96 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/📦️packages/🦀️rust/Cargo.toml` d5047f83 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts` 8db88c9e (install tree)

### g1-m17

- `📜️script.ts` 35d26a05 (root file)
- `🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️uri/📄️paged.rs` c576c4c3 (install tree)
- `🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🎟️uri/🧪️tests/🦀️.rs` 95067eea (install tree)
- `🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️work/🔣️scoped-receiving.json` b1811500 (install tree)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/🧪️tests/🔁️reopen-law/🦀️.rs` cbfb2b58 (crate/module dependency of install)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs` 5e0fe2c2 (crate/module dependency of install)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/🟦️.ts` 51115e28 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/📇️format/🟦️.ts` f1083d6a (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/📇️format/🧪️tests/journal-port.test.ts` e0bd6238 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🚪️entry-sites/entry-owners.json` 37946bf4 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🚪️entry-sites/🟦️.ts` a6a88600 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔐️compiler-delivery/🟦️.ts` dfb7f865 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔐️compiler-delivery/🧪️tests/🟦️.test.ts` d7d899a0 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🤝️layout-browser/📤️launch.ts` c05b3692 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧪️tests/💽️capacity/birth-order.json` 8eab742c (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧪️tests/💽️capacity/birth-order.test.ts` 737ae1dc (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/fleet-parser.json` e61fe363 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/🌲️subtree/🦀️.rs` 7335fa26 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.d.mts` 7e8699e4 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs` 2ea46f53 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🧯️daemons/🟦️.ts` 60aa2bf4 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🧯️daemons/🧪️tests/🐍️oracle/🐍️.py` d311e0f2 (install tree)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🧯️daemons/🧪️tests/🧫️fixtures/🔣️.json` 3cf579ba (install tree)

## Fleet-deleted (not landed)


## Skipped at landing (11)

- g1-m17 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H105/stage4-uploader-spill/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧪️tests/💧️spill/🟦️.ts`: source mirror inside a ticket folder (rule: no source copies in tickets; discovery risk)
- g1-m17 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H105/stage4-uploader-spill/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts`: source mirror inside a ticket folder (rule: no source copies in tickets; discovery risk)
- g1-m17 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/R25/new/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🧪️tests/🪟️publication-window/🟦️.ts`: source mirror inside a ticket folder
- g1-m17 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/R30/payload/base/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/♻️retirement/🧬️schema/🔣️.json`: source mirror inside a ticket folder
- g1-m17 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/R45/new/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🌐️remote-exchange/🧪️tests/🧹️lost-leaves/🟦️.ts`: source mirror inside a ticket folder
- g1-m17 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/R5/new/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🗓️scheduling/🧪️tests/🧭️boundary/🧬️schema/🔣️.json`: source mirror inside a ticket folder
- g1-m17 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️28/GENERATED-RECORD-CODECS-WITH-ROUND-TRIP-LAWS-AND-A-FIRST-OPEN-SPEED-FLOOR/stage-grant-record/tree/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💾️grant-record/🤖️generated/🟦️.ts`: source mirror inside a ticket folder (rule: no source copies in tickets; discovery risk)
- g1-m17 `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🖼️frame/👥️batch/🔺️output/🦀️.rs`: held: crate not in any layout target and no before/after compile possible
- g1-m10 `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/📜️formats/📦️packages/🦀️rust/Cargo.toml`: held: gltf workspace Cargo.lock out of date before landing, no before/after test possible
- g1-m10 `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/📜️formats/🦀️.rs`: held: same as the formats Cargo.toml
- g1-m21 `GENERATED-RECORD-CODECS…/stage-grant-record/tree/…/🤖️generated/🟦️.ts`: source mirror inside a ticket folder

## Why landable counts moved between plan (33/20/12/28) and landing (30/19/12/27)

- g1-m03, 3 files, state changed but absent from the live tree, so only the fleet deleted them: `UNIFY-FLEET-DASHBOARD-MODES-AND-NATIVE-APPS/console-browser.cjs`, `integration.cjs`, `🎫️ticket.json`.
- g1-m21, 1 file, same reason: `SHOOTING-PLUGIN-END-TO-END/wgpu-mounted-raster-recovery.md`.
- g1-m17, 1 file, same reason: `LAYOUT-PLUGIN-END-TO-END/SETTLED-COMPONENT-LOG-ARCHIVE-20261220.md`.
- The first plan counted them landable because it only looked at journal delete events; the rule was corrected before landing.
- g1-m17 clashes 13 to 11: `🔭️remote-operation/📐️policy/🟦️.ts` and `🧬️schema/🔣️.json` (install tree) were re-saved by the worker after the 20:17 refresh on top of the fleet version, so they are no longer clashes but excluded as install files.
