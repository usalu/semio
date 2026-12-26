# pkg A (ccy-1225): rows 5, 16, 10

Written in `/Users/ueli/.frz/ccy-pA` only. **Nothing was compiled or run** (no cargo, build or git).

`A` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`

## Row 5: move, rotate, mirror, copy of terrains and revision clouds

**Existed:** grips for cloud corners and terrain points. `placement()` knew neither kind, so the menu entries and keys armed tools that did nothing.

**Changed**
- Vocabulary: `Placement::Terrain { points, boundary }` and `Placement::RevisionCloud { boundary }`. `move-elements`, `rotate-elements`, `mirror-elements`, `copy-elements` and `array-elements` work on both; undo uses the existing inverses (`place-elements`, `delete-elements`).
- A terrain takes its building pads with it (move, rotate, mirror, copy, array, align).
- `place-elements` JSON schema gained `Terrain`, `RevisionCloud` and the missing `BuildingPad`.
- Pins: mirror in place ignored pins for every element kind; it now refuses. Terrain `points` count as a pinned field (so `set-terrain` of points on a pinned terrain is refused too).
- Tools: clouds are picked and ghosted from their authored corners, only in a plan window that shows the cloud's view. Terrain and pad coordinates are converted from plan to site frame, so a shifted or turned building no longer moves them wrongly; a mixed selection then writes two mutations in one step.
- Not offered: context menu move/rotate/copy/mirror when the selection is only clouds the window does not show (sheet, section or elevation clouds, 3D window); align tool on terrains and clouds; copy of either to other storeys (see follow-up 2).

**Tests:** `sites` cases in `A/🧪️tests/🧫️fixtures/🧙️modify/🔣️.json`, `sites()` in `A/🧪️tests/🧙️modify-bim-1/🐍️.py`, one Rust test in `A/🧬️schema/🧬️mutations/🧙️modify/🧪️tests/🔬️unit/🦀️.rs`; menu assertion in the completeness test.
The fixture numbers were checked with a separate complex-number computation; **the shapely oracle was not run** (not installed in `.venv`).

**Follow-up 1: mirror pin fault as its own patch (apply first)**
`~/.frz/ccy-pM` holds only that fix and its test: `A/🧬️schema/🧬️mutations/🧙️modify/👯️copies/🦀️.rs` (3 lines before `Ok(Placed …)`) and `A/🧬️schema/🧬️mutations/🧙️modify/🧪️tests/🔬️unit/🦀️.rs` (one test before `fn joined_model`). Both hunks are identical in ccy-pA.
`ccx` has the same fault: its `copies`, `pin-guard` and `mirror-elements` diff and inverse files are byte-identical to the unfixed base. Its unit test file differs (it lacks a later test at the end), but the new test's insertion point exists there.

**Follow-up 2: clipboard and cloud pins (no schema change)**
- Copy, cut and paste carry terrains (with pads) and revision clouds. Copy-to-storeys drops them, and refuses if nothing else is selected (in the `copy-elements-to-storeys` mutation itself they behave like grid lines).
- Revision clouds can be pinned: `pin-elements` accepts them; `set-revision-cloud` (outline), `delete-revision-cloud`, move, rotate and mirror refuse while pinned.
- Tests: terrain copy/paste in the clipboard unit tests against the shapely `sites` translation; a pinned cloud in the modify unit test.
- Extra files: `set-revision-cloud/🔺️diff`, `delete-revision-cloud/{🔺️diff,↩️inverse}`, `pin-elements/🔺️diff` (all under `A/🧬️schema/🧬️mutations`), `A/✏️editor/📋️clipboard/🦀️.rs` and its unit test, `A/✏️editor/🎮️commands/📋️clipboard-actions/🦀️.rs`.

**Follow-up 3: shifted or turned buildings, pin marks**
- Paste, duplicate and `copy-elements-to-storeys` now turn the plan vector into site coordinates for terrains and pads (`survey_frame` in the modify kernel); paste anchor and ghost are converted to plan coordinates. The building is that of the target storey, else the first one on the terrain's site.
- Fixture `sited` (origin 10,5, turned 90 degrees), `sited()` in the oracle, one clipboard unit test.
- The plan shows the pin mark for pinned terrains, pads and clouds, placed from their drawn linework.
- Extra files: `A/🧬️schema/🧬️mutations/🧙️modify/🦀️.rs`, `A/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs`.

**Open**
- The new plan pin marks have no test.
- No test drives the editor gestures or the diff of a terrain with pads.
- Dragging a terrain contour with the select tool now moves the terrain.

## Row 16: DXF model import

**Existed:** command `importDxfModel` on `mod+alt+i` (developer tools on macOS), no button.
**Changed:** chord is `mod+alt+x` (no binding or shell chord uses it; no browser or macOS use known to me, not tried in a browser). Button "Import DXF as Elements" / "DXF als Bauteile importieren" in the plan and section windows' underlay measure group, next to the underlay import. The shortcut test now rejects developer-tool chords (`mod+alt|shift` + `i`/`j`/`c`, `mod+alt+u`).

## Row 10: empty conflicts list

**Existed:** React and wgpu showed "Settings unavailable" / "Unavailable".
**Changed:** new label `ui.conflict.empty` / wgpu `conflict.empty`: "No conflicts" / "Keine Konflikte"; wgpu test asserts EN and DE. React has no new test.
The History panel itself has no such empty row (its "unavailable" row is for pruned entries and was left alone). The Default apps tab has the same wording defect when empty and was not changed.

## Changed files

- `A/🧬️schema/🧬️mutations/🧵️elements/🦀️.rs`
- `A/🧬️schema/🧬️mutations/🧙️modify/🗺️map/🦀️.rs`
- `A/🧬️schema/🧬️mutations/🧙️modify/👯️copies/🦀️.rs`
- `A/🧬️schema/🧬️mutations/🧙️modify/🧪️tests/🔬️unit/🦀️.rs`
- `A/🧬️schema/🧬️mutations/🚚️move-elements/🔺️diff/🦀️.rs`
- `A/🧬️schema/🧬️mutations/🎡️rotate-elements/🔺️diff/🦀️.rs`
- `A/🧬️schema/🧬️mutations/📋️align-elements/🔺️diff/🦀️.rs`
- `A/🧬️schema/🧬️mutations/📌️pin-guard/🦀️.rs`
- `A/🧬️schema/🧬️mutations/🪧️place-elements/🧬️schema/🔣️.json`
- `A/✏️editor/🧵️gestures/🚚️transform/🦀️.rs`
- `A/✏️editor/🧵️gestures/👯️duplicate/🦀️.rs`
- `A/✏️editor/🧵️gestures/✂️reshape/🦀️.rs`
- `A/✏️editor/🖥️play-app/🦀️.rs`
- `A/✏️editor/🎛️chrome/🦀️.rs` (shared, one line and its docstring)
- `A/✏️editor/📋️manifest/🦀️.rs` (shared, one chord)
- `A/✏️editor/🧪️tests/⌨️completeness/🦀️.rs`
- `A/🧪️tests/🧫️fixtures/🧙️modify/🔣️.json`
- `A/🧪️tests/🧙️modify-bim-1/🐍️.py`
- `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🤝️collaboration/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📚️I18n/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📌️ChromePanels/📱️settings-defaults-and-conflicts/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📖️shell-vocab/🏠️host-conflict-and-plugin-vocab/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎛️prefs/⚙️settings-and-dock-persistence/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🖥️wgpu-display-conflicts-marketplace/🦀️.rs`

No Cargo dependencies or lock edges changed.

## Reading of follow-ups 2 and 3 and of `ccy-pM` (second reader, nothing compiled or run)

No defect found that needed an edit.
Open, a design choice: a pasted revision cloud keeps its view (`on`), so pasting it in another plan view creates it where that window does not show it.

The open point is fixed: a revision cloud of another view, pasted into a plan (tool, paste in place, platform paste), is put on that plan's view (`Clipping::onto`, one unit test, not run). A cloud of a sheet stays on its sheet, for its numbers are paper coordinates.
