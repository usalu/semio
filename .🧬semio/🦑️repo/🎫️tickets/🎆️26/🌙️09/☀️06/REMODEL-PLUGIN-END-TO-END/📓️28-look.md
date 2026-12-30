# 👀️ Look: six defects seen at 1024x768, 28 December 2026

## Findings and fixes

1. **Figure lying and small.** The sample `figure.glb` is correct Y-up glTF (height on Y, 0.006 to 1.173); it needs no change. No glTF reader of the remodel plugin converted axes, while the panel's mesh-file export already wrote Y-up GLB, so a round trip was broken too. `gltf_to_world` / `world_to_gltf` (`(x,-z,y)` / `(x,z,-y)`) now run in file import, `export-model` GLB and the two glTF (de)serializers. OBJ, STL, PLY, LAS, DXF and DWG keep file coordinates. Not changed: the internal `mesh:out` media port stays in world coordinates, because other plugins' GLB mesh ports read it without conversion.
2. **Camera did not frame.** Two causes. (a) The web shell's auto-fit ran on the canvas's default camera before the rig camera replaced it: the stored pose said "fitted" (target `[0.03,0.59,0]`) and the screen still showed `[4,-4,3]`. The fit is now owed again on a new camera object. (b) The plugin's fit revision hashed the bounds, so every growth of a running reconstruction forgot that the person had moved the camera. It now identifies the subject (the imported mesh, else the streams).
3. **Reconstruction not upright.** Ground detection ran only from the Align panel. A run now appends the placement before its commit, when the document has no placement yet and no control points. Without a dominant plane nothing changes; "Detect ground" stays in the panel. A later run does not replace a placement that is already there.
4. **Dock tabs over mode tabs.** (a) P's open-panel tab strip did not shrink (350 px in a 300 px panel); L's wrapping strip was ported to P. (b) In P and L the navbar's scroll rail ignored open panels and ran under the dock ("Capture" hidden); it now starts after the panel.
5. **Actions menu.** No per-state availability exists between plugin and shell. `importAbort` (the host sends it itself on cancel) and verbs that need cameras, a mesh or a cloud are no longer listed in the Actions menu or command palette. The Align panel (with its reasons), the Cameras window option, the face utility and the key bindings still offer them. What is left in the Model window's menu are the selection verbs; a state-ordered menu would need a new plugin-to-shell lane.
6. **Broken "g".** Not reproduced: in Chromium at 1x the "g" of all three "Region" rows is identical and complete (Anta 400, 11.2 px, no transform, opacity or filter on any ancestor). No change.

## Changed files

Plugin, identical edits in R and L, below `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/`:

- `🚪️io/🦀️.rs`, `🚪️io/🔀️exchange/🦀️.rs`, `🚪️io/🔎️preview/🦀️.rs`
- the glTF `🧩️deserializers` and `🧵️serializers` leaves below `🚪️io/📥️import` and `🚪️io/📤️export`
- `🚪️io/🧪️tests/🔀️exchange/🦀️.rs`, `🚪️io/🧪️tests/🧫️fixtures/🔀️exchange.json`, `🚪️io/🧪️tests/🌳️scene-graph/🦀️.rs` (also called a function that no longer exists), `🚪️io/🧪️tests/🗿️textured-mesh/🦀️.rs` and new `🎯️framing.json`
- `✏️editor/📜️manifest/🦀️.rs`, `✏️editor/🧪️tests/🔬️unit/🦀️.rs`, new `✏️editor/🧪️tests/🧫️fixtures/🫥️context-verbs/🔣️.json`
- `✏️editor/🧵️reconstruction-session/`: `🦀️.rs`, `🏃️run-job/🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml` (mut-params moved from dev-dependency to dependency), `🧪️tests/🔬️unit/🦀️.rs`

Web shell, P and L:

- `…/🧱️elements/🌐️World3dHost/`: `🔭️scene-schema/🟦️.ts`, `🎨️mesh-render/🟦️.tsx`
- `…/🧪️tests/🎥️world3d-camera-framing/`: `🟦️.ts`, new `🎥️rig-swap.json`
- `🧰️framework/🔨️modules/🖱️ui/`: `🧱️elements/🔝️Navbar/` (`🟦️.tsx`, new `rail.test.tsx`, `rail.cases.json`), `🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`
- P only (port of L): `🔨️modules/🎨️chrome-class-names/🟦️.ts`, `🧱️elements/🧭️PanelTabBar/` (`🟦️.tsx`, `wrap.test.tsx`, `wrap.cases.json`), `🧱️elements/🖼️Panel/🟦️.tsx`, `🎯️targets/⚛️react/🧲️panel-dock/🟦️.tsx`

## Tests run

Vitest was started with `node` and a hand-made `SEMIO_VITEST_POLICY`, because `repo tools exec` refuses P (launcher pin of another checkout).

- UI: navbar rail, PanelTabBar, wrap. P 28/28, L 52/52.
- Renderer, camera filter: L 83/83. P 69/71; the 2 failures are server renders in `renders-world-3d-empty` failing in `useTouchAddsToSelectionV1` (missing `getServerSnapshot`), which these edits do not touch.
- Chromium on candidate 51619 with the three shell hunks applied by request interception (framing, navbar rail) or DOM classes (tab wrap): the sample fills the view; "Export" wraps to a second row; no overlap at 768, 1024, 1440 and 1920.


## Batch 2: web shell items from `📓️28-qa.md` (P and L)

| Item | State | What |
|---|---|---|
| 5 drop files | done | The declared import verbs take dropped photos, video and models (same path as their picker); P got L's window highlight. |
| 6 panel tabs | done, needs candidate check | A chrome-hosted open panel wraps its strip too (both docks were overflowing the top bar); a clipped strip gets an "All panels" menu; the navbar strips shrink; the navbar keeps clear of panels at both ends; Run, Media, Results, Export come first. |
| 7 notices | done | Opaque popover ground, border, below the menu bar. |
| 21 phone | partly | Sheet order is declared (App tab with the mode switcher first, then Run, Media, Results, Export); the overflow menu reaches the rest; save bar is one scrolling row in P (L has its own redesigned bar, unchanged). |
| 23 `[object Object]` | done | The tree status announcement resolves tiered labels. |
| 24 wrong file | done | Photo picker offers images and videos only (declared); notice names what can be opened. |
| 25 shortcuts help | not done | |
| 27 number format | not changed | Number fields are native `type=number`; Chromium draws them in the operating system's locale and ignores page locale and `lang` (measured: en-US and de-DE contexts both show `0,3` on this Mac). Following the interface locale means replacing the native field everywhere. |
| 29-32 product visibility | done, except two | One declaration, `✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🛍️product/🔣️.json` (schema and laws in `ShellHost/🛍️product`), read by menus, palette, dock, footer, settings rows, projection menu, example picker. Without a declaration the full app offers everything. Not done: raw ids in History labels and the Analyze table are plugin Rust. |
| 33 import buttons | not done | Button variant and the duplicate come from the plugin's Rust UI. |
| 34 New document | not done | P's save bar forgets and reloads. L has an in-app File New (`🆕️new-document`) on a local document catalogue P does not have; porting both is its own task. |

New or changed beyond the items above: `ShellHost/🛍️product/`, `ShellHost/🛬️natural-file-drop`, `📤️document-transfer-tabs`, `⚡️host-effects`, `🏗️dock-assembly`, `🖼️canvas-footer`, `📋️panel-hosting`, `🔎️command-bar`, `🎨️theme-driver-settings`, `📌️ChromePanels/⚙️settings-general`, `🍞️transient-notice`, `🎚️shell-model`, `🗣️Interpreter/…/📢️status-announcement`, `🐚️Shell`, `🧑‍💻dev` (product port), `♾️infinite/…/📐️projection`, `🖱️ui` (`PanelTabBar` plus `overflow.test.tsx`, `Navbar`, `Panel`, i18n `ui.tree.tabsAll`, chrome classes), the Remodel entry.

Tests (vitest run with `node` as above): P renderer 25/25 and UI 36/36 on the touched suites, L 73/73 and 66/66. Two things fail that these edits did not cause: in P, 5 tests of `document-load-effects` (their fake app has no `commands`, `naturalFileActionV1`); in L, the shell entry and `document-load-effects` cannot load because `🛠️ShellHelpers/📐️picture-limit` is imported but not yet written. The P shell entry loads. Nothing of batch 2 was seen in Chromium from a build: the logic is in React, so interception of the minified candidate could only check the wrap classes (both docks open at 1024x768: every tab inside its panel).

## Rust tests (state at hand-over)

- Not run. The first run (R, shared `~/.rb/t/speed`, release) stopped compiling `semio-s-artifact-remodel-remodeling-modes`: E0716 at `…/🧊️model/🏗️run-view/🦀️.rs:80` (`presets().iter()` borrows a temporary; `let presets = presets();` fixes it). The file belongs to the Run panel work and was left alone.
- The `session` crate compiled as a library with the upright change before that error.
- A second run of the `io` and `session` tests (`scene_graph textured_mesh provisional_result_applies run_matches_the_language_neutral`) is queued on the native-turn lock and writes `🗑️generated/28/look/rust-io.log`. It was still waiting when this was written.
- Still to run once `run-view` compiles: `exchange_tests` (root crate) and `actions_panes_omit` (editor): `bash "🗑️generated/28/look/rust.sh" -p semio-s-artifact-remodel-remodeling -p semio-s-artifact-remodel-remodeling-editor -- exchange_tests actions_panes_omit`.
- L was not compiled (same hunks as R).
