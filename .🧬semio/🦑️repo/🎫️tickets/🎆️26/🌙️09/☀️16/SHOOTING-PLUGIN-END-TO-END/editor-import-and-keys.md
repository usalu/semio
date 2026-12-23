# 🛬️ Drop import, large models, view keys, mirrored badge (2026-12-23)

Paths: `E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`, `L` = `E/🧱️elements`, `H` = `L/🏛️ShellHost`, `WG` = `E/🎯️targets/🧊️wgpu`, `W` = `L/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`, `M` = `🧰️framework/🔨️modules/🛂️manifest`, `SH` = `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `T` = this folder.

## State

| Goal | State |
| --- | --- |
| 1 Drop a GLB | Written for React, WGPU browser and WGPU native. React units pass. Shell Rust is not compiled. |
| 2 Large models | Design in `design-large-models.md`. Still refused above 2 MiB. New: a notice when a stored model cannot sync (not compiled). |
| 3 View keys | Written. TypeScript passes. Shell and Shooting Rust are not compiled. |
| 4 Mirrored badge | React passes in Chrome. The WGPU layout check passes. The WGPU crate is not compiled. |

Nothing was tried in the running app.

## 1. Drop

- An import command declares two hidden arguments, `fileDrop` and `fileDropBytes` (`ActionArgDef::file_drop`). The shell turns a file dropped on one of that app's windows into the picker's own effect with the file already chosen, so limit, chunks, progress, cancel and messages are the picker's.
- A drop beside the windows, or a file no command takes, opens like Open File. Native winit 0.30.13 reports no drop position, so native uses the active window.
- Fixed on the way: a pasted image reopened the picker (`preselectedFilesV1` had no caller); the 3D view swallowed file drops; a signed (hub) document went on sending chunks after a refusal and reported success.

## 2. Large models

The tightest limit is sync, not the picker: one operation carries at most 262,144 bytes, so an import above 193,512 bytes stays on the machine it was made on. The app now says so in English and German. A real solution needs the colleague's blob upload (their slice S4), which no client uses yet.

## 3. Keys

1 to 8 = top, bottom, front, back, left, right, isometric, perspective. Customisable, in menus and shortcut help, English and German.

The first native run failed two tests; both were product faults (fixed 2026-12-23, rerun pending):

- The view names were English in German shortcut labels. `setStandardView` is an action, but its options were attached with `command_args`, which ignores ids that are not commands. It now uses `action_args`.
- The camera views submenu lost its last views. A menu level with more than 9 rows folds, and it had 10. "Use current view" and "View through shot" moved up to the scene menu, so all 8 views show.

## 4. Badge

Both renderers now mirror. React needed `dir="ltr"` on the size label in a file of the drawing-engine session; its test passes since 00:30.

## Checks

| Check | Result |
| --- | --- |
| `python3 T/run-typescript-suite.py` | 334 pass, 0 fail (314 before; not all of the increase is mine) |
| Renderer suites, `T/installed-chrome-vitest.config.ts`, 00:35 | 145 pass; 3 files and `command-funnel` cannot load, see below |
| Those files with a stand-in for the missing module | `file-drop-port` 4 of 4, `document-load-effects` 2 of 6, `command-funnel` 19 of 21 |
| `python3 T/icon-badge-layout-check.py` | 1 pass |
| Type check, `semio-framework-manifest-arg-schema`, `-app-surface` | compile; their tests were not run |
| `rustc` parse of 22 changed Rust files, with a broken file as control | all parse |
| Type check, shell and Shooting crates | **not reached** |
| `tsc` on the changed shell files | errors exist, none on changed lines |

Failures left:

- `document-load-effects`, 4 tests: they expect an operation task after a picked file is admitted. The production code for that is in none of the last 12 versions of these files. I only completed their stubs.
- `command-funnel`, 2 image-paste tests: the empty stand-in routes no media. All 21 passed on 2026-12-22 with the real module of that time.

## Blocked by half-published work of others (00:40)

- `L/🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts` is imported but missing, so the React shell does not load on this Mac.
- `🔲️pixels/📤️export` is a workspace member without a folder (00:11), so `cargo metadata` fails.
- `🔲️pixels/🎛️adjust/🩹️heal` is missing (00:11), so everything above `semio-framework-pixels` cannot be compiled.

## Overwritten once

A publish at 00:30 from an older base removed the drop wiring from `H/🖱️shell-actions/🧭️input-funnel` and `H/📤️document-transfer-tabs/🔸️document-transfer-ref`. It is merged back into the newer versions. Look for `droppedFile` in the first and `importDroppedFiles` in the second before closing the ticket.

## To run once the tree compiles

`semio-renderer-wgpu-shell-pointer`, `semio-renderer-wgpu-shell-tests-input-2`, `semio-renderer-wgpu-shell-tests-input-3`, the Scenes icon-render tests, the Shooting editor tests, and a wasm32 build of the shell for the browser-only code.

## Changed files

Manifest
- `M/🧪️tests/🧫️fixtures/🛬️file-drop-port.json` (new)
- `M/🧮️arg-schema/🧾️action-arg-definition/🦀️.rs`
- `M/🧱️app-surface/🦀️.rs`, `M/🧱️app-surface/🧬️app-definition/🦀️.rs`
- `🧰️framework/📦️packages/🦀️rust/🦀️.rs`

React shell
- `L/🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts`, `…/🧪️tests/🟦️.ts` (new)
- `H/⚡️host-effects/📥️document-load-effects/🟦️.ts`, `…/🧪️tests/🟦️.ts`
- `H/🖱️shell-actions/🧭️input-funnel/🟦️.ts`
- `H/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`
- `H/🧪️tests/🧫️fixtures/⌨️keybinding-arguments/🔣️.json` (new)
- `L/🌐️World3dHost/👆️pointer-and-drop/🟠️catalogue-drag-enter/🟦️.ts`
- `L/🌐️World3dHost/🧪️tests/🟠️catalogue-drop/🟦️.tsx` (new)
- `L/🖼️IconRenderHost/🧪️tests/🧫️fixtures/🖼️frame-presentation/🔣️.json`, `L/🖼️IconRenderHost/🧪️tests/🖼️frame-presentation/🟦️.tsx`
- `E/🧪️tests/{🧭️command-funnel,🛬️natural-file-drop,🛬️picked-files,🛠️tool-shortcuts}/🟦️.ts`

WGPU browser host
- `WG/🌐️browser-host/🟦️.ts`, `WG/🚪️host-io/🟦️.ts`, `WG/🛬️picked-files/🟦️.ts`
- `WG/🚚️browser-frame-transport/🟦️.ts`, `WG/🚚️browser-frame-transport/📋️contract/🟦️.ts`

WGPU shell
- `WG/🖐️shell-pointer/🦀️.rs`
- `W/🪝️window-actions/🖱️pointer-input/🦀️.rs`, `W/🕹️input/🖱️pointer-input/🦀️.rs`
- `W/📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs`
- `W/🖐️pointer/🔖️identity-and-types/🦀️.rs`
- `W/🖐️pointer/⌨️keyboard-and-palette/{🔁️deferred-menus,🔎️pump-activation}/🦀️.rs`
- `W/🖍️view-paint/🔑️storage-prefs-and-i18n/🦀️.rs`
- `L/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/🦀️.rs`
- `L/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/🖱️canvas-gestures-input-kit-and-chrome/🦀️.rs`
- `L/🎞️Scenes/🧪️tests/🔬️wgpu-icon-render/🦀️.rs`
- `L/🐚️Shell/🧪️tests/{🔬️wgpu-chrome-parity-constants,🎡️wgpu-wheel-and-escape-routing,⌨️wgpu-shell-shortcuts-palette}/🦀️.rs`

Shooting
- `SH/🦀️.rs`, `SH/📋️manifest/🦀️.rs`, `SH/🕹️play-app/🦀️.rs`, `SH/🧵️retained-commands/🦀️.rs`, `SH/🧰️ui-helpers-and-io/🦀️.rs`, `SH/🗣️terminology/🦀️.rs`
- `SH/🎮️commands/📦️asset/🦀️.rs`, `…/🧪️tests/🔬️unit/🦀️.rs`
- `SH/🎭️modes/✏️edit/🪟️windows/🎥️scene/🦀️.rs`
- `SH/../🧬️schema/🧬️mutations/💡️change-scene-sun-intensity/🧪️tests/💡️dims/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` (exposes `terminology` to the asset commands)
- `SH/🧪️tests/🔬️unit/🦀️.rs`, `SH/🧪️tests/🧭️standard-views/🟦️.ts`, `SH/🧪️tests/🧫️fixtures/🧫️standard-views/🔣️.json`
- `SH/🧪️tests/📡️model-sync-size/🟦️.ts`, `SH/🧪️tests/🧫️fixtures/🧫️model-sync-size/🔣️.json` (new)
- `✏️s/🔌️plugins/🎥️shooting/📦️packages/🟦️typescript/📋️project.json`

Ticket
- `T/editor-import-and-keys.md`, `T/design-large-models.md`, `T/installed-chrome-vitest.config.ts` (new), `T/icon-badge-layout-check.py`
