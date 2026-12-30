# 📓 note-host — React canvas (2026-12-23)

## Held keys, navigator (2026-12-25, early morning)

- `🤲️ink-key-hold`: the arrow presses of one hold are shown at once and sent as one move (resize: one change) when the key is let go or anything else happens. Ordering and repetition on "stale" are the shell's (`📨️edit-queue`).
- The guest renders the navigator with a default camera, so the editing canvas now shares its view with the navigator of the same note (frame and drag).
- Select tool: arrow icon (the shell utility still says `text-cursor`: guest change).
- `repo test-file`: 12 files passed. Open: `node 🐍️host-quick.mjs <case>`, `🐍️host-media.mjs`, `🐍️host-large.mjs` on the real app, each through `🚦️browser-turn.sh`.

## Tool palette and list alignment (2026-12-25, night)

- `🎨️ink-palette`: tools at the bottom centre (select, hand, pen, eraser, text, shape, connector, sticky note, image) with insert and help; arms the shell's own utility, steps back while the shell's utility bar is open, can be put away (remembered per device), 44 px on touch, arrows and Escape.
- Checklist items and chart labels read from the left again (my earlier `text-align:inherit` had centred them); numbers in fields stand right in the normal font.
- Checked on the stand-in (`node 🐍️host-palette.mjs`, pictures `🗑️generated/host/palette/`) and in `repo test-file`; the real-app build waits for the guest.

## Camera, budget, keyboard (2026-12-25, night)

- Camera: the shell never persists window config, so the canvas remembers it per device (shell scope storage) and restores it on open; checked across reload on 6081.
- Change budget: one limit (`📦️ink-change-budget`, from `DOCUMENT_BACKBONE_BATCH_MAXIMUM_PAYLOAD_BYTES`); pictures are shrunk with `🛬️media-intake/🗜️raster-fit` (unchanged), other files and long text are refused with an en/de notice, a refused change says so; paste inside the same note sends no asset again.
- While placing or drawing no block control takes pointer or click. Keyboard focus has a ring (not on mouse). Escape stays with the canvas and with dialogs (`🪟️window-pane-exclusivity`: `[data-dialog-token]`, `[data-escape-owner]`).
- `repo test-file`: 12 files passed. Layout pictures: `🗑️generated/host/layout/`.
- Open, not mine: the shell overlay "Open a document or drop it here" covers the note after a few seconds.
- Open: real 8 MB JPEG, PNG, PDF and image tool wait for the next guest; 5,000 blocks and latency on the real app.

## Clipboard chords in the real shell (2026-12-25)

- The shell took Cmd/Ctrl+C, X, V on keydown. A surface now declares `data-native-clipboard`; `controlOwnsKeyboardEvent` leaves those three chords to it (`⌨️keyboard-chords`: `NATIVE_CLIPBOARD_ATTRIBUTE`, `surfaceOwnsClipboardChord`). The canvas declares it. PDF pages only need the attribute on their focusable root.
- A pasted string flavour set sends one item (links, else the richest): the guest places every item, so a spreadsheet range arrived twice.
- `⌨️escape-ownership` was in no Vitest include list; registered it.
- `node 🐍️host-clipboard.mjs` on 6081: 24 passed, 1 failed (below). `repo test-file`: 10 files passed.
- Open, guest: a pasted, dropped or picked raster image becomes a `note.file` card, because no importer makes an image block (the image tool is affected too).
- Open: after select all, find needs a second Escape to close.
- Open, guest: capacity (`surface payload exceeds fixed capacity`, `mutation.too-large`) still breaks commands on the full demo note; chart value field is sent `mono`; layout `[0.72, 0.28]` could be `[0.82, 0.18]`.

## Real app, gesture latency (2026-12-24, night)

- Gestures send nothing until release, then one `commit` (drag: record only; others: net draft events); an abort sends nothing. One hover and one camera publication are in flight at a time. A sent draft entry is never replaced by a newer one.
- `node 🐍️host-latency.mjs` on 6081. Before: 3 to 4 stream + 1 commit per drag, round trips 58 to 342 ms, last of 20 quick drags committed 28 s after release. After: 0 + 1, round trip 67 to 104 ms, pointer up to committed scene seen 160 to 220 ms (poll included), 20 quick drags done 217 to 381 ms after the last release, positions exact, undo takes back the last one.
- `repo test-file`: nine files passed (canvas eight and surface behavior).
- Fixtures: React expectations added beside the native ones (`blockPointer.reactDrawPhases`, `note-ink-canvas.react`); `note-wgpu` still streams and reads the old keys.
- Nothing consumed the stream: the preview was the dispatching window's own.

## Coordinator follow-ups (2026-12-24, evening)

### Run
- `node 🐍️host-journeys.mjs`: 225 passed, 0 failed (server on 6087 is `python3 -m http.server`).
- `repo test-file`: nine files (eight canvas, shell find) 108 passed; three styling files 317 passed. The whole styling suite `🧩️suite/🟦️.ts` was cancelled by the memory warden (7.7 GB against a 2 GB grant) and is not run.
- `repo typecheck --all-errors` on host entry, shell find and two test files: 14 errors, none in files of this lane (brep math 5, action types 2, PluginRuntime 6, draft preview 1).
- `node 🐍️host-perf.mjs` at n=5000, load ~5, p95 ms: pan 16.7, zoom 16.8 (single frames up to 190 while about 1,000 blocks mount), pan at 0.17 zoom 16.8 (1378 mounted), drag 200 16.7, pencil 16.8, pencil to paint 13.4.

### Changed
- Shared sheet: the `[style*="cursor: …"]` selectors are gone. Inline cursors got classes: ink handles, links and space-pan, `↔️Resizable`, node-graph minimap, wgpu browser host, window host, shell mode windows, course scroll thumb, staffage gate. New helper `🎨️styling/👆️cursor` (`paintCursor`). `apply_canvas_cursor` (Rust) passes `url()` lists and is unaffected.
- Find: `findItems` go to the shell find; a pick dispatches `revealBlock` and selects. `UIFind` counts, steps with Enter and Shift+Enter and buttons, stays open (row click still closes).
- Toolbar: one row of framework icons, menus for colour, highlight, alignment, paragraph kind, table, align/distribute and "more". 27 new catalog SVGs; `🔣️shortcodes.json` catalog extended; `@semio-tech/assets:build` wrote 330 outputs.
- Text: `strike`, `code`, `color`, `highlight`, paragraph kinds and ticks in view and editor, line markers, list Enter and Tab, checkbox toggle without editor. Text and tables grow on commit; a cut table fades and offers to show all rows.
- Pen bar (`setPencilColor`/`Opacity`/`Width`), `pencilColor` for new strokes (theme ink when absent), widget utilities place through `addWidget`, connector end handles and connector tool (one commit each), window title from `title`.
- Kanban add, delete and rename column render visibly from the Rust `preview` shape (`harness/kanban.ts`); column children no longer squeeze.
- The table cell editor is a native input: `ui-react` `Input` loops (React #185) under fast typing.

### Needs
- Icon ids the guest sends (`timer`, `vote`, `bookmark`, `chart-column`, `square-kanban`, `paperclip`, `clapperboard`) exist in the catalog now; no guest change.
- `ui-react` `Input` owner: the typing loop above.
- `note-wgpu`: run marks and paragraph kinds are not painted natively by this lane.

## Browser pass and canvas tools (2026-12-24)

### Run
- `node 🐍️host-journeys.mjs` (cases in `🐍️host-journeys-cases.mjs`, Chromium headless against the stand-in): 186 passed, 0 failed. Screenshots in `🗑️generated/host/shots`.
- `node 🐍️host-perf.mjs`, n=5000, 1600x1000, load average 6 to 13 (other agents building). p95 frame, ms:

| scenario | mounted | p95 | p95 without the shared sheet's `[style*=]` selectors |
|---|---|---|---|
| pan | 80 | 16.8 | 16.7 |
| zoom in and out (ends with ~1000 mounted) | 80 to ~1000 | 33.3 | 16.8 |
| pan zoomed out to 0.17 | 1378 | 33.3 | 16.8 |
| drag 200 selected | 64 | 16.8 | 16.7 |
| pencil | 65 | 16.7 | 16.8 |
| pencil input to painted frame | | 13.7 | 12.8 |

- Zoom and far pan miss the budget only because `🖱️ui/🎨️styling/🖌️ui/🎨️.css` matches cursors with `[style*="cursor: …"]` selectors: every write to any `style` attribute restyles that subtree (about 12 ms for 1,800 elements). The fix (drop the `[style*=]` alternatives, keep the classes) is outside this lane. `SEMIO_PERF_WITHOUT_STYLE_SELECTORS=1` reproduces the right column.

### Fixed (all found in the browser)
- Text and table tools: the editor blurred at once and removed the new block (no `preventDefault` on pointer down).
- Shift-click replaced the selection (block focus fired after the pointer selection); shift now toggles (`invertive`).
- Pasted, duplicated, grouped and new blocks were never selected with the real guest (it ignores `selectIds`); the host selects them once the scene projects them. The stand-in now ignores `selectIds` too and uses `note-play-block:` interaction ids.
- Press on a group member moved only that member; it takes the group, double-click enters it; marquee takes top-level blocks.
- Unchanged text or cell edits, eraser taps on nothing and handle clicks committed empty edits.
- Focus fell to `body` after cell and TeX editors; lost pointer capture left the drag open; resize and rotate handles had no capture.
- Touch: dragging a block scrolled away (`touch-action` stops at `overflow:hidden`); a pinch over a kanban moved its cards.
- cmd-shift-] did nothing (`key` is `}`), cmd-0/+/- zoomed the page, no zoom-to-selection (now shift-2, shift-1).
- Performance: batch updates walked the tree once per block; scenes were stringified per block and assets changed identity on every scene (all views re-rendered); camera echoes re-parsed the document; every block registered with the shared border engine.

### Added (feature audit)
- Insert menu (`+`, `/`, double-click and context menu on empty canvas) from `insertables` in the document wire, `addWidget`, drag to size. Without `insertables`, double-click still creates text.
- Toolbar: text size, bold, italic, underline, alignment, link, ink colour and width, lock/unlock, forward/backward, align and distribute (one commit), placed above, below or beside the viewport edge, never over the selection when there is room; arrows, Home, End, Escape, F10.
- Table: insert above/left, insert below/right, remove and rename at the clicked cell. Locked blocks can be selected.
- Image tool opens the picker at once and imports at the click. Empty-canvas hint, shortcut sheet on `?`.
- New: `➕️ink-insert`, `🎛️ink-toolbar`, `🧮️ink-arrange`, `❔️ink-help`, tests `🧪️tests/🖋️ink-canvas-tools`, arrange and mark laws (Three.js oracle) in `🖋️ink-canvas-model`; labels `ui.ink.*` en/de.

### Needs
- Text runs have no `strike`, `code`, `color` or `highlight`; the toolbar does not offer them.
- Table leaves lack positions: `insert-table-row{index}`, `remove-table-row{index}`, `insert-table-column{index}`, `remove-table-column{index}`. A middle insert now becomes append plus renames and cell edits, which loses concurrent edits.
- `selectIds` on `inkApplyEvents` is dead wire. Scene deltas instead of the whole document would cut pencil script time (parse and compare are ~8 ms per frame at 5,000).
- `note-wgpu`: shift-click toggles, group-first picking, host-side selection after create.

## Run results
- `repo test-file`: 8 files passed, 0 failed. Seven canvas files, 86 tests (model 12, surface 21, editing 4, clipboard 9, domain-interaction 16, ink-and-marquee-hosts 19, scene-pointer-cancellation 5), plus node-graph-domain-interaction 5.
- `repo typecheck --all-errors` on host entry, `ink-transfer`, `ink-intake`, surface and clipboard tests: exit 1, 7 errors, none in those files or `🖋️InkCanvasHost`. 6 stale generated outputs used as they were.
  - `ui/🎬️scene/📐️math/🧊️brep/🟦️.ts` line 41: TS1294 x5.
  - `🛂️manifest/🎬️action-types-and-semantics/🟦️.ts` line 90: TS2367, TS2322.
- Not run: nothing in a browser; no 5,000-block frame-time measurement (design section 6 is unmeasured); no touch or pen hardware.

- Kanban fix: a region box is now both draggable item and drop container; drops follow the native `ink_drop_target` rule (fixture `🧩️ink-preview` `kanban`). Canvas files: 87 tests pass.

## Changed
- `🖋️InkCanvasHost`: culling over a spatial index, memoized block views, far-zoom plates, local camera, optimistic draft over late scenes, preview renderer (incl. `stack`, `clock`), connectors, snapping and guides, rotate and resize, keyboard, clipboard and drop via `importContent`, inline text/table/TeX editors, minimap, en/de labels (`ui.ink.*`).
- Shared fixtures in `ui/🧪️tests/🧫️fixtures`: `🧩️ink-preview`, `🛡️ink-link-safety`, `🧮️ink-canvas-model`, `🧩️ink-canvas-surface`; `🖋️ink-clipboard` changed (plain/SVG/raster paste = `importContent`; block paste centred, cascade 16; asset flavour on copy).
- wgpu: no file changed by this lane; `note-wgpu` owns it. The changed clipboard fixture affects its tests.

## Audit defects (`📓️audit-host.md`)
- Fixed and tested: B1 injection, B2 `javascript:` links, B3 wheel/trackpad, B4 paste position, B5 multi-move of locked blocks, B6 group drag, rotated hit testing, B10 late scenes.
- Now also tested: B5 resize/marquee/eraser/delete on locked, B7, B8, B11, B12, B14 (`text/plain` = readable text, block JSON only in `application/x-semio-ink+json`).
- Fixed, no dedicated test (need a browser): B9 table editor uses the rendered cell, B15 pointer capture.
- wgpu copy still writes JSON as text (text-only native clipboard), so a web copy pasted into native arrives as text, not blocks.
- Open: B16 `data-border-probe-art` kept (dead constant removed).
- Moved to the guest, not confirmed: B13 pasted image size (`importContent` importer decides).

## Needs from others
- `note-guest`: importers for `text/plain`, `text/html`, `text/uri-list`, images, files; `reorderBlocks`/`group`/`ungroup`; leaves for every field `updateBlock` can change. Without the importers, paste of text and images does nothing.
- `note-guest`/`note-io`: link rule = `🛡️ink-link-safety` (http, https, mailto). Kanban-like drop containers set `scroll: true`.
