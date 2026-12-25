# Runs waiting for the end of the 1223e link (collected 2026-12-23, none has run)

Order: energy component slot, then the quiet window for the benchmark, then the rest.

## bim-perf
- Benchmark, needs a quiet machine: `bash "<T>/regions-turns-1223-benchmark.sh"` (-j1)
- TypeScript, below `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`: `🧪️tests/🎞️window-frame-render-isolation/🟦️.tsx`, `🧪️tests/🎛️app-navbar/🟦️.tsx`, `🧱️elements/🛠️ShellHelpers/⏪️time-travel/🧪️tests/🕰️history-body/🟦️.tsx`
- TypeScript, below `🧰️framework/🔨️modules/🖱️ui`: `🧱️elements/📐️Layout/🧪️tests/🧩️component/🟦️.tsx`, `🧱️elements/🎛️ToggleGroup/🧪️tests/🧩️component/🟦️.tsx`, `🎨️styling/🧪️tests/🧩️suite/📐️geometry/🟦️.ts`
- Rust: edit_cost, demand, refresh-scope, incremental, inference engine and view-model laws
- Later, once the present changes compile: model-graph incremental and demand tests, value native-decode laws. `decode-fused-1223.patch`: apply its three test files first; corpus and cancel must pass unchanged, both count laws must fail; then the patch

## bim-live
- `cargo check` of the live workspace, then `infer-bim-1-ramps` and its other tests

## bim-browser
- `repo typecheck` of the merged ShellHost files, unit tests of the merged parts

## TypeScript check after the 14:43/14:44 restore (restore-shell-1443)
- `tsc --noEmit` over the touched files ran; left: `restartPlugin` missing in the label type (📚️I18n), `uninstallPlugin` in the Pick of registers-and-context-menu (both in HEAD already), `renameCurrentDocument` missing in the `documentTransferRef` type (🧩️shell-core-state, documents work).
- Unit tests of dialog-origin, shell-option-locks and World3dHost component once `🧭️TiledMapHost/🔎️place-search` exists.
- `📜️declaration/🎞️media/🦀️.rs`: lost version has `notices: Vec<String>` / `with_notices`, live has `report` / `with_report`; bim-live to decide.

## TypeScript check of the shell document wiring (findings 19-22)
- Below `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, not type-checked: `🏛️ShellHost/🟦️.tsx`, `🏛️ShellHost/🔶️core/🟦️.tsx`, `🏛️ShellHost/📤️document-transfer-tabs/🟦️.tsx`, `…/🔶️scope/🟦️.tsx`, `…/🔸️document-transfer-ref/🟦️.tsx`, `🏛️ShellHost/🎮️focus-and-input/⌨️registers-and-context-menu/🟦️.tsx`, `🏛️ShellHost/🗂️local-documents/🟦️.ts`, `…/🧪️tests/🧷️shell-wiring/🟦️.tsx`, `🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts`

## bim-features (new crates of the model workspace; add their member lines from registry-rows-1223.md first; smallest first)
Run from the model workspace (`✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`):
- `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-s-artifact-bim-model-hatch`
- `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-s-artifact-bim-model-sun`
- `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-s-artifact-bim-model-calculated-columns`
- `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-s-artifact-bim-model-sheets-dxf`
- `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-s-artifact-bim-model-ifc-styles`
- `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-s-artifact-bim-model-ifc-quantity-check`
Python oracles of the same crates are listed in the built-1223-*.md reports.

Apply order live: decode-fused, one-plan, option-scope-deferred, probe-no-clone, scene-lane-arm.
Apply order `~/.frz/bim-1223e`: decode-fused, outliner-zones, one-plan, probe-frz, scene-lane-arm, option-scope-frz.
Test crates over the size limit (`bim-model-v1`, `dispatch-context`, `bim`, `gestures-tests`) are being split by `bim-perf` in `~/.frz/tests1223`; until then the scene-lane and area-probe laws cannot run.

# Steps into live, each with its own check
0. First of all, right after the link: blocker g1-m15-427, a failed later load must never let a save replace the archive (`bim-perf`). `load-failed-no-overwrite-1223-react.patch`: tests `folder-read-back`, `unloaded-document`, `folder-archive-owner` must fail without and pass with it, also document-observer, document-status, document-size, tsc; then into live. Directly after it `load-failed-no-overwrite-1223-wgpu.patch` (only wgpu shell crates). The generation on the wire comes with the framework batch. Not the old combined patch.
1. First check of the restored live tree (`bim-live`), fix all errors
2. History id guard and copy without history (`bim-perf`), in this order: `history-id-guard-1223`, `split-durable-group-1223`, `history-copy-1223`; nothing is saved that does not open again. Then `import-offset-notice-1223` (dropped site offset on IFC import, `bim-live`), and directly after it the length unit of IFC files: today the import never reads it, a millimetre file comes in 1000 times too large; patches in this order: `import-offset-notice-1223`, `ifc-units-1223`, `ifc-units-spatial-for-features`; the frozen version `ifc-units-1223e.patch` is the first patch of 1223f, applied only once 1223e is compiled
3. Test crate split (`bim-perf`, `split-tests-1223.patch`) If 1223e (step 4) goes in first, use `split-tests-1223-after-converge.patch` instead. Both need the rows and lock entries from `registry-rows-1223.md`. Then room in the crate `bim` (851 bytes left in its test target).
4. First the split of `entities` as a patch of its own (`bim-features`), then underlays and the rest of 1223e, once the component has compiled (`bim-live`, `converge-1223e-0` to `-4`), with the crate splits made for it on 23 December Chain of 22:05: `entities-split-live-1223.patch`, then `converge-1223e-0` to `-4` (coordination and `incremental-tests` split included), with `patch -p1`, in one go with rows, members and lock entries. Do not apply `entities-split-after-1223e.patch`, it is folded in. `converge-4` was regenerated at about 22:17 with the lock repair in it; do not apply `converge-1223e-lock-fix.patch`. Whole chain dry-run on a fresh live copy without rejects. Then `split-tests-1223-after-converge`, `room-bim-1223`.
5. Splits of entities, inferences, coordination (`bim-features`), adapted to step 4
6. Registry rows and the new crates
7. Schema 1223 with all mirrors. Condition: the editor command that hides a category uses the new per-row mutation in the same step (the old list of hidden categories is gone), and a test hides and shows a category in plan, section and 3D
8. Speed patches in the order above
9. Geometry far from the origin (`bim-live`): `predicates-shared-1223` (circle test, norm section mesh), `regions-origin-1223` (rooms, booleans), then the centroid and area formulas; law: the same house at the origin and at 2,600,000 / 1,200,000 Patches: `regions-origin-1223`, `large-coordinates-shared-1223`, the `-bim` part after features; `large-coordinates-1223-framework` goes in before, with the framework batch. Then a scene origin for the 3D view (positions are f32 and absolute today, 25 cm jitter at 2,600,000).

## Transfer notice "Retry" after a guest restart (TypeScript; unit tests green; NOT type-checked: the one tsc run was ended by the coordinator and gave no result)
Root: 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine
- 🧱️elements/🏛️ShellHost/🚑️guest-recovery/🟦️.ts
- 🧱️elements/🏛️ShellHost/🚑️guest-recovery/🪝️hook/🟦️.tsx
- 🧱️elements/🏛️ShellHost/🚑️guest-recovery/🧪️tests/🔁️notice-retry/🟦️.tsx (new)
- 🧱️elements/🏛️ShellHost/🚑️guest-recovery/🧪️tests/🖱️shell-restart/🟦️.tsx
- 🧱️elements/🏛️ShellHost/🚑️guest-recovery/🧫️fixtures/🪦️successor-chains/🔣️.json (new)
- 🧱️elements/🏛️ShellHost/🚑️guest-recovery/🧬️schema/🪦️successor-chains/🔣️.json (new)
- 🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx
- 🧱️elements/🏛️ShellHost/🍞️transient-notice/🟦️.tsx
- 🧱️elements/🐚️Shell/🗃️state-shapes/🟦️.ts
- 🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts
- 🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts

## bim-browser, unchecked: the `tsc` run of 20:24 (pid 17118) was ended and gave no result
- One run over everything changed for findings 58 to 61: `🏛️ShellHost/{🚑️guest-recovery,🔁️contributions-refresh,🧩️shell-core-state,📨️window-invocation,🏁️operation-settle,⏳️document-load-gate}` and the files of the Retry fix.

## 3D view: soft shadows and render quality (not type-checked)

Root `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`:
- `🧱️elements/🌐️World3dHost/🟦️.tsx`
- `🧱️elements/🌐️World3dHost/☀️lighting/{🟦️.ts,💡️scene/🟦️.tsx}` (new)
- `🧱️elements/🌐️World3dHost/🎚️render-quality/{🟦️.ts,🎛️control/🟦️.tsx}` (new)
- `🧱️elements/🌐️World3dHost/🧫️fixtures/{☀️lighting.json,🎚️render-quality.json}` (new)
- `🧱️elements/🌐️World3dHost/🧪️tests/{☀️lighting/🟦️.ts,🎚️render-quality/🟦️.tsx}` (new)
- `🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` (two suites added)

Ticket: `browser-acceptance/unit-without-place-search.config.ts` (runs the World3dHost suites while `🧭️TiledMapHost/🔎️place-search` is missing; needs `browser-acceptance/🗑️generated/place-search-stub.ts` containing `export {};`, run with `VITEST_CONFIG=<absolute path of that config>`).

# Later, needed before "production-ready" can be said
- Documents above 8 MiB (content plus history): paged opening as designed in `large-documents-1223.md`, first the measurement (2,000, 10,000 and 20,000 edits), then steps (c) to (e). Until then the guard of `1223e/0b` to `0e` warns from 75 % and never overwrites a state that opens with one that does not.
- Limit of 8,192 operation ids per document (same file, decision 11).

## 3D view: edges, glass, batched section cap, tint, shadow flags (not type-checked; unit tests green)

Root `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`:
- `🧱️elements/🌐️World3dHost/🎨️mesh-render/🟦️.tsx`
- `🧱️elements/🌐️World3dHost/🎨️mesh-render/🪟️surface-look/🟦️.ts` (new)
- `🧱️elements/🌐️World3dHost/🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts`
- `🧱️elements/🌐️World3dHost/🎨️mesh-render/🧭️face-orientation/🟦️.ts`
- `🧱️elements/🌐️World3dHost/🧱️instance-layers/🧊️instance-node/🟦️.tsx`
- `🧱️elements/🌐️World3dHost/🧱️instance-layers/🧩️instance-batch-layer/🟦️.tsx`
- `🧱️elements/🌐️World3dHost/📏️modelling/🟦️.tsx`
- `🧱️elements/🌐️World3dHost/🎯️marquee-and-bridges/🟦️.tsx`
- `🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🪟️surface-look.json` (new)
- `🧱️elements/🌐️World3dHost/🧪️tests/🪟️surface-look/🟦️.tsx` (new)
- `🧱️elements/🌐️World3dHost/🧪️tests/📏️modelling/🟦️.tsx`
- `🧪️tests/🧊️world3d-instance-batch-layer/🟦️.tsx`
- `🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` (suite `🪟️surface-look` added)

Open in another change: `🧪️tests/🖱️world3d-interaction` fails (first: `renders exactly one pickable mesh per scene instance`, 3 instead of 2) because the shadow catcher of `☀️lighting/💡️scene` is a third `<mesh>` in the DOM-mocked renderer; with that component stubbed the suite passes 38/38.

## a11y shell matters A1 to A7 (unit tests run; NOT type-checked, not seen in a browser)
Roots: `E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`, `U` = `🧰️framework/🔨️modules/🖱️ui`
- A1-A3: `E/🧱️elements/🗣️Interpreter/{♿️surface-shell/🟦️.tsx (new),🏷️surface-name/🟦️.ts (new),🖼️surface-views/🟦️.tsx,🧪️tests/♿️surface-focus/🟦️.tsx (new)}`, `E/🧱️elements/📐️Canvas2dHost/🟦️.tsx`, `U/🎨️styling/🖌️ui/🎨️.css`
- A4: `U/🎨️styling/{🖌️ui/🎨️.css,🌓️theme/♿️contrast/🟦️.ts,📦️packages/🟦️typescript/🟦️.ts,🧪️tests/🧪️semantic-ink-contrast/🟦️.ts,🧪️tests/🧩️suite/🌗️contrast/🟦️.ts}`, `U/🧱️elements/🐚️ShellScope/🧪️tests/🧩️component/🟦️.tsx`, `U/🧪️tests/🧪️owned-locale-detector-retirement/📦️control-chrome-1/🟦️.tsx`
- A5: `E/🧱️elements/🏛️ShellHost/🍞️transient-notice/{🟦️.tsx,🧪️tests/🟦️.tsx}`, `E/🧱️elements/🏛️ShellHost/📬️artifact-opening/🟠️open-entries/🟦️.ts`
- A6: `E/🧱️elements/🧵️TaskManager/🟦️.tsx`, `U/🧱️elements/{📊️Table,🕸️Diagram,🎬️Scene}/🟦️.tsx`, `U/🧱️elements/🥞️LayeredOverview/🧵️pane/🟦️.tsx`, `U/🧪️tests/♿️reduced-motion/🟦️.ts` (new)
- A7 menu and tabs: `U/🧱️elements/🖱️ContextMenu/{🟦️.tsx,🧪️tests/🧩️component/🟦️.tsx}`, `U/🧱️elements/🎨️Canvas/{⚓️dock/🟦️.tsx,🧪️tests/window-tab-names.test.tsx (new)}`
- A7 language: `E/🧪️tests/♿️language-choice/🟦️.ts` (new), `E/🧪️tests/🔀️surface-switch/🟦️.ts`; below `E/🧱️elements`: `🏛️ShellHost/{🟦️.tsx,📣️replay-refusal,🪪️hub-actor,🔀️surface-switch,🗂️local-documents,🚑️guest-recovery,🚧️agent-replacement-guard,🌱️artifact-creation,🗂️local-catalog,👥️presence-scope/🌐️browser}`, `🏛️ShellHost/{🖱️shell-actions/🧭️input-funnel/🔲️fit-graph,🏁️operation-settle/📥️handoff,📤️document-transfer-tabs/🔸️document-transfer-ref,🎨️theme-driver-settings/🎨️theme-and-driver-state,🚀️plugin-lifecycle/🔄️reload-and-extension-callbacks,🔁️contributions-refresh}`, `🕸️NodeGraph/{🗂️cluster-level/📞️functions,🧩️extension-texts}`, `📐️Canvas2dHost/🧭️navigation`, `📢️announce`, `📌️ChromePanels/⌨️settings-keybindings`, `🎥️VideoRenderHost`, `🖌️Paint2dHost/✍️editing`, `🛠️ShellHelpers/{🧩️extension-lifecycle,🎞️media-import/📣️notices}`, `🔌️PluginRuntime/{🧺️handle-ui-intake/render-fault.ts,🧺️handle-ui-intake/render-fault-cases.json,⏱️command-stall}`
- Test configs: `E/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`, `U/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`
- Unit runner: `a11y-1223-unit.sh renderer|styling|ui <filter>...`
- Open, not run: bun:test files (`🌗️contrast` suite, `render-fault.test.ts`), `repo typecheck`
- Open, World3dHost (owned by the 3D view): in `E/🧱️elements/🌐️World3dHost/🟦️.tsx` name the focused element with its window, `aria-label={useSurfaceNameV1(viewportLabel)}` (hook from `🗣️Interpreter/🏷️surface-name/🟦️.ts`, call it above the early return); German-or-else choices remain in `instance-layers`, `gumball-lock`, `tool-pick`, `marquee-and-bridges`
- Open, language: untitled document name in `📤️document-transfer-tabs/🔶️scope` (bim-converge owns it); en/de casts into typed contracts in `ShellHost` (`InstalledServicePanelV1`, `HubWorkspace`) and `theme-and-driver-state` (`shortcutLocale`); wgpu targets `🚚️browser-frame-transport`, `🌐️browser-host`; the interface locale type itself is `en|de`
- Seen, not mine: `📌️ChromePanels` theme contrast (2 tests fail): `themeContrastBadgeText` reads `passesBodyText`, `themePaintContrastPairs` returns `passes`, so every paint shows a warning; renderer suites importing `🧭️TiledMapHost` fail on the missing `🔎️place-search`; `🖼️canvas footer-chips` bottom-panel position test fails
- Also unchecked: `🌐️World3dHost/🟦️.tsx` (surface name), `📌️ChromePanels/🎨️settings-theme/🟦️.tsx` (contrast badge), their component tests.

## ⌨️ Keyboard cursor, host side (2026-12-23): TS unit tests green (Canvas2dHost 322/322); Rust never compiled or run, TS not type-checked, not seen in a browser
Root `E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`
- TS: `E/📐️Canvas2dHost/{🎯️keyboard-cursor/🟦️.tsx,🟦️.tsx,🗂️layers-session/🟦️.ts,🧭️navigation/🟦️.ts,🧪️tests/🎯️keyboard-cursor/🟦️.ts,🧪️tests/🧫️fixtures/🎯️keyboard-cursor/🔣️.json}`
- Rust (compile, then run the law `the_keyboard_cursor_matches_the_react_law` of the scene-ink-tests crate): `E/🎞️Scenes/🎯️targets/🧊️wgpu/{⌨️scene-input,🎨️scene-render-entry}/🦀️.rs`, `E/🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d/🦀️.rs`, `E/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs`, `E/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/{🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard,🕹️input/⌨️keyboard-and-palette}/🦀️.rs`
- Open: wgpu has no speech for the cursor
- In the combined run: if the suite list still names `🧪️tests/🧰️utility-shortcuts` (engine) or `🖱️ui/🧪️tests/🔤️text-advances` without a file, report it as a blocker with its origin.

## No default language, second pass (2026-12-23; unit tests only, NOT type-checked)
Root `E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`
- `E/🧱️elements/{🏛️ShellHost/{🟦️.tsx,🚪️close-guard,📤️document-transfer-tabs/🔶️scope,🎨️theme-driver-settings/🎨️theme-and-driver-state},📌️ChromePanels/⚙️settings-general,✏️TextEditor,🖌️Paint2dHost/✍️editing/{🔍️zoom,🔄️transform},🛠️ShellHelpers/💾️saved-state/📏️document-size}`
- `E/🎯️targets/⚛️react/🔗️hub-connection-and-spaces/🟦️.ts`, `E/🎯️targets/🧊️wgpu/{🌐️browser-host,🚚️browser-frame-transport}/🟦️.ts`
- Tests: `E/🧪️tests/♿️language-choice/🟦️.ts`, `E/🧪️tests/📨️browser-frame-transport/🧰️transport-test-support/🟦️.ts`; suite line re-added in `E/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` (it had been dropped by another write at 21:18)
- Open: zoom and transform `bun:test` files (Paint2dHost) not run

- Build 1223f: set `SEMIO_FLEET_FETCH=off` if the LAN is still blocked (check the allowed values first): build 136 waited about 5 minutes at 21:20 for the upload of another machine that could not reach it.

## World3dHost merged batching and section-aware selection (2026-12-23, 3D batching agent)

Shell only (TypeScript); no schema, Rust or BIM change. `E/🧱️elements/🌐️World3dHost/`:

- New: `🧱️instance-layers/{🌳️box-tree,🧱️merged-chunks}/🟦️.ts`, `🧱️instance-layers/🧩️merged-layer/🟦️.tsx`, `🧪️tests/🧫️fixtures/🧱️merged-chunks.json`, `E/🧪️tests/🧱️world3d-merged-chunks/🟦️.tsx` (suite line in `E/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`)
- Changed: `🟦️.tsx`, `🧱️instance-layers/{🟦️.tsx,🧩️instance-batches/🟦️.ts}`, `🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts` (crease outline built on first read), `🎯️marquee-and-bridges/🟦️.tsx`, `🎛️marquee-and-gumball/🟦️.ts`, `👆️pointer-and-drop/{🟦️.ts,🔶️active-utility/🟦️.ts,🔸️handle-pointer-up/🟦️.ts}`, `📐️working-plane/🟦️.ts`, `🔐️gumball-lock/🟦️.ts`, `🎯️tool-pick/🟦️.ts`, `📏️modelling/🟦️.tsx` (projected annotations carry `color`)
- Tests changed: `🧪️tests/{🔐️gumball-lock,🎯️tool-pick,📏️modelling}`, `E/🧪️tests/🧩️world3d-instance-batches/🟦️.ts`
- Checked: 36 `world3d` test files, 382 tests pass (`VITEST_CONFIG=<absolute E/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts>`; the place-search stub is no longer needed). Not run: tsc, repo typecheck, browser.

## 3D view: ambient occlusion in the quality levels (2026-12-23; unit tests only, NOT type-checked, shaders never compiled on a GPU)
Root `E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`, `H` = `E/🧱️elements/🌐️World3dHost`
- New: `H/🌘️ambient-occlusion/{🟦️.ts,🎬️scene/🟦️.tsx}`, `H/🧫️fixtures/🌘️ambient-occlusion.json`, `H/🧪️tests/🌘️ambient-occlusion/🟦️.tsx`
- Changed: `H/{🟦️.tsx,🎚️render-quality/🟦️.ts,🎚️render-quality/🎛️control/🟦️.tsx,🧫️fixtures/🎚️render-quality.json,🧪️tests/🎚️render-quality/🟦️.tsx}`, suite line in `E/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`
- Green: ambient-occlusion 5, render-quality 7, world3d-interaction 38, surface-look 22, lighting 7, modelling 47, merged-chunks 17
- Option+letter fix: `🖱️ui/🖥️host/📡️event/🦀️.rs` (`chord_key_v1`) is uncompiled; run its `event-unit` test (reads the same fixture) with the batch.

## Checked, no obstacle: size of the xlsx crates (2026-12-23 22:02)
BIM in live depends on `xlsx-base-calculation`, `-mutations` and `-vocabulary` through its spreadsheet export. They are over the general limit, but within their own rows in `storage.sourceBoundary.unitLimits` of the build policy (`🔣️policy.json`), so blocker g1-m15-425 does not hold by reading. Not yet seen in a build. Later, for a smaller component: separate writing a workbook from mutations and calculation, together with the XLSX session.

## Rule for live (agreed with energy, 2026-12-23 22:07)
Changes to shared framework crates (replication, store, spr, plugin) go in once and together, announced to `Energy plugin production readiness` before, after our link and the first live check. Our batch: `history-id-guard-1223`, `split-durable-group-1223`, `history-copy-1223`, `history-rescue-1223`, with `patch -p1 --binary`. Rechecked at 22:11 after the outside change to replication (`MemberEvent`: a gesture now takes 1 + N identities). The guard reserves 1 + N before the commit since 22:28. Before it goes in: check of the real need at run time, room in the tests of `semio-os-store-engine` (467 bytes left), one reading of all four patches together (`bim-perf`). Order: guard, split-durable-group, copy, rescue.

## Tree row reveal (decided 2026-12-23 22:33)
`tree-window-revealed-1223` is in 1223e, not in live and not in the chain. It goes into live: framework half with the framework batch, BIM half after the chain (`bim-browser` rebases). Until then the decoder of live refuses `revealed` / `revealedRow` from a 1223e component.
- After the link, first (before the type check): `🌐️World3dHost` `section-and-edges.test.ts` plus the section-picking and surface tests; files merged by hand at 22:36 with g1-m16 work (`world3dSectionOutline`, `world3dSectionCapExpression`). Check by reading that outline and cap follow the cut-away filter and are not drawn twice (batched and merged-chunk paths).

## Changed order (2026-12-23 22:43): one check on the combined state
`~/.frz/features1223-r1` holds live, the 1223e chain, test splits, room in `bim` and all features (report `ready-to-compile-1223.md`). After the link it is checked at once, on a clone of the snapshot `~/.frz/ccl`, instead of steps 1, 3, 4, 5, 6 and 7 one after another. What compiles goes into live as one step. Before it: step 0 (no overwriting after a failed load). After it: framework batch (announced), offset notice and units, large coordinates, tree row reveal, speed patches. Slot after the link: first the energy component, as agreed; the check beside it only if the memory allows.

## Framework batch, final order (2026-12-23 22:50, read as a compiler would, not compiled)
`patch -p1 --binary -E -F0`, in one sequence: `history-id-guard-1223`, `split-durable-group-1223`, `history-copy-1223`, `history-rescue-1223`, its rest patch, `large-coordinates-1223-framework`, `regions-origin-1223`, `large-coordinates-shared-1223`. `-E` is needed: one file is emptied and has to go. Rows in `registry-rows-1223.md`. To come: generation on the wire, framework half of the tree row reveal. Announce to the energy session before.

## Compiling while the fleet drive hangs
`SEMIO_UNIT_CACHE_REMOTE=off SEMIO_STAGE_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off`; with little memory also `CARGO_BUILD_JOBS=1 SEMIO_COMPILER_PARALLELISM=1` (`components-138.log`: stood still at `/Volumes/semio-store`; `components-137.log`: rounds ended after 120 s in the queue).

## Handover 2026-12-23 22:55 (usage at 83 %, reset at 01:00; sessions are paused)
Before 01:00 only: link of 1223e (`components-140.log`), then step 0 (React tests and patch, `bim-perf`), then section 1 of `browser-acceptance/run-list-1223e.md` (`bim-browser`).
After 01:00: combined check on `~/.frz/ccx` (`bim-live`); framework batch with load generation as the last history patch and `tree-reveal-framework-1223` at the end, then its generators (`tree-reveal-rebase-1223.md`), then `tree-reveal-bim-1223`; units into `~/.frz/bim-1223e` for 1223f; plan and section views relative to an origin.
Open, to be decided before the batch: the load generation does not cover appended edits; sizes by rough count, check with `source-closure-check.ts` and the policy: `semio-os-mcp-workspace`, `semio-ui-retained-tree-tree`, `dispatch-context` tests (3,991 of 4,000).
