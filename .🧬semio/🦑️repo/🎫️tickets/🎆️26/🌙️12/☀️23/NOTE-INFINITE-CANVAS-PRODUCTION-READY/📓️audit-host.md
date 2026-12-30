# 📓 InkCanvasHost production-readiness audit (read-only)

Date: 2026-12-23. Scope: every file below `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/` (15 files, 2,247 lines). Written as `IH/` below. Full path of the scope: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost`.

Method: every source file was read in full. Negative claims were checked with grep inside the scope (keyboard handlers, drop handlers, pointer capture, pressure, aria, memo, rAF cleanup, i18n keys). No browser run, no build, no plugin code (the Rust/note plugin side), no `ui-react` `Surface` source were read. Anything that depends on those is marked **not verified**.

File key (path relative to `IH/`):
- `H` = `🟦️.tsx` (host component)
- `G` = `🎬️ink-gestures/🟦️.ts`
- `S` = `🧰️ink-session-state/🟦️.ts`
- `P` = `👆️ink-pointer/🟦️.ts`
- `PA` = `👆️ink-pointer/🔶️abort-gesture/🟦️.ts` (pointer down, move start, resize start)
- `PW` = `👆️ink-pointer/🟠️handle-wheel/🟦️.ts` (wheel, double click)
- `PM` = `👆️ink-pointer/🔸️handle-pointer-move/🟦️.ts` (move, pointer up, pinch release)
- `CE` = `✂️ink-edit-and-clipboard/🟦️.ts`
- `DO` = `🌳️ink-document-ops/🟦️.ts`
- `GE` = `📐️ink-geometry/🟦️.ts`
- `BV` = `🧱️ink-block-views/🟦️.tsx`
- `OV` = `🪟️ink-overlays/🟦️.tsx`
- `M` = `🧾️ink-model/🟦️.ts`
- `HS` = `🧲️ink-host-state/🟦️.ts`
- `ST` = `📖️stories/🧪️.story.tsx`

---

## 1. Summary

The core is a usable prototype: direct select, drag, cursor-anchored wheel zoom, pinch, a text and table cell editor, a whole-stroke and point eraser, and a clipboard for ink blocks all exist and are wired to an event-sourced plugin via `inkApplyEvents`. It is not production-ready. The most serious problems are:

1. Stored XSS in the rich-text editor and the math fallback (multi-user documents).
2. `javascript:` links are rendered as live `href`s.
3. Locked blocks are still moved, resized, erased and marquee-selected.
4. Trackpad scrolling zooms instead of panning.
5. Pasted blocks drift by the viewport centre on every paste.
6. Keyboard use is impossible: there is no key handling on the canvas and no block is focusable.
7. Rendering is not culled or memoised, and pan and wheel dispatch to the plugin on every event.
8. Many expected features are absent: align, distribute, z-order, alignment guides, aspect lock, duplicate, cut, drop, zoom-to-fit, minimap, colours, smoothing, rotation UI, image crop, math editing, connectors.

---

## 2. Status matrix

Status values: works / partial / missing / buggy / not verified.

| Area | Status | Evidence | Note |
|---|---|---|---|
| Pan by drag, middle button, alt-drag | works | `PA:74-77`, `PM:38-43` | Dispatches `setCamera` on every pointer move, not throttled (`PM:41`). |
| Wheel zoom anchored at cursor | partial | `PW:12-27` (anchor math at `PW:22-24`) | Fixed factors 1.08 / 0.92 per event, magnitude ignored (`PW:20`). |
| Trackpad two-finger scroll | buggy | `PW:20` | Zooms instead of panning. See bug B3. |
| Trackpad pinch (ctrl+wheel) | buggy | `PW:20` | Same fixed step as mouse wheel; no `ctrlKey` branch anywhere in scope (grep). |
| Touch / multi-touch pinch | partial | `PA:49-64`, `PM:22-28`, `PM:90-99`, `H:72-77`, `HS:28` (`touch-none`) | Pinch with capture-phase recognizer works in code. Resize and move targets are 8 px (`BV:191`). Not verified on device. |
| Pen pressure | missing | grep `pressure` in scope: no match | Pencil width is fixed at 3 (`DO:137`). |
| Inertia | missing | none in scope | |
| Minimap / navigator | partial | `H:53-54`, `H:84` (`navigator` viewMode, fixed 4000x3000 canvas, scale ≤ 0.2) | Read-only scaled copy only. No viewport rectangle, no click-to-navigate in scope. Plugin side not verified. |
| Fit / zoom to selection / zoom to 100% / zoom keys | missing | grep `fit`, `zoomTo`: no match | `INK_CAMERA_ZOOM_BOUNDS` 0.1–8 only (`HS:23`). |
| Click select, shift-add | works | `PA:36-43` | Shift adds (`PA:38`); no ctrl/cmd toggle. |
| Select all, deselect toggle | missing | grep: no key handler | |
| Marquee (rectangle) | partial / buggy | `PM:132-139`, `H:139-145` | Intersection test only (`GE:160-168`); always `replace` (`PM:138`); cannot start over a block (bug B7). |
| Multi-select move | buggy | `PA:24-25` | Moves locked blocks too (bug B5). |
| Resize, 8 handles | partial | `BV:178-195`, `PA:126-135`, `GE:134-149`, `PM:73-82` | No aspect lock, no shift or alt modifiers. Per-block min size 8 distorts proportions (`GE:120-121`). Text font size not scaled (`GE:116-132`). Handles 8 px (`BV:191`). |
| Resize of rotated blocks | buggy | `BV:99`, `GE:49-64`, `BV:181-195` | Rotation applied visually only. Frame and hit testing are axis-aligned. |
| Rotation (UI) | missing | `M:28` field only; `DO:123` sets `rotation: 0` | No handle, no operation, no keyboard. |
| Alignment guides | missing | none in scope | |
| Snapping | partial | `GE:28-31`, `PM:112`, `CE:134` | Grid snap at drop for move (anchor block top-left only) and at paste. No live snapping, no object snapping, no resize snapping. |
| Align / distribute | missing | none in scope | |
| Z-order | missing | `M:111` (`index` on `addBlock`) only | Array order is the z-order; no UI or operation for it in scope. |
| Grouping (group / ungroup) | partial / buggy | `BV:166-173` (label box), `H:48,85` (children flattened), `PM:48-51` | Group kind renders as labelled box. No group or ungroup operation in scope. Group drag moves only the group frame (bug B6). |
| Lock | partial / buggy | `PA:104-106` (locked top hit is ignored) | No toggle in scope. Locked blocks are still selected, moved, resized and erased by other paths (bug B5). |
| Duplicate by alt-drag | missing | `PA:75`, `PA:117` (alt = pan) | Alt is taken by pan. No duplicate in scope. |
| Copy | partial | `CE:115-126` | Writes only `text/plain` JSON `{"schema":"ink.clipboard"}` (`CE:123`). Other apps receive raw JSON. |
| Cut | missing | grep `onCut`/cut: none | |
| Paste | buggy | `CE:128-177` | Offset bug (B4). Images get a fixed 240x160 box (`CE:102`, `DO:121-124`). Plain URLs become plain text (`CE:170-173`). `text/html` ignored (`CE:147`). |
| Drop files / URLs / HTML | missing | grep `onDrop`, `onDragOver`: no match | |
| Markdown paste/convert | missing | none in scope | |
| Rich text editing | partial / buggy | `OV:10-95`, `DO:16-70` | Bold, italic, underline, link only. No strike, lists, size, colour or alignment (the `align` field has no UI). Stored-XSS (B1, B2). |
| Table editing | partial | `OV:97-138`, `CE:74-97`, `PW:50-62` | Cell edit with Enter/Tab advance. No add or remove rows or columns, no header editing (header is `A/B/C` and not editable, `BV:124-129`), no formatting. Overlay geometry assumption (B9). |
| Math editing | missing | `PW:31-70` handles text and table only | Double-click on math does nothing. Math block is always `E = mc^2` by default (`DO:136`). |
| Math rendering | partial | `BV:10-37`, `BV:110-118` | KaTeX loads async; if the import fails the plain fallback stays (`BV:34`). Fallback is unescaped (B1). No memoisation (per render). |
| Image insert | partial | `DO:124`, `BV:147-155` | Only paste inserts images. Tool click creates a block showing the raw text `placeholder` (`BV:152`). No file picker, no drop. |
| Image crop | missing | none in scope | |
| Stroke smoothing | missing | `PM:60-66`, `PA:90-95` | Raw points appended per event. |
| Colours | missing | `DO:137` fixed `[0,0,0,1]`; `M:73` field only | No picker. |
| Eraser (whole stroke) | partial | `GE:208-212`, `PA:78-83`, `PM:68-72` | No lock check (B5). Hit test uses a 8 px + width/2 threshold. |
| Eraser (point) | partial | `GE:214-307` | Chord-based cutting is careful. Risk of stale draft within one frame (B10, not verified). No eraser cursor. |
| Connectors | missing | `M:81` union has no connector kind | |
| Undo / redo | not verified | none in scope | Each gesture is one `atomicGesture` or `commitGesture` (`G:101-124`), so undo granularity depends on the plugin. |
| Keyboard shortcuts | missing | no `onKeyDown` on root (`H:59-81`); overlay Escape only (`OV:27-33`, `OV:124-133`) | Delete, arrows, Ctrl+A, Ctrl+D, Ctrl+G, Escape, zoom keys: none. |
| Context menu | partial | `CE:15-48`, `H:78` | Line 17 returns before `preventDefault` when no menu host exists, so the native menu shows (B12). |
| Accessibility | missing / buggy | see §5 | |
| en / de localisation | partial | keys present in `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts:36-41, 217-222` and `🤝️collaboration/🟦️.ts:37-39, 277-279` | Several strings are hardcoded English (§6). |
| Viewport culling | missing | `H:48`, `H:85-87` | Every block is rendered. |
| Render cost at 5,000 blocks | not verified (no measurement) | code: `H:85-87`, `BV:70` (no memo) | Each pointer move re-renders all blocks through `setDraftDoc`. Expected to be slow. |
| Optimistic draft vs late scene | partial / buggy | `S:71-73`, `G:83-99`, `S:35-38` | See B10 and B11. |
| Memory | partial | `G:90-95` (rAF without unmount cancel), `DO:72-76` and `CE:101-107` (base64 assets inside the document JSON) | See §7. |
| Grid | works | `H:83`, `BV:197-222` | Not culled. |
| Text create by click / double click | works | `PA:96-101`, `PW:31-67` | Double click on an existing text block opens editor. |
| Presence overlay | partial | `H:126-138`, `S:53-69` | Published; not verified in multi-user runs. |

---

## 3. Bugs (concrete input and wrong result)

**B1. Stored XSS through the text editor link attribute and the unescaped math fallback. Severity: critical.**
- `DO:22`: `if (run.link) text = \`<a href="${run.link}">${text}</a>\`` interpolates the link without escaping quotes.
- `OV:87`: `dangerouslySetInnerHTML={{ __html: inkParagraphsToHtml(block.paragraphs) }}` renders that string as HTML.
- Input: a text run with `link = x" onmouseover="alert(document.cookie)`. Wrong result: the editor HTML contains an event-handler attribute and runs script in the note app's origin for every viewer who edits that block.
- `BV:16`: the fallback renderer `` `<span class="ink-math-fallback">${displayMode ? \`$$${tex}$$\` : \`$${tex}$\`}</span>` `` does no escaping, and `BV:114` injects it with `dangerouslySetInnerHTML`. Input: math `tex = <img src=x onerror=alert(1)>` while KaTeX has not loaded or has failed (`BV:34` swallows the failure). Wrong result: script runs. The fallback is the default until KaTeX loads.
- Fix direction: escape attribute values, or stop using HTML strings for the editor and use React nodes and `contentEditable` with a sanitised model. Escape or sanitise fallback output.

**B2. `javascript:` links are live. Severity: high.**
- `OV:74-75` accepts any string from `window.prompt` and runs `createLink`. `BV:46-51` renders `href={run.link}` with no scheme check.
- Input: link `javascript:alert(1)`. Wrong result: clicking the link runs script. The same applies to imported or shared documents.

**B3. Wheel zooms on horizontal and trackpad scroll. Severity: high.**
- `PW:20`: `const zoomFactor = event.deltaY < 0 ? 1.08 : 0.92;` ignores `deltaX`, `deltaMode`, `ctrlKey` (grep confirms none of these are read in scope).
- Input: horizontal trackpad swipe `deltaX = 40, deltaY = 0`. Wrong result: `deltaY < 0` is false, so the camera zooms out by 0.92 instead of panning.
- Input: a two-finger vertical trackpad scroll sends many small `deltaY` values. Wrong result: each event zooms out or in by a fixed 8%, so the view zooms instead of panning.
- Input: trackpad pinch (`ctrlKey = true`). Wrong result: same fixed step; no proportional pinch zoom.
- Fix direction: pan on `deltaX/deltaY` without `ctrlKey`; zoom proportional to `deltaY` (exponential) only when `ctrlKey` or dedicated zoom keys are used; normalise `deltaMode`.

**B4. Paste offset is wrong. Severity: high.**
- `CE:134`: anchor is the viewport centre in world coordinates.
- `CE:150` and `DO:105-110`: `cloneInkItemsWithOffset(blocks, worldX, worldY)` adds the centre to each block's **original** `x` and `y`, instead of placing the group's bounding box at the centre.
- Input: a text block at `x = 40, y = 40`, viewport centre at world `(500, 300)`. Wrong result: pasted at `(540, 340)`, not at the centre. A second paste lands at `(580, 380)`, and so on. Pasting repeatedly drifts off screen.
- The same offset applies to `reidItemTree` clones made by `CE:98-103`, which also keeps `interactionId` from the source (`DO:98-103` spreads `...block`). Whether the plugin re-derives `interactionId` on `addBlock` is **not verified**. If it does not, selecting a pasted block selects the original in the shared interaction lane.

**B5. Locked blocks are not protected on every path. Severity: high.**
- Multi-move: `PA:25` builds `moveIds` from `selectedIds` with no lock filter. Input: block A locked and selected, block B unlocked and selected; drag B. Wrong result: A moves too (`PM:48-51` emits `updateBlock` for every origin).
- Resize: `PA:130-131` collects `origins` with no lock filter; `PM:73-82` and `PM:119-125` resize locked blocks. Input: lock a text block, marquee over it, drag the `se` handle. Wrong result: it resizes.
- Marquee: `PM:137` selects everything in the rectangle, locked or not.
- Eraser: `GE:208-212` (`eraseInkStrokeEventsAtPoint`) and `GE:276-307` (`eraseInkStrokePointEventsNearPoint`) do not check `locked`. Input: lock a stroke, eraser over it. Wrong result: it is removed.

**B6. Group drag moves only the group frame. Severity: high.**
- `PM:48-51`: for each origin, `updateBlock` sets only `x` and `y` on that block. Children are not in `dragState.origins` (`PA:25` only includes selected ids), and `inkItemBounds` does not move them.
- Input: group at `(0, 0)` containing text at `(10, 10)`; select the group and drag it 100 px. Wrong result: the group box moves to `(100, 0)`, the child stays at `(10, 10)` during the drag. Children are absolute world coordinates (`BV` renders the flattened list, `H:48, 85`).
- The model comment (`M:117-118`) says the plugin yields one relative `drag-blocks` leaf that should move the subtree on commit. That final commit is **not verified**. The live preview is still wrong and the commit causes a visible jump.

**B7. Marquee started over a block moves the block. Severity: medium.**
- `PA:116-117` returns early only when the utility is neither `selectDirect` nor `selectMarquee`. Under `selectMarquee`, the block's own `pointerdown` is not skipped.
- `PA:120-121` then calls `pickAndBeginMove`.
- Input: marquee tool active, press on a text block and drag. Wrong result: the block moves. Marquee cannot start over content.

**B8. Stroke selection uses bounding boxes, not the stroke. Severity: low.**
- `BV:161`: the stroke SVG is `pointer-events-none`. `GE:151-158` hit-tests the item's bounding rectangle.
- Input: click an empty spot inside the bounding box of a diagonal stroke. Wrong result: the stroke is selected and moved.

**B9. Table editor overlay position assumes equal row heights. Severity: medium (not verified in a browser).**
- `H:107-111` places the overlay at `height / (rows + 1)` steps. `BV:122-143` renders a native `<table>` with `h-full` whose rows grow with content.
- Input: a cell whose text wraps to three lines. Wrong result: the editor sits over the wrong cell. Not verified in a browser.

**B10. Stale draft and rebased-state races. Severity: medium (not verified at runtime).**
- `S:71-73` clears the draft on any `documentJson` change unless `gestureActiveRef` is true.
- Pan (`PA:74-77`) and wheel (`PW:25-26`) never set `gestureActiveRef`. Input: pan with the mouse while a peer edits any block. Wrong result: the draft is dropped and the camera snaps back to the scene camera, which lags because `setCamera` is dispatched per move (`PM:41`).
- After a commit, `G:101-108` clears `gestureActiveRef` but keeps the draft until a new `documentJson` arrives. If the plugin rejects the commit, or produces an identical document string, the optimistic state persists indefinitely. Whether the plugin rejects is **not verified**.
- Eraser and pencil read `doc` from the render closure (`PM:60-65`, `PM:69`). If two pointer moves arrive before React re-renders, the second event is computed from stale points and the first event's change is lost. Whether React batches these in practice is **not verified**.

**B11. Unmount leaves a scheduled frame that dispatches. Severity: medium.**
- `G:90-95` schedules `requestAnimationFrame` that calls `dispatchInk` (which calls `onAction`). `G:55-63` cancels it only inside `takePendingLive`. No unmount cleanup exists in `S`, `G`, `P` or `H` (grep for `cancelAnimationFrame`: one match, `G:57`).
- Input: start a pencil stroke and close the window within one frame. Wrong result: a late `inkApplyEvents` dispatch is sent for a host that no longer exists.

**B12. Native context menu shows when no menu host is available. Severity: low.**
- `CE:17` returns before `event.preventDefault()` (`CE:18`) when `requestContextMenu` is missing. The browser menu appears instead of nothing.

**B13. Image paste is letterboxed in a fixed box. Severity: low.**
- `CE:102` and `DO:121-124` size every pasted image at 240x160. `M:44-45` has optional `width`/`height` on assets, but they are never set in scope. `BV:152` uses `object-contain`.
- Input: paste a 1:1 image. Wrong result: a 240x160 frame with bars on the sides.

**B14. Clipboard copy writes JSON to `text/plain`. Severity: medium.**
- `CE:123`: `event.clipboardData.setData("text/plain", inkClipboardPayload(blocks))`. Input: copy a text block and paste into a text editor. Wrong result: the user gets the JSON envelope, not the text. No `text/html` or image representation is written.

**B15. Pointer drags are not captured. Severity: medium (not verified in a browser).**
- Grep finds no `setPointerCapture` in scope. `H:72-74` ends a gesture only if `pointerup` reaches the root. `H:66-71` (`onPointerLeave`) only publishes presence and clears hover.
- Input: start a move, drag out of the canvas, release, move back. Wrong result: the block keeps following the pointer until a later `pointerup`. Whether `Surface` in `ui-react` captures pointers was **not checked**.

**B16. Dead constant and debug attribute. Severity: low.**
- `HS:18` `INK_MARQUEE_THRESHOLD_PX` is unused (grep: declaration only).
- `BV:90` `"data-border-probe-art": ""` is a leftover debug attribute in production markup.

---

## 4. Missing features (versus Miro, FigJam, Excalidraw, tldraw, OneNote, Apple Freeform)

Expected by users and absent in scope (grep and reading):
- Zoom to fit, zoom to selection, zoom to 100%, zoom keys, zoom percentage UI, minimap.
- Trackpad two-finger pan and pinch zoom (see B3), inertia, pen pressure, palm rejection, touch-sized handles.
- Rotation handle and rotation through keyboard.
- Aspect-locked resize, resize from centre (shift or alt), resize snapping.
- Alignment guides, live snapping (drop-time grid snapping only), object snapping.
- Align and distribute.
- Z-order (bring to front, send to back, forward, backward).
- Group and ungroup actions; group selection as a unit (see B6).
- Lock and unlock toggle; locked blocks excluded from all edit paths (see B5).
- Duplicate by alt-drag and by Ctrl+D; select all; delete; arrow-key nudge; Escape to deselect.
- Cut; drop files, URLs and HTML onto the canvas; markdown paste or conversion; copy as HTML and image.
- Rich text beyond B, I, U, link (strike, lists, size, colour, alignment).
- Table add and remove rows and columns, header editing, column resize, cell formatting.
- Math editing; math block default is always `E = mc^2` (`DO:136`).
- Image crop, image placeholder replacement, file picker.
- Stroke smoothing, colour picker, pencil width from document (`M:97` `pencilWidth` is never read; `DO:137` fixes width 3).
- Eraser cursor preview.
- Connectors and arrows (no connector kind in `M:81`).
- Undo and redo keyboard routing: not verified in scope.
- Viewport culling; virtualised block rendering.

---

## 5. Accessibility

- The root `Surface` is focusable (`H:60` `tabIndex={0}`) but has no `role` and no `aria-label` in scope.
- Blocks (`BV:85-102` `common` props) have no `role`, no `tabIndex`, no `aria-label`, no keyboard handler. Only image blocks have `alt` (`BV:152`). Blocks cannot be reached or selected by keyboard.
- Resize handles (`BV:188-192`) are unlabelled `div`s with `onPointerDown` only.
- The rich-text editor (`OV:81-92`) is `contentEditable` with no accessible name. Its B, I, U buttons (`OV:39-70`) have no `aria-label` or `title`; screen readers read "B", "I", "U".
- The table cell input (`OV:119-135`) has an `id` but no associated label.
- No live region announces selection, moves, or edits.
- Keyboard-only users cannot select, move, edit, or delete anything in this canvas (no key handler on the root; see §2 Keyboard row).
- Keyboard-only editing of text is possible only after the pointer has double-clicked (`PW:31-47`), which is not keyboard reachable.
- Colour contrast and focus rings: not verified (depends on `surfaceClass` and `Surface` styles outside scope).
- Touch target size: resize handles are 8 px (`BV:191`), below practical minimums.

---

## 6. Localisation (en / de)

- Keys present in both languages: `ui.host.blockImage/Table/Math/Ink/Group/Text`, `ui.host.emptyScene` (`🧩️content-hosts/🟦️.ts:23, 36-41, 204, 217-222`); `ui.ink.link` and `ui.ink.linkUrlPrompt` (`🤝️collaboration/🟦️.ts:37-39, 277-279`); `ui.surfaceContextMenu.ink` (`🤝️collaboration/🟦️.ts:70, 310`).
- Hardcoded English or non-localised strings in scope:
  - `BV:170`: `{groupLabel} · {block.children.length} children` (the word "children" is English in both languages).
  - `OV:39-70`: button labels `B`, `I`, `U`.
  - `DO:130`: default table columns `A`, `B`, `C`.
  - `DO:136`: default math `E = mc^2`.
  - `BV:152`: raw `imageKey` shown as text (`placeholder`).
- The German shell and labels exist, but there is no check that the rendered layout fits German text lengths (not verified).

---

## 7. Performance and memory

- No culling: `H:48` flattens all blocks and `H:85-87` renders all of them, each with absolute positioning and shared-border props.
- No memoisation: `BV:70` `InkItemView` is not `React.memo`. Every `setDraftDoc` (every pointer move during drag, pan, pinch or wheel, `PM:26`, `PM:40`, `PM:251`, `PW:25`) re-renders every block.
- Hit testing: `GE:151-158` flattens and reverses the whole tree on every pointer move while hovering (`PM:33`).
- Pan and wheel dispatch to the plugin on every event (`PM:41`, `PW:26`) without rAF throttling. Pencil, move and eraser are throttled through `liveGesture` (`G:83-99`).
- Pencil and eraser events carry whole block copies. `PM:65` sends the full `points` array of a stroke per event, so stroke cost grows with stroke length in every frame. Pending events are not coalesced (`G:88`).
- Math: `BV:110` calls `inkMathRenderer.render` on every render of every math block (no cache).
- Assets: pasted images are stored as base64 data URLs inside the document (`CE:101-107`, `DO:72-76`). `S:35` re-parses the whole `documentJson` on each scene update, so a document with large images is re-parsed on every change.
- Memory: the rAF scheduled by `G:90` is not cancelled on unmount (B11). `CE:27-45` calls `setContextMenu` after an async menu open, with no mounted check.
- Not verified: actual frame time at 5,000 blocks (no run in this audit).

---

## 8. Tests

- `ST` has two stories only (`Editable`, `NavigatorPreview`). They render, but there are no assertions in the story file.
- Grep across the repo (excluding `.🧬semio` and `node_modules`) finds no test file referencing `inkResizeBounds` or `eraseInkStrokePointsInItem`. The geometry and eraser functions have no unit tests in the repo. `inkItemsAtPoint` also has no test reference.
- The repo rules in `CLAUDE.md` require test-driven development and a language-agnostic test per feature. This scope currently has none.

---

## 9. Not verified

- Behaviour of the plugin's `inkApplyEvents`, `drag-blocks`, undo, and rejection handling (outside scope).
- `Surface` pointer capture and `role` in `@semio-tech/ui-react` (outside scope).
- Whether React batches `pointermove` updates between frames (B10).
- Whether blur fires on unmount, which affects Escape-to-cancel and Enter-advance in the editors (`OV:88-91`, `OV:129-134`, `H:99-103`). Possible double commit; not verified.
- Whether the plugin re-derives `interactionId` on paste (B4).
- Whether the plugin's commit for a group drag moves children (B6).
- Actual render and interaction performance at 5,000 blocks and on touch or pen hardware.
- Colour contrast, focus rings, and German text fit.
- Exact behaviour of KaTeX output for hostile `tex` when KaTeX is loaded (`BV:31`); the fallback path is confirmed unescaped (B1).

---

## 10. Ticket hygiene

- This report is the only file written in the ticket. No source files were edited and no git commands were run.
