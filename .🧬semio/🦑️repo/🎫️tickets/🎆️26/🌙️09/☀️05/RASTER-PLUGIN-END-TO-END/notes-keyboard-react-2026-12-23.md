# G1: view aids, Canvas Size, Image Size with a layer selected (X8, X9, Z4, Z5, Z6, N11)

Patch: `keyboard-react-selection.patch` (`patch -p1`, unapplied). No editing patch: nothing under `✍️editing` or `Paint2dHost` is touched.

## Design
- A second tab in the Details group, "Image" / "Bild" (`raster.panel.image`, body `raster.play.image`), holds the three sections with any selection. All three start open.
- The sections leave Inspection, so they have one home. Inspection with no selection shows the colours only.
- No new shortcut and no clearing: nothing has to be deselected, and the selection survives.
- Why not "always show them in Inspection": a UI document holds 128 nodes and a selected layer's inspector already fills most of them; view aids with 12 guides plus both forms need about 80 more.
- Why not a Deselect chord: it loses the selection the person wants to keep, and focus has to travel to the tree and back.
- Keymap: unchanged, so there is no new conflict and nothing new to customise.
- Declared once in Rust (`image_definition`, `render_image`); both hosts read it.
- Row ids stay `raster-inspector.*` and the view-aid and size files stay where they are, so the unapplied second wave still applies to them. N11's toggle (second wave, view-aid rows) therefore lands in the new tab.
- The layer-operation progress and Cancel controls now show in this tab too (Image Size is a long job).

## Second wave
`second-wave-mount.patch` hunks for the four files both patches touch apply with mine in either order without offset or fuzz, except one hunk of the fault-notices fixture, which already fails on the live tree without this patch.

Found in the second wave, not changed here: its `view-auto-select` row makes the view section 33 rows with 12 or more guides (4+1 toggles, spacing, 2 add, 24 guide rows, clear), above `fixedListItems` 32. `LISTED_GUIDES` in `🧭️view-aids` should drop to 11.

## Tests
- Fixture `…/🔍️inspection/🧪️tests/🧫️fixtures/🎛️selection/image-panel.json`.
- TS `…/🔍️inspection/🧪️tests/🖼️image/🧪️.test.ts` (Ajv plus source checks).
- Rust `image_panel_offers_the_document_sections_with_any_selection`, replacing `inspector_offers_document_sections_only_without_a_selection`.

## Run
- `patch -p1 --dry-run` on live: clean.
- The TS test on a scratch copy with the patch (also with the second wave first): 3 pass.
- `rustfmt` parse of the four patched Rust files: no errors. The Rust test was not compiled or run.

## Not verified
- No browser run.
- Native wgpu still needs G0 (keyboard cannot enter panels).

## Keyboard-only journey (React)
`🧑‍🎨engine/🧪️tests/⌨️raster-keyboard-journey/🟦️.tsx`, fixture beside it under `🧫️fixtures`, registered in the React vitest config. EN and DE: brush by `b`, size by `]`, one dab, select the second layer, set its opacity, open the Image tab, `mod+z`; no pointer event occurs.

- Real: `PanelTabBar`, the UI-contract interpreter (tree, rows, number input), `PixelEditingOverlay`, the shell's focus guards and chord matchers, the tool keys and undo chord read from the Rust sources.
- Stood in: the raster guest (state, undo, the three panel bodies, so the Image tab's forms are placeholder rows), the shell's `ShellHost` keydown listener (rebuilt from its shipped helpers in its order), canvas 2D context, `ResizeObserver`, `scrollIntoView`, UI language.
- The new tab is reachable: it is a native `button` in the tab bar, reached by Tab and pressed with Enter. No fix was needed.

Run: a temporary copy in the ticket (removed) with a minimal vitest config using the aliases of the React config, 2 of 2 passed. The React config itself needs `SEMIO_VITEST_POLICY` and was not used. Two files the live tree imported were absent at run time and were stubbed: `🗣️Interpreter/📎️file-answer/🟦️.tsx` and `🖋️drawing/🧵️textures/🟦️.ts`.

## Painting by keyboard today (React, no change made)
Works. Focus the canvas (Tab; role `application`, name "Image editor"). Arrows move a pixel cursor that starts at the layer centre, 1 px per press and 8 px on key repeat. Enter or Space stamps ONE dab at the cursor (a two-point stroke). There is no continuous keyboard stroke: a line takes a dab per pixel. Shift+arrows sets an anchor used by marquee tools and as the smudge drag start, not by brush, pencil or eraser. `[` and `]` change the brush size by 1. A layer must be selected.

Read from code, not tested: with a plain button focused (for example a tab), `ShellHost` returns before the tool shortcuts (`controlOwnsKeyboardEvent`), so `b` does nothing until focus leaves the button. No editing patch was made.

## React behaviour changed (for the native alignment)
- View aids, Canvas Size, Image Size: from Inspection (no selection only) to the Image tab (always).
- Inspection with no selection shows the colours only.
- The three sections start open (were closed).
- Layer-operation progress and Cancel also appear in the Image tab.
- No key, focus order rule or canvas behaviour changed. All of it comes from the Rust definitions, so native gets it too.

## Update for the second wave
`keyboard-react-selection.patch` now applies on top of `second-wave-mount-live.patch` and requires it: the second wave's guide-capacity test is moved to the Image tab. See `notes-keyboard-lines-2026-12-23.md`.
