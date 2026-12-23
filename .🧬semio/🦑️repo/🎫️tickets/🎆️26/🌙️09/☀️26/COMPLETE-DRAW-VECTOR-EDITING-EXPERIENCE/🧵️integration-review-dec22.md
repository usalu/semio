# 🧵️ Integration review (2026-12-22)

**Everything here is by reading only. Nothing was compiled, type-checked or run.** Status: fifth round written; what was not reviewed is listed at the end.

## Round 5: move lock and shape gestures (written, nothing compiled or run)

### Open, failures first

- **Nothing ran.**
- `space` is a new field of `canvasPointerMove` (command input only, no persisted schema); 29 test literals got `space: false`. It is the one wide edit of this round: a missed literal stops the draw test build.
- Shift pressed **before** the press still means selection: on a layer that is not selected yet, no move starts. On a selected layer a Shift-press now drags it (locked). Shift pressed during a drag always locks.
- Space moves shapes and text boxes being dragged; not pen anchors and not selection frames.
- Only Direct Select moves, resizes and rotates layers (the selection tools always draw a frame); draw's gesture list said otherwise and is corrected.
- Browser wgpu host: a Shift press without pointer travel does not refresh the preview (native and React do), as already noted for Alt.
- wgpu sends `space` only while held; its canvas-pointer wire-size fixtures, if any pin bytes, grow by the key.

### Done

- Shift locks a layer move to the longer axis, live, also for Alt-duplicate (same move) and with snapping (the locked axis is neither snapped nor nudged). The same fix for point drags: snapping on the free axis could flip which axis was locked.
- Present already: proportional resize (Shift), from the centre (Alt), 15° rotation steps (Shift), Shift+Alt together.
- Missing and built: Space moves the shape while drawing it (React and wgpu hosts send it, the canvas tool carries the start).
- Tests: `🧪️tests/🔬️canvas-tool` (Space move, axis lock). `✏️s/🧪️tests/⌨️app-shortcuts` is registered in `plugin-composition` (`📜️script.ts`, inputs).

## Round 4: gesture modifiers, hints, collision law (written, nothing compiled or run)

### Open, failures first

- **Nothing ran**, including every test named below.
- Gesture modifiers are prepared but not in the overview yet: the `AppDefinition` field waits for the first green compile.
- The collision law reads literal declarations in manifest sources (`.keybinding`, `*KEYBINDINGS` tables, `keys: Some`). Computed chords are invisible to it (BIM's loop over its tables is covered by the tables; framework-injected keys are not read). It does not see window kinds, so two utilities may not share a letter across windows.
- wgpu search focus was settled by reading only: the box is always record 2 and keeps its id, so its edit state should survive the republish; a test pins the record, not the focus.

### Done

- Real collisions found by the law's harvest and fixed: generation3d `editMeshSelection` was on the shell's `mod+shift+m` and never fired (now `shift+m`); BIM `cursorUp` on `mod+up` was swallowed by navigate-up, which now yields to an app that binds it (React, wgpu, `🔣️shell.json`). No other collision.
- wgpu: tool keys and context-menu hints now follow per-control overrides (tests in `⚙️settings-keybindings-hug-and-mobile`).
- React: hints are per control (a binding with arguments is its own entry; all chords of an argument-less action are kept, first leading, instead of the last one winning).
- `?`: ignored in text fields, contenteditable and the canvas text overlay's textarea (component test); wgpu already skips it while editing.
- Gesture modifiers: schema, Rust/TS twins, fixture, tests in `🧰️framework/🔨️modules/🛂️manifest/✋️gesture-modifiers`; draw's 25 rows in `E/✋️gesture-modifiers/🔣️.json`.

### TypeScript test files to run

- `🧰️framework/🔨️modules/🛂️manifest/⌨️shortcuts/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🛂️manifest/✋️gesture-modifiers/🧪️tests/🟦️.ts`
- `✏️s/🧪️tests/⌨️app-shortcuts/🟦️.ts` (new; may need registering in a test project)
- `…/🧱️elements/📌️ChromePanels/🧪️tests/🧩️component/🟦️.tsx`
- `…/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️window-scope/🟦️.ts`, `…/🧪️tests/📂️context-menus-and-drops/🟦️.ts`
- `S/✏️editor/🎮️commands/🎛️edit-selection/🧪️tests/🔬️unit/🟦️.ts`

### Wide edit for `gestureModifiers` (when the tree compiles)

1. `GestureModifierDefinition` gets `Serialize`, `ToValue`, `FromValue`; `AppDefinition.gesture_modifiers: Vec<_>` defaulted and skipped when empty (`🧱️app-surface/🧬️app-definition`); builder method on the editor and viewer builders.
2. `app_shortcut_rows` appends `gesture_modifier_rows`; topic stays Tools. React appends `gestureModifierRowsV1`.
3. Regenerate `🤖️generated/🪪️manifest/🟦️.ts`; draw's manifest reads its JSON.
4. Struct literals that list every field (each gets `gesture_modifiers: Vec::new()`):

   - `🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧰️testkit/🦀️.rs:6`
   - `🧰️framework/🔨️modules/🖥️platform/🧪️tests/🔬️unit/🦀️.rs:10`
   - `🧰️framework/🔨️modules/🖥️platform/🧪️tests/🔬️unit/🦀️.rs:65`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧪️tests/🔬️app-router/🦀️.rs:22`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🧩️app/🏗️try-build-definition/🦀️.rs:498`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🧱️source-builders/🦀️.rs:216`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🧱️source-builders/🦀️.rs:335`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🧱️source-builders/🦀️.rs:413`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🧱️source-builders/🦀️.rs:564`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/📚️fixtures-and-parity-builders/🦀️.rs:64`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛰️Dock/🧪️tests/🪟️app-mode-layouts/🦀️.rs:129`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛰️Dock/🧪️tests/🔬️wgpu-shell-bound/🦀️.rs:27`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛰️Dock/🧪️tests/🔬️wgpu-unit/🧰️dock-fixtures-and-sample-app/🦀️.rs:16`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧰️fixtures/🐚️shell/🦀️.rs:100`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧰️fixtures/🐚️shell/🦀️.rs:605`
   - `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧰️fixtures/🐚️shell/🦀️.rs:676`
   - `🧰️framework/🛍️products/💻️os/🖥️host/🗂️registry/🦀️.rs:416`
   - `🧰️framework/🛍️products/💻️os/🖥️host/🧪️tests/🔬️host-unit/🛟️rollback-contributions-and-recovery/🦀️.rs:6`
   - `🧰️framework/🛍️products/💻️os/🖥️host/🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:10`
   - `🧰️framework/🛍️products/💻️os/🖥️host/🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:76`
   - `🧰️framework/🛍️products/💻️os/🖥️host/🧪️tests/🔬️host-unit/🔌️plugin-registry-and-hot-swap/🦀️.rs:126`
   - `🧰️framework/🛍️products/💻️os/🖥️host/🧪️tests/🔬️host-unit/🧰️host-fixtures/🦀️.rs:6`
   - `🧰️framework/🛍️products/💻️os/🖥️host/🧪️tests/🔬️registry-unit/🦀️.rs:22`

## Round 3: shortcuts (written, nothing compiled or run)

### Open, failures and uncertainties first

- **Nothing ran.** New Rust spans seven wgpu shell crates and a new module in `manifest-app-surface`; new TS changes `SettingsHostApi`. Expect compile errors on the first build.
- **Gesture modifiers are not in the overview.** No manifest declares them, so there is nothing to generate from. Proposal (not built): schema-first `AppDefinition.gestureModifiers: [{ id, chord: shift|alt|mod|space, gesture: LocalizedLabel, effect: LocalizedLabel, utilities: [UtilityRef] }]`, consumed both by the gesture code and as a fifth topic of the catalogue; it touches about 25 struct literals and the generated TS manifest, so it needs one owner.
- The draw collision law (`🧰️utility-laws`) was checked by reading the bindings only. It covers the editor, not the viewer, and no other app has one yet.
- wgpu: not verified that the search box keeps focus while its panel republishes; tool keys and context-menu shortcut hints were not checked against overrides; no test for the new search action or `os.showShortcuts`.
- React: menu and tooltip hints for argument-less rows still use the last-wins action map; no component test for the search box, `?` or the per-binding override.
- Chords not tried in any browser. `mod+alt+g` / `mod+alt+shift+g` (clipping mask), `mod+k` (combine; browsers use it for their search field, a page can prevent that), `mod+alt+shift+k` (release compound, away from Firefox's console on Ctrl+Shift+K / Cmd+Opt+K).

### Done

| What | Where |
| --- | --- |
| One shortcut catalogue (rows from manifest keybindings, utility/tool/action/command keys), conflict rule, search and topics; React and Rust twins with shared cases | `🧰️framework/🔨️modules/🛂️manifest/⌨️shortcuts` (`🔣️shell.json` = shell rows) |
| Overview = Settings ▸ Keybindings tab: search (EN/DE), grouped by topic, ⌘/Ctrl per platform, app and shell rows, rivals named, capture and reset | `📌️ChromePanels/⌨️settings-keybindings`, wgpu `🕹️input/⚙️settings-and-dock-persistence` |
| Opened with `?` (`ui.shortcuts.open`) and from the menu (`os.showShortcuts`, menu bar by a486a0e0338ae2210) | React command registry and theme state; wgpu shell table, verb, OS commands |
| Customisable shortcuts existed; an argument binding is now its own control (`editSelection:operation=group`), so remapping one no longer remaps all of them; utility and tool keys follow overrides in React | `document-transfer-ref`, `surface-menu`, wgpu `match_app_keybinding` |
| Clipping mask moved off mod+7 / mod+alt+7 | draw `🛂️manifest`, `⌨️shortcuts` fixture |
| Stale law: backspace is `canvasDraftBackspace`, not `deleteSelection` | `🧰️utility-laws` |

The missing renderer modules listed below are waiting on replication (they exist on other machines); not recreated.

`S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`.

## Fixed

| Defect | Where |
| --- | --- |
| Command-laws row order did not match the enum (copyStyle/pasteStyle listed last) and two wire keywords were missing | `E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs` (`every_command`, `expected_keywords`) |
| Route partition law left out `addLayer` (already wrong before this work) | same file, `retained_route_dispositions_are_exact_and_exhaustive` |
| Test prelude did not import 16 new command modules and tool-id lists the laws name | `E/🧪️tests/🔬️unit/🧬️prelude/🦀️.rs` |
| **Draw app definition would not build at all**: a chord bound to `clearSelection` was refused as an undeclared action (interaction verbs are added after keybinding validation) | `🧰️framework/…/🔌️plugin/🏗️builder/🧩️app/🏗️try-build-definition/🦀️.rs:265` |
| `PaintedPathStroke` literals lacked `miter_limit`, `dash_offset` | `E/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs:110`, `S/🧬️schema/🎬️scene/🎨️paint/🪡️region-operations/🧪️tests` |
| `StrokeStyle` test literals lacked the five stroke-styling fields | `E/🧪️tests/🔬️canvas-tool/🦀️.rs:499,590`, `S/🧬️schema/🎬️scene/📷️raster/🧪️tests/🔬️unit/🦀️.rs:74,86` |
| **Lost edit, canvas tool crate would not compile**: `path_layer` and `sketch_preview_segments` (drawing tools) were deleted when the pen package cut a text range in the same file | `E`-side `✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🎯️tool-context/🦀️.rs` |
| CFF reader accepted a finite but enormous FontMatrix that can overflow coordinates to infinity | `🧰️framework/…/🔤️font/🔡️cff/{🦀️.rs,🟦️.ts}` |
| Canvas window config, `ExportDocument` and menu-eligibility literals lacked new fields (reported by a1a6fa0ee0903358a) | `E/🎭️modes/…/🖼️canvas/🎚️config/🦀️.rs`, `E/🧪️tests/🔬️unit-2/🔷️node-laws`, `E/📌️panels/🔍️properties/🎬️actions/🧪️tests/🖱️menu` |
| mod+alt+v (viewer role) hid Paste Style: it now yields to an app that binds it, React and wgpu; tests in `⌨️window-scope` (fixture, TS, Rust) | `🏛️ShellHost/⌨️window-scope`, `📐️layout-hotkeys/🔸️apply-named-layout`, wgpu shell window-actions, session and keyboard |
| mod+1/2/8 can be taken by browser tabs: fit drawing shift+1, fit selection shift+2, combine mod+k, release mod+shift+k; fixture and Rust/TS tests in `🎛️edit-selection` and `🧰️utility-laws` | `E/🛂️manifest/🦀️.rs` |
| wgpu could not match any shift+digit chord (no physical key arrives): it now accepts what US, German, Swiss and French layouts type on 1 and 2; other layouts do not match in wgpu | wgpu shell `key_event_matches_chord`, `🛠️tool-shortcuts` fixture |

## Open

| Defect or risk | Owner |
| --- | --- |
| SVG import TS imports `parseEditableSvgPathPrefix` and `EditableSvgTextPathCursor`, which `🛤️path/🟦️.ts` does not export (sent to a1a6fa0ee0903358a) | SVG import |
| The shared worktree loses edits when one package rewrites a text range another package inserted into (found once, by comparing agent transcripts); only deleted named definitions were searched for, deleted lines inside definitions would not be noticed | coordinator |
| `Cargo.lock` files were edited by hand for the new `drawing-style` dependency; check at the first compile | painting comfort |
| SVG import: `🎨️style`, `📢️report`, `🧾️source` `.rs` files are not mounted yet and `StrokeStyle` literal lacks `paint` (`📄️document/🦀️.rs:106`); file was being edited during the review | SVG import |

| Outline stroke ignores the new `align`, arrowheads and gradient `paint` of a stroke, so the outline differs from what is drawn (`decorated_outline` exists); the region job was rewritten by another agent at 17:38 and now passes the whole stroke and its paint, not rechecked | path operations + stroke styling |

## CFF package (framework font)

Read the Rust reader, interpreter, outline branch and catalogue. Index, DICT, charset, FDSelect, subroutine depth, operand stack, token and stem limits are bounded and offsets are range-checked. `FontFace` is constructed only in the font crate; the engine `PathSegment` enum is unchanged and every consumer found handles cubics. Draw does not offer the new families yet (schema owner). Not run.

Handed over to the scene reviewer (a1a6fa0ee0903358a): test literals in scene/geometry/io, SVG import, outline stroke.

## Keybindings (draw editor; viewer binds only mod+=, mod+-, mod+0)

No two draw bindings share a chord. "Browser" means the browser uses the chord too; the app can normally suppress it, except where marked.

| Chord | Action | Note |
| --- | --- | --- |
| v a n p b r o l i | utilities (marquee, direct, nodes, pen, pencil, rectangle, ellipse, line, eyedropper) | |
| mod+z / mod+shift+z | undo / redo | framework twins |
| mod+a | select all | framework interaction verb |
| escape | canvasEscape | wins over framework clearSelection |
| mod+shift+a, mod+alt+a | clearSelection | mod+shift+a is Chrome tab search; keep mod+alt+a |
| mod+g / mod+shift+g | group / ungroup | browser find-next / previous |
| mod+d | duplicate | browser bookmark |
| mod+] / mod+[ | bring forward / send backward | shell nav back/forward yields to the app; browser history on macOS |
| mod+shift+] / [ | bring to front / back | **macOS browsers switch tabs**; use mod+alt+] / [ there (on Windows and Linux Alt-typed brackets match no chord, so use mod+shift+] / [) |
| mod+alt+shift+l / h | unlock all / show all | |
| mod+u / mod+shift+u | snap to objects / grid | mod+u is view-source |
| shift+h / shift+v | flip horizontal / vertical | |
| mod+shift+l / mod+shift+h | lock / hide | mod+shift+h is the macOS browser home page |
| mod+j | join paths | browser downloads |
| mod+k / mod+shift+k | combine / release compound | browser search box / Firefox console; both normally suppressible (not tried) |
| mod+shift+v | paste in place | browser paste as plain text |
| mod+shift+o | outline stroke | browser bookmark manager |
| mod+alt+c / mod+alt+v | copy / paste style | the viewer role switch yields mod+alt+v |
| mod+7 / mod+alt+7 | make / release clipping mask | **browser tab 7, may not be suppressible** |
| mod+e | flatten boolean | |
| mod+= / mod+- / mod+0 | zoom in / out / actual | browser zoom, suppressible |
| shift+1 / shift+2 | fit drawing / selection | the React canvas also handles these under the pointer; whichever runs first wins |
| enter / delete / backspace | commit draft / delete / draft backspace | |
| arrows, shift+arrows | nudge | |

## Checked, nothing found

Tool-id lists against command rows and proofs; `#[path]` targets; crate dependencies against `semio_*::` uses in the draw crates; imported names against definitions; EN/DE pairs in `LocalizedLabel::native`; typography in properties, manifest and clipboard.

## Second round review

- Alt-composed chord keys and yielding: chord rule consistent between React and wgpu apart from the shift+digit gap above (fixed).
- Painting comfort, wgpu `🎯️context-target`: mounted, dependencies and imports fit; nothing to report. Its author was still editing other wgpu parts.
- Space-pan while typing: React ignores Space from editable targets (text overlay textarea included). wgpu has no canvas text editing; a focused panel input still arms space-pan, harmless.
- TypeScript: relative imports and named exports of Draw, renderer and UI checked by script; the two findings are under Open.

## Not reviewed or only partly

- TypeScript types: only import resolution and spot reads; nothing was type-checked.
- wgpu painting comfort beyond `🎯️context-target`, and the React context menu, swatches and tree menu bodies.
- Gesture conflicts: Ctrl/Cmd both suspends snapping and shears on a side handle (coherent: a shear is not snapped).
- Crates below the editor are with a1a6fa0ee0903358a (`🔎️scene-review-dec22.md`).
