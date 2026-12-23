# Keyboard access of the 34 panel-only and gesture-only points, 2026-12-23

The 34 are the ones named in `raster-feature-audit-2026-12-23.md`. Read from code: live tree plus the unapplied `second-wave-mount.patch`. **Nothing was run**: no browser, no native window, no patch applied.

## Result

| Verdict | Count | Points |
| --- | --- | --- |
| yes, both hosts | 2 | N12, N18 |
| partly: React works, native wgpu does not | 25 | L6 to L11, M1 to M4, S5, S6, S7, S11, P5, X3, X4, X7, A5, A6, A8, Z3, N5, N6, N19 |
| partly: React only while no layer is selected, native wgpu does not | 6 | X8, X9, Z4, Z5, Z6, N11 |
| not verified | 1 | N1 |
| no in both hosts | 0 | |

Two gaps cause almost all of it.

### G0. Native wgpu: the keyboard cannot enter a panel, a tool option or a canvas (M, framework)

- The Tab ring is the shell chrome controls plus the dock windows: `⚓️dock/⌨️keyboard-and-palette/🦀️.rs:102` (`keyboard_ring`), walked by `⌨️keyboard/🦀️.rs:961` (`advance_keyboard_ring`), which only sets the active window.
- The chrome publication drops every retained content node: `🪀️view-panels/🎨️theme-file-import-and-accessibility/🦀️.rs:188` (`chrome_accessibility_nodes`, filter on `retained_hit_windows`).
- Keys reach content only when a retained surface already has focus (`🚶️session/🖱️pointer-input/🦀️.rs:9`, `retained_keyboard_focus`; dispatch at `⌨️keyboard/🦀️.rs:825-838`). I found that focus being set only by a pointer press, by an assistive technology's focus or activate event, by the time-travel auto focus and from inside already focused content.
- So with a keyboard alone (no assistive technology, no click) no inspector row, layer row, tool option or paint-2d key is reachable. The browser build with its ARIA mirror was not verified.
- Needed: a keyboard way from a ring stop into that window's or panel's first tab stop (`first_tab_stop` exists in the event router) and back out. Controls themselves are fine once focused (below), so this one fix makes the 25 "React works" rows "yes"; the 6 rows of G1 and N1 need it too.
- Paths are under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/`.

### G1. React: a layer selection cannot be emptied with the keyboard (S)

- View aids, Canvas Size and Image Size are built only when no layer is selected (`I:277-279`).
- The framework binds `escape` to `clearSelection` only if the chord is free (`🛂️manifest/⌨️shortcuts/🟦️.ts:151`); raster takes `escape` for the filter reset (`E/🔌️app-assembly/🦀️.rs:387`). `clearSelection` is not in the palette.
- The React tree key handler ignores Ctrl and ⌘ (`🌳️Tree/⌨️roving/🟦️.ts`, `handleTreeKeyDownV1`), so there is no Ctrl+Space toggle. wgpu has it, behind G0.
- Not verified: whether a tree context menu offers a clear, and whether a freshly opened document starts with nothing selected (the "while no layer is selected" verdict assumes it can).
- Needed: a free chord for `clearSelection`, or let raster's `escape` clear the selection when there is no filter draft, or show the three sections with a selection too.

## The generic controls (checked once)

| Control | React | wgpu, once focus is inside |
| --- | --- | --- |
| Action row (tree row with target) | yes: roving tab stop, arrows, Enter clicks the row | yes: Enter or Space (`🌳️tree-roving-and-keys`, `select_tree_row`) |
| Toggle, select, number and text input in a row | yes: native elements in tab order; input commits on Enter or blur | yes: `⌨️widget-keyboard-and-commit/🦀️.rs` (Toggle Enter, select keys), blur commit in `set_focus` |
| Section header, also a closed one | yes: `role="button"`, `tabIndex` 0 from `↕️Collapsible` | yes: focusable disclosure, Enter or Space |
| Tool option (window measure) | yes: the same native controls; the panel as a whole not traced | same retained controls (`🔲️windows/🧾️panel-records`) |

## The 34

`E` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `I` = `E/📌️panels/🔍️inspection/🦀️.rs`, `O` = `…/🔍️inspection/🌈️operations/🦀️.rs`, `Z` = `…/🔍️inspection/📐️size/🦀️.rs`, `V` = `…/🔍️inspection/🧭️view-aids/🦀️.rs`, `T` = `E/🎭️modes/✏️edit/🛠️tools/🦀️.rs`, `RH` = `…/🧱️elements/🖌️Paint2dHost`, `patch` = in `second-wave-mount.patch`. Line numbers are the live files. "G0" in the wgpu column: the control would work, the keyboard cannot get there.

| ID | Point | Control or gesture | React | wgpu | Verdict | A keyboard user needs | Effort |
| --- | --- | --- | --- | --- | --- | --- | --- |
| L6 | Rename layer | name input `I:81,201`; F2 on the layer row `E/📌️panels/🗿️artifact/🦀️.rs:130` | yes | G0 | partly (React) | G0 | shared |
| L7 | Lock | toggle `I:201` | yes | G0 | partly (React) | G0 | shared |
| L8 | Visibility | toggle `I:201` (`toggleLayerVisible` is registered, not in the palette, no chord) | yes | G0 | partly (React) | G0 | shared |
| L9 | Opacity | number input `I:201` | yes | G0 | partly (React) | G0 | shared |
| L10 | Blend mode | select `I:201` | yes | G0 | partly (React) | G0 | shared |
| L11 | Merge down | action row `I:247` | yes | G0 | partly (React) | G0 | shared |
| M1 | Mask add, enable, invert, link, transform | toggles and inputs `I:209-222`; invert, link and transform need the mask target (`T` tool option) | yes | G0 | partly (React) | G0 | shared |
| M2 | Mask from selection | action row `O:102`; selection by `mod+a` or keyboard marquee | yes | G0 | partly (React) | G0 | shared |
| M3 | Paint into mask | target option `E/🎭️modes/✏️edit/🛠️tools/🎭️target/🦀️.rs:32`; keyboard pixel cursor and Enter on the canvas (`RH/✍️editing/🟦️.tsx:991`, `paint/⌨️keyboard/🦀️.rs:43`) | yes | G0 | partly (React) | G0 | shared |
| M4 | Clipping mask | toggle `I:201` | yes | G0 | partly (React) | G0 | shared |
| S5 | Colour-range selection | action row `O:90` | yes | G0 | partly (React) | G0 | shared |
| S6 | Feather | action row `O:90`, radius input `O:93` | yes | G0 | partly (React) | G0 | shared |
| S7 | Grow or shrink | action rows `O:90`, radius input `O:93` | yes | G0 | partly (React) | G0 | shared |
| S11 | Add, subtract, intersect | select option of the selection tools `T:12-13` | yes | G0 | partly (React) | G0 | shared |
| P5 | Fill selection | action row `O:82` | yes | G0 | partly (React) | G0 | shared |
| X3 | Flip | action rows `O:105`; `h`, `v` in free transform on the canvas | yes | G0 | partly (React) | G0 | shared |
| X4 | Rotate 90° | action rows `O:108` | yes | G0 | partly (React) | G0 | shared |
| X7 | Numeric crop and resize | grid inputs `O:116`, action rows `O:123` | yes | G0 | partly (React) | G0 | shared |
| X8 | Canvas size | inputs, anchor, apply row `Z:62-67`, section closed by default | only with no selection | G0 | partly | G1, G0 | S + shared |
| X9 | Image resize | inputs, filter, apply row `Z:69-74`, section closed by default | only with no selection | G0 | partly | G1, G0 | S + shared |
| A5 | Blur | filter select `O:42`, amount, Apply row `O:63` | yes | G0 | partly (React) | G0 | shared |
| A6 | Sharpen | same as A5 | yes | G0 | partly (React) | G0 | shared |
| A8 | Invert | action row `O:105` | yes | G0 | partly (React) | G0 | shared |
| Z3 | Recenter | Navigator: Enter (`RH/🟦️.tsx:329-337`, `⚙️EngineCanvas/…/🖌️paint2d/🦀️.rs:1054`); pointer drag `RH/🟦️.tsx:721`; `recenterComposite` not in the palette | yes | G0 | partly (React) | G0 | shared |
| Z4 | Rulers | toggle `V:29`, section closed by default | only with no selection | G0 | partly | G1, G0 | S + shared |
| Z5 | Guides | ruler strips Enter and guide sliders arrows, Delete (`RH/📏️view-aids/🟦️.tsx:159-181`); numeric rows `V:35-44`. wgpu canvas guides are pointer only (`paint/🧭️view-aids/🦀️.rs:119-166`), the numeric rows are its only keyboard way | move and remove existing guides: yes; add: needs rulers shown or `V`, both behind G1 | G0 | partly | G1, G0 | S + shared |
| Z6 | Snapping | toggle `V:29` | only with no selection | G0 | partly | G1, G0 | S + shared |
| N1 | History panel | framework time-travel panel | **not verified**: its rows were not traced | undo and redo chords work; rows G0 (starting a history edit moves focus into the editor) | not verified | trace the React rows; G0 | unknown + shared |
| N5 | Pressure sensitivity | toggles `pressureSize`, `pressureOpacity` in the brush and pencil options (patch, `🌈️paint-tools` `presets`) | yes (keyboard strokes carry no pressure) | G0 | partly (React) | G0 | shared |
| N6 | Alpha lock | inspector toggle `alphaLocked` (patch, `I` `field_row`) | yes | G0 | partly (React) | G0 | shared |
| N11 | Auto-select layer | click pick; Enter and Shift+Enter pick at the view centre with the move tool (patch: `RH/✍️editing/🔄️transform`, `paint/🕹️navigation-tool` `auto_pick_key`); on/off toggle in `V` (patch) | pick: yes; toggle: only with no selection | G0 | partly | G1, G0; picking a layer elsewhere than the centre means panning first | S + shared |
| N12 | Layer thumbnails | shown automatically, nothing to operate | yes | yes | yes | nothing | none |
| N18 | Drop an image file on the canvas | drop (patch); keyboard twin: command Import Image (`importPng`, palette, `E/🔌️app-assembly/🦀️.rs:139`) | yes | yes | yes | nothing | none |
| N19 | Stroke selection | width, position, opacity and action rows `E/📌️panels/🔍️inspection/🖊️stroke/🦀️.rs` (mounted by the patch) | yes | G0 | partly (React) | G0 | shared |

`paint/` = `🧰️framework/🔨️modules/🗺️surface/🎨️paint/`.

## Order

1. G0 (M): one framework change, 25 rows alone, part of 7 more.
2. G1 (S): six rows (with G0).
3. N1: trace the React history panel rows.

A test should pin each: a keyboard-only journey per host that starts with nothing focused, reaches an inspector row, operates it, leaves the panel and paints one keyboard stamp.
