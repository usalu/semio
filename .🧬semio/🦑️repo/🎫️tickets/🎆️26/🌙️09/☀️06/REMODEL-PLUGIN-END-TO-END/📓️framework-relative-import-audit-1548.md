# Framework relative import scan, 1548

The supplied scanner records 58 absent edges, 56 distinct targets: 47 test-to-JSON edges, five test-to-source edges, four production-to-TypeScript edges, and two production-to-JavaScript edges. This is classification of a scan, not proof every edge is in the selected release closure. The previous graph failed on an actor test fixture, showing that a test importer can block owner discovery even without being release runtime code. That actor fixture subsequently reappeared, matching the authenticated peer (see `📓️graph-handover-1511.md`).

The graph `🤖️generated/🔠️types/🟦️.js` reference has a same-stem `🟦️.ts`, so it is a TypeScript `.js`-specifier resolution case. The Flow `🕸️bindings/flow_core.js` has no same-stem TypeScript; the package manifest identifies it as its browser bindings entry and wasm artifact. Its producer/availability is a separate generated-artifact issue, not a JSON fixture. The store `safe-removal.json` is a dynamic import inside a test, so whether graph discovery follows that edge needs actual tool evidence. The 47 JSON edges include editor, world preview, shared ContextMenu, ShellHost and emitter fixtures; a test that is loaded without its exact fixture fails import. Renderer `render-in-shell/🟦️.tsx` has two importers; other missing test helper paths include surface `paint-packages.test.ts` and Interpreter swatches. Production `.ts` targets are owned by separate workers.

The row-action-sweep test expects an array of `{id,args,admitted,merged}` and its own schema, whereas the nearby `🧫️fixtures/🔣️.json` is an object containing `{name,rows,merged}`; they are not interchangeable. No synthetic corpus was created.

Authenticated g1-server reads returned missing for ContextMenu `ownership.json` and `viewport.json`; component-preview `case.json` and `gpu-ranges.json`; continuous-gesture `releases.json` and `owners.json`. A larger 13-path first read timed out after 45 seconds. No peer fixture was restored and no graph was run. Remaining edges were not individually checked on the peer.

The scanner's complete path roster follows (snapshot at 1548; files may subsequently reappear).

## Test JSON

- `🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🎬️canvas/camera-receipt.test.ts` → `🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🎬️canvas/camera-receipt.json` (import-statement)
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧹️row-action-sweep/🧪️tests/🔬️unit/🟦️.ts` → `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧹️row-action-sweep/🧪️tests/🧬️schema/🔣️.json` (import-statement)
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧹️row-action-sweep/🧪️tests/🔬️unit/🟦️.ts` → `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧹️row-action-sweep/🧪️tests/cases.json` (import-statement)
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🎛️search-box/🟦️.tsx` → `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🎛️search-box/matches.json` (import-statement)
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/💬️Dialog/🧪️tests/🧩️component/🔹️shared-border-padding/🟦️.tsx` → `🧰️framework/🔨️modules/🖱️ui/🧱️elements/💬️Dialog/🧪️tests/🧩️component/🔹️shared-border-padding/layout.json` (import-statement)
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📑️Tabs/🧪️tests/🧩️component/🟦️.tsx` → `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📑️Tabs/🧪️tests/🧩️component/focus.json` (import-statement)
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/placement.tsx` → `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/ownership.json` (import-statement)
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/placement.tsx` → `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/viewport.json` (import-statement)
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/📐️panel-fold/🟦️.tsx` → `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/📐️panel-fit/edges.json` (import-statement)
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/shared-border.test.tsx` → `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/scroll-seams.json` (import-statement)
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/group-repress.test.tsx` → `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/group-keys.json` (import-statement)
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪜️Stepper/🧪️tests/🧩️component/🟦️.tsx` → `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪜️Stepper/🧪️tests/🧩️component/presses.json` (import-statement)
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧩️component/🟦️.tsx` → `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧫️fixtures/🪟️pane-geometry.json` (import-statement)
- `🧰️framework/🔨️modules/🚥️boot-progress/🧪️tests/🚪️ready/🟦️.ts` → `🧰️framework/🔨️modules/🚥️boot-progress/🧪️tests/🚪️ready/🔣️.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🌐️browser/🧪️tests/🟦️.test.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/🌐️browser/🧪️tests/safe-removal.json` (dynamic-import)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload.test.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload-progress.cases.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload.test.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload-suppression.cases.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎚️continuous-gesture-lane/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎚️continuous-gesture-lane/releases.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎚️continuous-gesture-lane/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎚️continuous-gesture-lane/owners.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎚️continuous-gesture-lane/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎚️continuous-gesture-lane/angles.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎚️continuous-gesture-lane/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎚️continuous-gesture-lane/readouts.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖱️world3d-interaction/🟦️.tsx` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🖼️picture-publication.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️contributions-push/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️contributions-push/workshop-wire.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧭️command-funnel/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧭️command-funnel/window-ownership.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧭️command-funnel/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️requested-utility/🧪️tests/🙋️author-choice/ownership.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🌫️marquee-abort/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/ownership.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/held-controls.test.tsx` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/held-controls.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🧪️tests/🔬️unit/preview.test.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🧪️tests/🔬️unit/case.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🧪️tests/🔬️unit/preview.test.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🧪️tests/🔬️unit/gpu-ranges.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎬️MediaTransportHost/🧪️tests/♻️lifecycle/🟦️.tsx` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/controls.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️requested-utility/🧪️tests/🙋️author-choice/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️requested-utility/🧪️tests/🙋️author-choice/release.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🧪️tests/🚪️opening-hold/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🧪️tests/🚪️opening-hold/owners.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/⌨️gesture-keys/🟦️.test.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️gesture-keys/input-window.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧰️tool-choice/🧪️tests/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧰️tool-choice/🧪️tests/orders.schema.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧰️tool-choice/🧪️tests/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧰️tool-choice/🧪️tests/orders.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/🪝️port.test.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/editor-targets.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/🟦️.test.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧫️fixtures/🪟️pane-retirement.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/candidate-dependencies.test.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/group-suppression.cases.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/👕️canvas-presence/🧪️tests/🔬️unit/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/👕️canvas-presence/🧪️tests/🔬️unit/active-tools.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🎯️keyboard-cursor/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎯️keyboard-cursor/meta.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🎯️keyboard-cursor/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎯️keyboard-cursor/windows.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/manifest-publication.test.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/manifest-withdrawal.cases.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🖊️editing/🟦️.tsx` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🧫️fixtures/🗂️class-legend/🔣️.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏯️tool-run-window/🧪️tests/🧩️component/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏯️tool-run-window/🧫️fixtures/run-chord.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🧪️tests/🧩️component/window-search-commands.test.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🧪️tests/🧫️fixtures/window-search.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🥾️prerequisite/🧪️tests/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🥾️prerequisite/🧪️tests/🧫️fixtures/🥊️contention/🔣️.json` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🥾️prerequisite/🧪️tests/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🥾️prerequisite/🧪️tests/🧫️fixtures/🥊️contention/🧬️schema/🔣️.json` (import-statement)

## Test helper source

- `🧰️framework/🔨️modules/🗺️surface/🧪️tests/🧩️suite/🟦️.ts` → `🧰️framework/🔨️modules/🗺️surface/🧪️tests/🧩️suite/paint-packages.test.ts` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/♿️action-argument-gate/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🐚️render-in-shell/🟦️.tsx` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖱️world3d-interaction/🟦️.tsx` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️picture/🪝️request/🟦️.ts` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪪️window-action-panel/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🐚️render-in-shell/🟦️.tsx` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎨️swatches/🧪️tests/🔬️unit/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎨️swatches/🟦️.tsx` (import-statement)

## Production source

- `🧰️framework/🔨️modules/🗜️deflate/🎒️zip/📚️bundle/🟦️.ts` → `🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🧵️stream/🟦️.ts` (import-statement)
- `🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts` → `🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/📸️capture/🟦️.ts` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️picture/🟦️.tsx` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️picture/🪝️request/🟦️.ts` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🪝️port/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🪝️port/editor-targets.ts` (import-statement)

## JS references

- `🧰️framework/🔨️modules/🕸️graph/🤖️generated/🟦️.ts` → `🧰️framework/🔨️modules/🕸️graph/🤖️generated/🔠️types/🟦️.js` (import-statement)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/📦️packages/🦀️rust/🟦️.ts` → `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/🕸️bindings/flow_core.js` (import-statement)
