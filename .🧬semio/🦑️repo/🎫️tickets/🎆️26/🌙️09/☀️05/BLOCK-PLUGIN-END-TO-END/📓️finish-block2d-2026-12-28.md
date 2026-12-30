# Block 2D editor lane, 2026-12-28

Paths are relative to `✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

Nothing in Rust was compiled. Every changed Rust file was parsed with `rustc -Z parse-crate-root-only`; rustfmt is not installed for the pinned toolchain.

## Root causes (confirmed in code)

- Block in the top-left corner: the scene used the document camera (230.7, 93.5, zoom 2) and set no framing.
- One dot for eleven handles: handle distance 0.36 was drawn as 0.36 canvas units under a default shape radius of 20 units. The example data was not degenerate (eleven distinct angles); the assets are unchanged. The page exports already treat an unstated radius as the farthest handle and draw 100 units per document unit; the canvas now does the same.
- All handle kinds grey: `hsl(...)` colours went to a hex-only parser.
- Exported JSON could not be pasted into `edit`: the export writes binary64 word objects, `edit` read plain numbers only.

## Changed

- `🧬️schema/📸️snapshot/🦀️.rs`: canvas projection at 100 units per document unit, shape defaulting to the handle reach, markers sized so neighbours stay apart, label below the shape, theme inks, hsl colours, framing (refits when another node kind is opened), selection highlight, gumball layer for the selection, empty state with an add-handle button.
- `✏️editor/🧮️edits/` (new): every editing gesture as one mutation list with localized refusals.
- `✏️editor/🎮️commands/`: new patch-handle, patch-handle-kind, patch-attribute, patch-author, translate-selection, rotate-selection, delete-selection, duplicate-selection; add-handle (widest free gap, selected kind, creates a kind when there is none); remove-handle-kind cascades to handles and rules; patch-node-kind also sets shape, size, colour, icon kind, unit and document description; edit accepts exported JSON.
- `✏️editor/🦀️.rs`: selection-aware routing and notices, copy/cut/paste, context menu, render with selection, keybindings (delete/backspace, mod+d, n, shift+n), internal commands hidden from the palette, size limit on `catalog:out`.
- `✏️editor/🖱️menu/` (new), `📌️panels/🔍️inspection/🦀️.rs` (selection, shape, rules, attributes, authors), `🗣️terminology/🦀️.rs` (en and de), board window `render_selected`.
- Tests: unit test counts and rows extended from 12 to 20 routes; `🧪️publication-authority` fixture gained the 2D routes (it already lacked export and import before this change); `🔣️canvas-preview.json` expects the new scale (8400 and -704 instead of 84 and -6).

## Tested

- `✏️editor/🧮️edits/🧪️tests/🟦️.ts` with `repo tools exec --light bun -- test`: 5 pass. It checks the fixture against three.js (polar moves, rotation, HSL, forest spacing). It does not execute the Rust.
- A throwaway source check that the 2D route table, publication contracts, job classifications and authority fixture agree: pass.

## Not verified

- Compilation and all Rust tests, including the new `✏️editor/🧮️edits/🧪️tests/🔬️unit/🦀️.rs`.
- Anything on screen: the fit, the label, the gumball appearing (it relies on the scene-published utility `transform` not being overridden by the window utility), dragging and rotating, context menu, clipboard round trip, inspector controls (inspector edit loss is another agent's investigation), palette hiding, keybinding conflicts.

## Missing

- Marquee selection. The canvas host previews a local rectangle but selects nothing when it also picks on click, and pointer actions carry no zoom to convert the drag path. Smallest fix, in the renderer lane: in `Canvas2dHost/🗂️layers-session/🟦️.ts` call `onPick` with the region ids from `previewRegion`; then add `localDrag: "rectangle"` to the 2D meta layer. Multi-select works by shift-click, select all and tree selection.
- A handle must be selected before it can be dragged; a plain click on an already selected handle is taken by the drag overlay.
- Camera mutations (`move-camera2d`, `scale-camera2d`) still have no producer: the camera stays local to the window.
- No search, no arrow-key nudge. Compatibility rules are offered and listed as buttons; selecting a rule is not possible.
- `setActiveExample` with an empty id still loads the empty document (an existing law requires it); it is no longer offered in the palette. Unknown ids and invalid JSON now answer with a notice.
- The older ticket journey `📓️block2d-pick-journey.md` uses the previous canvas coordinates.
- The publication-authority oracle expects `self.owners.close_step(grant.retained_grant())`; the 2D source says `close_step(effect)`. Present before this change.
