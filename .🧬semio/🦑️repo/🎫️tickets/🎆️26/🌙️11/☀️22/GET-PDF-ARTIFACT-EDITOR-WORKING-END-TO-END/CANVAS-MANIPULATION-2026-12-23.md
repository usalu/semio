# 🖐️ Direct manipulation in the PDF 1.7 page editor

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor`, `P` = `B/🖼️page`, `C` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost`.

## Design

- **Pure core** `P/🖐️manipulation/🦀️.rs`: `press` / `drag` / `release` / `nudge` over a snapshot, `apply_changes` for the commit, overlay layers for preview, handles, marquee and the text field.
- **State**: the open gesture and the edited run are strings (`gesture`, `editing`) of the ephemeral local transient (`B/🫧️transient`, schema first). Moves publish only that; the document is untouched until release.
- **Commit**: one `transform-objects` action with all changes, one `SetPageContent` per page, so one undo step. Cancel or a press that travels less than 3 screen px commits nothing.
- **Preview**: ghost layers (composed transform, 0.7 opacity) and dashed frames in `overlay_layers_json`; the painted document is reused (`PreparedScenePages::with_overlay`, added in the plugin window module). Past 64 KiB or 100 objects only frames are shown.
- **Handles**: 8, on a single selection, constant screen size, hit radius 12 px (22 px touch). Image corners keep the ratio; shift inverts. Other handles keep it with shift.
- **Keys**: arrows 1 pt, shift+arrows 10 pt, Enter edits the selected run.
- **In-place text**: no host facility existed. New domain-neutral meta layer `textEdit` (`C/🧬️schema/🔣️text-edit/🔣️.json`), React field `C/✏️text-edit/🟦️.tsx`, wgpu twin in `C/🎯️targets/🧊️wgpu` + scene input, canvas paint and shell keyboard. Commit goes through `set-text`.
- **Pointer wire**: press carries `zoom` (both hosts) and `pointerType` (React); double click carries `worldX`/`worldY` (both hosts).
- **Hidden layers**: handles, moves, nudges and the text field follow the view's layer toggles; a hidden object gets none.
- **Armed placement**: an off-page press keeps the insert armed; the hint stays (tested).

## PDF 1.4 canvas

1.4 pages keep size and text only, so its canvas now offers an explicit list (`VIEW_ACTIONS` in the 1.4 `🔭️canvas/🦀️.rs`) instead of every shared view action: zoom, navigation, find, placement, page range, and `edit-text` / `commit-text-edit` / `cancel-text-edit` (commit goes through `set-text`). Not offered: `canvasDoubleClick` (1.4 pointer tools are not the shared pointer work), nudges, arrange, duplicate, replace, `toggle-layer`, `go-to-target`, and `delete-selection` (it forwards `delete`, which 1.4 refuses). Keybindings, the view-controls window and the kit rosters follow the same list; the view controls no longer show replace inputs in 1.4.

## Stale expectations changed

- Long document, lane spread: sheets are outlined 16 per side of the window, which a 20-page document clips (`saturatedPages`).
- Long document, page strip: a request past the end is clamped by the tree window to `total - requested rows`.

## Results

- Page editor suite, sources of 07:55 (`🗑️generated/cargo/editor-build.result`): 159 passed, 3 failed. All 7 `canvas_manipulation` tests pass, including double click and hidden layer. The failures are two `carry_export` tests and `navigation::search_and_listing_skip_what_the_view_hides`, none of them manipulation tests.
- React (vitest): text edit 7/7, input contract 41/41, gesture sample lane 14/14, page window 26/26, peer presence 3/3. `capture-cancel` through `repo test-file` exited 1 without usable output and was not re-run.
- PDF 1.4 canvas (`semio-s-artifact-stdio-pdf14-canvas`): **not compiled or run**; queued as `canvas-test`.
- wgpu: **not compiled**; covered by the coordinator's `shell-final` run.

Double click: the earlier failure was the test reading the wrong schema key. The test now sends the React host's argument shape and checks that the painted page window carries the field in its overlay lane. Command routing through the registered app was inspected, not run.

## Unproven / limits

- Nothing was tried in a running app.
- wgpu text field: no test; upright even on a turned page (React turns it), no caret movement, selection, IME or blur commit (a press outside commits). wgpu sends no pointer type, so touch handles use the 12 px radius there.
- React re-parses the folded layer list on every overlay change.
- No third-party reference output validates the Rust geometry; Ajv validates the `textEdit` fixture, the Rust test only checks its required keys.
