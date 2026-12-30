# 🧰️ PDF 1.7 page tools (2026-12-23)

## State

page-spread ready 21:48 (2026-12-23)

`T/🗑️generated/BUILD-HOLD` still existed, so nothing is applied to the tree. **Nothing was compiled, type-checked or run.**

Stack check at 21:48 (`stack-patches.py`): `hardening`, `reference-translation`, `FEATURE-PATCHES/1` to `6`, `page-tools`, `page-spread` all apply in that order.

```sh
python3 "$T/stack-patches.py" "$PWD" <new empty folder> "$T/hardening.patch" "$T/reference-translation.patch" "$T"/FEATURE-PATCHES/*.patch "$T/PAGE-TOOLS-PATCH/page-tools.patch" "$T/PAGE-TOOLS-PATCH/page-spread.patch"
CARGO_GATE_PRIORITY=7 sh "$T/cargo-gate.sh" page-tools test --lib --no-fail-fast -p semio-s-artifact-stdio-pdf-page-editor-tests -- page_tools page_spread manipulation navigation view_control view_actions paint_cache content_operations long_document
```

The second command is for after the stack is applied.

## `page-tools.patch`

| Item | Control | Keyboard | Document change |
| --- | --- | --- | --- |
| Freehand ink | "Draw freehand", five colours, width | Shift+D, Escape ends | one ink annotation per stroke, one undo step |
| Crop by drag | "Crop pages", page range, Apply, Reset | Shift+C, Enter, arrows, Shift+arrows, Escape | `crop-pages`, one change over the range |
| Headers, footers, page numbers, watermark | text, range, first number, stamped-page count, Remove | focusable controls, command palette | `stamp-pages`, `remove-stamps`; `/Artifact` marked content with a `SemioStamp` property |
| Context menu | right click on the page | framework menu keys | none |
| Shortcut list | "Keyboard shortcuts" | F1 | none |

- Tool settings are one new field `tools` (JSON) in the view transient, with schema and mutation.
- Previews are overlay layers; a pointer move publishes only the gesture. Strokes use `worldSamples`, at most 800 per stroke.
- Right press: the React host sends the pressed world position as menu arguments (`🟠️context-menu`, `🗂️layers-session`), the guest builds the rows for that object, and an armed insert now needs the primary button (before, a right click placed the object).
- Tests: `🧰️page-tools`, fixture `🧪️page-tools.json`; lopdf reads ink lists, crop boxes, page texts and annotation subtypes (two readers added to `🔮️oracles`).

## `page-spread.patch` (on top)

- Two pages side by side, optional cover, presentation. Controls "Two pages", "Cover page", "Presentation"; Shift+T, Shift+O, Shift+P; Escape ends the presentation.
- One function decides where a page lies: `page_rects`. `PageViewport` carries `left` beside `top`.
- The layout is an explicit value. `PageSheet` holds the page viewports and the `PageLayout` they were placed by; it is built by `PageSheet::of(snapshot, view)` or `PageSheet::arranged(snapshot, layout)`. Neither `PageSheet` nor `PageLayout` has a default. The thread-local and the free `page_viewports` are gone.
- These take a sheet: hit test, press, drag, release, marquee, nudge, handles, the text field, placement, pen, crop, paint, thumbnails pictures, the retained search index, the page window and search highlights. Entry points that already receive the view (pointer step, overlay, reducer, scene, fit, link follow) build the sheet from it.
- Sizes and page-relative positions use `unplaced_viewport(page)`, which no layout changes: page size, followed destinations, stamp text placement.
- Code without a view names `PageLayout::COLUMN`: SVG and PNG export, the unhosted `render_window` of the subset editors and their press in `emit_page_edit`, `object_displayed`, stamping.
- **A drag from another layout is cancelled.** The gesture keeps the flags it started with. Switching two-page or cover clears the open gesture and a pending crop; a gesture that survives anyway is dropped on the next move or release, previews nothing and changes nothing.
- Right-click: the painted page window hands the host `menuArgs` (spread, cover, hidden layers); the host sends them back with the world position and `menu_subject` hit tests in exactly that layout. A request without them names no page, and the menu follows the selection. The remembered-press thread-local is gone.
- Follows the layout: paper and paint cache, page window, page steps by row, fit page and fit width on the row, camera on jumps.
- Presentation: one row fitted, a press or Enter or the arrows step, Shift+press steps back, no editing. The application chrome stays visible: no fullscreen facility is used.
- Tests: `📖️page-spread` with fixture `🧪️page-spread.json`: page rectangles for every layout; in the two-page view a press, a marquee across the spine, a drag and drop, an armed insert and a menu request; a layout switch during a drag, with and without the reducer. Existing laws name the column through the helper `in_column`.
- A moved object stays on its page, as before: a drag onto the other page of a spread moves it off its own page's area, it does not transfer it.

## Settled by reading

- **A finger draws, it does not pan.** React: the canvas is `touch-none`, one finger goes through `pointerDown` with button 0 to the tool lane because the PDF page sets no `leftDragPans`; a second finger starts a pinch and cancels the stroke, which the ink tool discards. wgpu: the winit shell maps touch to primary pointer events. No change needed.
- **Right click and selection.** The right press does reach the guest and asks for selection, but only as a follow-up action, so the menu request can be answered before the selection changed. Fixed as described above.
- wgpu: no `canvas2d` context menu request was found in its targets (by search), so the PDF rows are React only. A wgpu request would need to echo `menuArgs` as React does.

## Last page position: the missing framework facility

The view state lives in the transient lane. The framework has a persisted local lane for this (`Config`, `WindowConfigOwner`), and the channel can read and load window configs (`readWindowConfigPacks`, `loadWindowConfigPack`). Missing, by search: the browser shell never saves them and never loads them back; its only reader is the agent route.

Smallest interface, in the host, with no new guest contract:

```ts
interface LocalWindowConfigStoreV1 {
  load(appId: string): Promise<readonly WindowConfigPackEntry[]>;
  save(appId: string, entries: readonly WindowConfigPackEntry[]): Promise<void>;
}
```

- The shell calls `load` after an instance opens and passes each entry to `loadWindowConfigPack`; it calls `save` after a turn that changed a window config.
- Entries are matched by window kind, since window instance ids change between sessions. Storage is local to the device and never synchronised.
- "Per document" then stays in the PDF plugin: its page window config holds a bounded map from the PDF trailer `/ID` to the page. The `/ID` is used because a shell document id for a reopened local file is not known to be stable (not checked).

Not built.

## Unproven

- Everything: no Rust compile, no TypeScript check, no test run. There is no compiler proof that every caller was found: changed signatures were checked by a script that compares argument counts in the stacked sources (0 mismatches), and by reading. Type errors are possible.
- The new tests have never run, the fixture rectangles are computed by hand.
- Nothing was tried in a running app: previews, pen and finger, key chords, the two-page scroll position report, the right-click menu.
- The peer presence overlays and followed destinations in a spread were reasoned about, not tested.
- A right-to-left binding order for spreads is not offered.
- Stamps: one line, one font; size is an action argument only.
- Crate limits: by line count the touched crates stay below them; `measure-crate-boundaries.ts` ran only on the unpatched tree.
