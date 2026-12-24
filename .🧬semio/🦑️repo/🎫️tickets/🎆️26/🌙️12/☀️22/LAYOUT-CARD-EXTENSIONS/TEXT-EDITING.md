# Text editing on the Layout canvas (lane `text-edit`)

## Design

### What exists and is reused
- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay` (Rust and TS twins): `TextOverlay` published on the canvas meta layer as `textEdit`, `TextOverlaySession`, engine line stops, caret/selection geometry (straight and framed lines), `TextOverlayField` (words, lines, IME composition, clipboard) for hosts without a native field.
- React host `📐️Canvas2dHost/🔤️text-overlay`: unpainted native textarea (IME, clipboard, undo), caret and selection drawn over engine lines. Draw publishes it today.
- `canvasDoubleClick` from the 2D host, `typing` action argument, the typing machine (750 ms idle commit), `OriginalTypingFoldPolicy::ReplaceIncoming`, `TextSplice` (`✂️text-splice`), `EditStory`.

### What is new (framework, generic)
- `TextOverlay.live`: every input is one typed edit of a typing run; the host sends `typing` (the overlay id) and the selection.
- `TextOverlay.revision`: the application changed the value itself (another user's edit); the host adopts it and carries the selection across.
- `text_overlay_lines`: builds engine line stops from placed glyph clusters (line breaks, empty lines, rotated or several boxes).

### Layout
- `E/🎮️commands/🔤️text-edit`: open (double click, Enter), input, commit, cancel. Commands see the committed document, the run's leaves replace each other (`ReplaceIncoming`), so each input emits one `edit-story` from the committed story to the field value. Undo is one step per typing run.
- Other users' edits: the window keeps the committed story it last saw and the field value; when the committed story moved, the field's last change is rebased onto it (`TextSplice`), and the overlay revision is raised.
- Threads: the field holds the whole story; lines of all linked frames are stops with frames, so caret, selection and Up/Down cross frames.

## Progress
1. Framework overlay (Rust and TS): `live`, `revision`, event `typing`/`selection`/`revision`, `text_overlay_lines`, `text_overlay_carry`, fixtures. Written; test runs pending.
2. Engine module `ENG/🔤️text-edit` (session, typing rebase, style ranges, caret stops, overlay layer) with corpus and tests; hooks in `ENG/🖼️render-work` (`CanvasRenderInput.text_edit`, glyph gathering, meta layer), `canvas::prepare_render_work`, Blueprint transient `text_edit` (all four schemas). Not compiled yet.
3. Commands `E/🎮️commands/🔤️text-edit` wired: enum rows, args bridge, retained work and publication contracts, manifest (`editText` on Enter, `styleTextSelection`), roster fixture, label `frame_text`. Not compiled yet.
4. Hosts: React canvas overlay (selection, revision adoption, caret at end for live text, Tab inserts a tab), wgpu canvas field (typing/selection/revision). Not compiled yet.

## Closed out (2026-12-23)

### Done (written, never compiled or run)
- Framework overlay: `live`, `revision`, event `typing`/`selection`/`revision`, `text_overlay_lines`, `text_overlay_carry` (Rust, TS), React and wgpu hosts.
- Layout: `ENG/🔤️text-edit`, `E/🎮️commands/🔤️text-edit`, wiring, render-work and transient hooks; draw and raster overlays got `live: false, revision: 0`.
- `original_typing_fold()` returns `ReplaceIncoming` in `E/🕹️layout-play-app`.

### Open
- Inspector text and long-text fields still do not stream while typing.
- No inspector control for `styleTextSelection`; wgpu has no Tab; thread stops cover only the shown page; `\t` rendering unchecked.
- The double click and Enter paths are untested end to end.

### Tests that matter
- `cargo test -p semio-ui-scene-plane` (text_overlay: sessions, line builder, carries) and the text-overlay `🧪️tests/🟦️.ts` (the one TS run was cancelled while queued).
- `cargo test -p semio-s-artifact-layout-layout-engine text_edit` and `ENG/🔤️text-edit/🧪️tests/🟦️.ts`.
- Layout `editor-tests` (command ids match the manifest) and `create-layout-app` roster.
