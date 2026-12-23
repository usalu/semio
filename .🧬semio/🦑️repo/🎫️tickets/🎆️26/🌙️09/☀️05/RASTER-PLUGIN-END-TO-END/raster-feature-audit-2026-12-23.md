# Raster image editor: feature audit (2026-12-23)

Read-only audit. No cargo, no builds, no tests, no servers, no git-mutating commands, no source edits. Labels come from reading source. The phase-3 notes say the Rust written in the four sessions was never compiled, so every "complete" below is a source-chain label, not a verified run.

## Abbreviations

- `RX` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any` (raster plugin subset). `E` = `RX/✏️editor`.
- `PT` = `🧰️framework/🔨️modules/🗺️surface/🎨️paint` (surface paint host, Rust; wgpu side).
- `W` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🖌️paint2d` (wgpu engine that feeds PT).
- `RH` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost` (React host).
- `FW` = `🧰️framework`. `FWE` = `FW/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements` (renderer elements, where the React and wgpu shell live).
- Line numbers are from the files as they are now.

## Method

1. The 39 features labelled partial or absent on 2026-12-22 were followed link by link: visible control, registered tool or command, mutation, undo, test. Each link was opened in its file.
2. Canvas tools were checked in both hosts separately (PT/W for wgpu, RH for React).
3. Keyboard use was checked per tool in both hosts (`E/🎭️modes/✏️edit/🦀️.rs:15-35` lists the 21 tools with keys).
4. Every new label was checked against `E/🗣️terminology/🦀️.rs` (269 `native_en` rows, all with a `native_de`) and the app-assembly pairs.
5. Common pixel-editor features in neither list were searched for in RX, PT, W, RH, and the framework renderer and shell. "No" means no source hit for the feature's identifiers, not a proof of absence.
6. The 41 features that were complete are carried over unchanged. They were not re-checked in this pass.

## Summary

| Count | Value |
|---|---|
| Original features | 80 |
| Re-checked (partial or absent on 12-22) | 39 |
| Carried over unchanged (complete on 12-22, not re-checked) | 41 |
| Re-checked: partial → complete | 11 |
| Re-checked: partial → partial | 3 (U3, U4, I4) |
| Re-checked: absent → complete | 20 |
| Re-checked: absent → partial | 2 (L13, A2) |
| Re-checked: absent → absent | 3 (I5, C3, C4) |
| **Labels after this pass, all 80: complete** | **72** (41 carried + 31 re-checked) |
| **Labels after this pass, all 80: partial** | **5** (U3, U4, I4, L13, A2) |
| **Labels after this pass, all 80: absent** | **3** (I5, C3, C4) |
| New features assessed (N1 to N19) | 19 |
| New features that exist | 0 (N7 and N8 have pieces, listed in the table) |
| New features absent | 19 |

Keyboard: all 21 tools have a shortcut key (`E/🎭️modes/✏️edit/🦀️.rs:15-35`). The pixel tools, the transform tools and the text and shape tools have a keyboard path in both hosts (RH `✍️editing/🟦️.tsx` keyboard handler; PT `⌨️keyboard/🦀️.rs:240-341`, `🕹️transform-tool/🦀️.rs:468-522`, `🔤️content-tool/🦀️.rs:203-228`). One exception: the lasso (S3, `l`) selects a rectangle by keyboard in both hosts, not a polygon (RH lasso branch; `PT/⌨️keyboard/🦀️.rs:299-303`). The select-layers tool (`v`) is keyboard-driven through the manifest's `alt+arrow` layer commands (`app-assembly/🦀️.rs:377-380`); this was not traced per host.

Labels: every terminology row has an English and a German value. Two raster fault notices have no published EN/DE text, and one published notice is stale (see "Label check" below).

## Table

Columns: **12-22** is the label on 2026-12-22. **Now** is the label after this pass. **Keyboard** applies to tools only. **EN/DE** is the label-pair check.

| ID | Feature | 12-22 | Now | Chain (file:line) | Missing link or limit | Keyboard | EN/DE |
|---|---|---|---|---|---|---|---|
| L1 | Add layer (pixel, group, adjustment) | complete | complete (carried) | not re-checked | — | — | — |
| L2 | Duplicate layer | complete | complete (carried) | not re-checked | — | — | — |
| L3 | Delete layer | complete | complete (carried) | not re-checked | — | — | — |
| L4 | Reorder layers | partial | **complete** | Tree row draggable `E/📌️panels/🗿️artifact/🦀️.rs:116`; drop dispatches `moveLayer` `:154`; bridge `E/🔁️action-bridge/🦀️.rs:202`; command `E/🎮️commands/🚚️move-layer/🦀️.rs:18-40`; mutation `RX/🧬️schema/🧬️mutations/↔️move-layer`; undo: document mutation | Drop handling is framework tree code (`FWE/🗣️Interpreter/🧱️node-tree/🟦️.tsx:239-241`); not run | — | yes (`app-assembly/🦀️.rs:210` "Move Layer / Ebene verschieben") |
| L5 | Group layers | partial | **complete** | `groupLayers` `E/🔌️app-assembly/🦀️.rs:211`; bridge `E/🔁️action-bridge/🦀️.rs:203`; command `E/🎮️commands/🗂️arrange-layers/🦀️.rs:277` (group_layers); 2 test files in `arrange-layers` | Selection rule of the group command not read | — | yes (`app-assembly/🦀️.rs:211`) |
| L6 | Rename layer | complete | complete (carried) | not re-checked | — | — | — |
| L7 | Lock layer | complete | complete (carried) | not re-checked | — | — | — |
| L8 | Layer visibility | complete | complete (carried) | not re-checked | — | — | — |
| L9 | Layer opacity | complete | complete (carried) | not re-checked | — | — | — |
| L10 | Blend modes | partial | **complete** | Typed enum `RX/🧬️schema/📐️layer-model/🦀️.rs:160` (16 variants, `ALL` at `:198`); mutation `change-layer-blend-mode` takes `RasterBlendMode`; patch validation `E/🎮️commands/🩹️patch-layer/🦀️.rs:25,108,118` | Blend formulas not reviewed (framework) | — | yes (`inspection/🦀️.rs:55,199`) |
| L11 | Merge down | complete | complete (carried) | not re-checked | — | — | — |
| L12 | Flatten image | complete | complete (carried) | not re-checked | — | — | — |
| L13 | Merge or flatten a selected set | absent | **partial** | `mergeLayers` `app-assembly/🦀️.rs:221`; bridge `action-bridge/🦀️.rs:213`; command `E/🎮️commands/🧲️merge-layers` (sync handler refuses, job in `🧵️work`); rules `E/🖱️selection/🦀️.rs:62-63`, notices `RX/🧬️schema/📢️fault-notices/🦀️.rs:147-152` | Only adjacent, visible, normal-blend, non-adjustment layers in one group. No flatten of a selected set (flatten replaces all layers) | — | yes (`app-assembly/🦀️.rs:221` "Merge Selected Layers") |
| M1 | Layer mask: add, remove, enable, invert, link, transform | complete | complete (carried) | not re-checked | — | — | — |
| M2 | Mask from selection | complete | complete (carried) | not re-checked | — | — | — |
| M3 | Paint into mask | complete | complete (carried) | not re-checked | — | — | — |
| M4 | Clipping mask | absent | **complete** | Inspector toggle `E/📌️panels/🔍️inspection/🦀️.rs:98`, rows `:199`, value `:53`; `patchLayer` field `clipping` `E/🎮️commands/🩹️patch-layer/🦀️.rs:21`; mutation `RX/🧬️schema/🧬️mutations/✂️change-layer-clipping/🦀️.rs:11-35`; compositing `FW/🔨️modules/🔲️pixels/🧩️compositing/🦀️.rs:149-172`; tree marker `E/📌️panels/🗿️artifact/🦀️.rs:106-107` | Clipping tests are fixtures plus the compositor cases the notes describe; Rust not compiled | — | yes (`terminology` clipping_mask "Clipping mask / Schnittmaske") |
| S1 | Rectangle select | complete | complete (carried) | not re-checked | — | yes (`m`) | — |
| S2 | Ellipse select | complete | complete (carried) | not re-checked | — | yes (`o`, added after 12-22) | — |
| S3 | Lasso select | complete | complete (pointer) | not re-checked | Keyboard creates a rectangle, not a polygon (`RH` lasso branch; `PT/⌨️keyboard/🦀️.rs:299-303`) | **partial** (rectangle only) | — |
| S4 | Magic wand | complete | complete (carried) | not re-checked | — | yes (`w`, Enter at cursor) | — |
| S5 | Colour-range selection | absent | **complete** | Row `E/📌️panels/🔍️inspection/🌈️operations/🦀️.rs:90` (`colorRange`, label `selection_color_range`); command `E/🎮️commands/🎯️select-pixels/🦀️.rs:99,205` | Selection is session config (`select-pixels/🦀️.rs:450` `Emit::config`), so it is not in document undo | Panel row only | yes (`selection_color_range` "Select Color Range / Farbbereich auswählen") |
| S6 | Feather selection | absent | **complete** | Row `operations/🦀️.rs:90` (`feather`); refinement `RX/🧬️schema/🎯️selection/🪄️refinement/🦀️.rs:16-18`; radius `setSelectionRadius` `app-assembly/🦀️.rs:245`; tests in `🪄️refinement/🧪️tests` | Selection is session config, not undoable | Panel row only | yes (`selection_feather`) |
| S7 | Grow or shrink selection | absent | **complete** | Rows `operations/🦀️.rs:90` (`grow`, `shrink`); same refinement file | Selection is session config, not undoable | Panel row only | yes (`selection_grow`, `selection_shrink`) |
| S8 | Invert selection | complete | complete (carried) | not re-checked | — | yes (`mod+shift+i`, `app-assembly/🦀️.rs:384`) | — |
| S9 | Select all | complete | complete (carried) | not re-checked | — | yes (`mod+a`, `app-assembly/🦀️.rs:382`) | — |
| S10 | Deselect | complete | complete (carried) | not re-checked | — | yes (`mod+d`, `:383`) | — |
| S11 | Selection modes: add, subtract, intersect | complete | complete (carried) | not re-checked | — | — | — |
| P1 | Brush | complete | complete (carried) | not re-checked | — | yes (`b`) | — |
| P2 | Pencil | absent | **complete** | Key `p`: `E/🎭️modes/✏️edit/🦀️.rs:24`; command `E/🎮️commands/🖌️paint-stroke/🦀️.rs:57,63,70` maps `pencil` to brush at hardness 1; RH `✍️editing/🖌️tools/🟦️.ts:25`; PT `🖌️pixel-tools/🦀️.rs:12`; tests `RX/🧬️schema/🧬️mutations/🖌️paint-stroke/🧪️tests/✏️pencil` | Committed pencil stroke is binary by hardness 1; wgpu preview is antialiased (notes) | yes (`p`, arrows, Enter) | yes (`modes/edit/🦀️.rs:24` "Pencil / Bleistift") |
| P3 | Eraser | partial | **complete** | Key `e`: `modes/edit/🦀️.rs:25`; PT `🖌️pixel-tools/🦀️.rs:13` maps `paintEraser`→`eraser`; RH `🖌️tools/🟦️.ts:26` maps `paintEraser`→`eraser`; allowlist `RX/🧬️schema/🧬️mutations/🖌️paint-stroke/🦀️.rs:49` (`brush`, `eraser`) with the erase branch | None found. The 12-22 gap (no tool→value mapping) is closed in both hosts | yes (`e`, Enter) | yes (`modes/edit/🦀️.rs:25` "Eraser / Radiergummi") |
| P4 | Bucket fill | complete | complete (carried) | not re-checked | Contiguous only | yes (`g`, Enter) | — |
| P5 | Fill selection | complete | complete (carried) | not re-checked | — | — | — |
| P6 | Gradient | absent | **complete** | Key `shift+g`: `modes/edit/🦀️.rs:27`; `paintGradient` `app-assembly/🦀️.rs:192-194`; command `E/🎮️commands/🌈️paint-gradient` (`commands/🦀️.rs:132`); mutation `RX/🧬️schema/🧬️mutations/🌈️gradient-fill/🦀️.rs:60-61`; RH `✍️editing/🟦️.tsx:401,524` and `🌈️gradient/🟦️.ts`; PT `gesture/🦀️.rs:182`; fixtures `gradient-fill/🧪️tests` | Live preview: RH has one (`gradientKey`, preview); wgpu preview per notes only | yes (arrows, Shift, Enter, Escape) | yes (`app-assembly/🦀️.rs:192` "Paint Gradient / Verlauf malen") |
| P7 | Clone stamp | absent | **complete** | Key `s`: `modes/edit/🦀️.rs:28`; `retouchStroke` `app-assembly/🦀️.rs:195-197`; command `E/🎮️commands/🖌️retouch-stroke/🦀️.rs`; mutation `RX/🧬️schema/🧬️mutations/🖌️retouch-stroke/🦀️.rs:69` (clone); RH `retouchStrokeArgs` (`✍️editing/🟦️.tsx:12`), source `S` or Alt-click; PT `keyboard/🦀️.rs:159` (`Sampled("clone")`), source Alt+Enter | wgpu gives no notice when the source point is missing (React has `noSource`, `🖌️tools/🟦️.ts:54-62`) | yes (`s`; `S` sets source in RH, Alt+Enter in wgpu) | yes (`modes/edit/🦀️.rs:28` "Clone Stamp / Kopierstempel") |
| P8 | Healing or spot heal | absent | **complete** | Key `j`: `modes/edit/🦀️.rs:29`; mutation kind `heal` `retouch-stroke/🦀️.rs:70`; kernel in framework `🔲️pixels/🎛️adjust/🩹️heal` (notes) | Kernel is Rust not compiled; TypeScript twin tested (notes) | yes (`j`) | yes (`modes/edit/🦀️.rs:29` "Healing Brush / Reparaturpinsel") |
| P9 | Smudge | absent | **complete** | Key `r`: `modes/edit/🦀️.rs:30`; kind `smudge` `retouch-stroke/🦀️.rs:71` | Preview is an approximation (notes) | yes (`r`) | yes (`modes/edit/🦀️.rs:30` "Smudge / Verwischen") |
| P10 | Dodge and burn | absent | **complete** | Keys `k` and `shift+k`: `modes/edit/🦀️.rs:31-32`; kinds `dodge`, `burn` with tonal range `retouch-stroke/🦀️.rs:72-73` | Preview is an approximation (notes) | yes (`k`, `shift+k`) | yes (`modes/edit/🦀️.rs:31-32` "Dodge / Abwedeln", "Burn / Nachbelichten") |
| P11 | Colour picker | partial | **complete** | Key `i`: `modes/edit/🦀️.rs:33`; wgpu `keyboard/🦀️.rs:166,296-297` → `sample_color_local` → `publish_sample_color` (`W/🦀️.rs:413-415`, press at `:542-550`); React `✍️editing/🟦️.tsx:366` (eyedropper sets colour or mask value); command `setBrushColor` `app-assembly/🦀️.rs:239` | Session colour is config, not undoable (intended) | yes (`i`, Enter at cursor) | yes (`modes/edit/🦀️.rs:33` "Sample Color / Farbe aufnehmen") |
| T1 | Text layer and text tool | absent | **complete** | Key `t`: `modes/edit/🦀️.rs:34`; `addTextLayer` `app-assembly/🦀️.rs:259-261`; `editLayerContent`, `rasterizeLayer`, `commitTextEdit`, `beginTextEdit`, `cancelTextEdit` `:265-282`; command folder `E/🎮️commands/🔤️layer-content`; mutation `RX/🧬️schema/🧬️mutations/🔤️change-layer-content`; render `RX/🖼️content-render`; RH `✍️editing/🔤️content/🟦️.ts:12` and `🔤️text-editor`; PT `🔤️content-tool/🦀️.rs:125,185`; inspector `E/📌️panels/🔍️inspection/🔤️content` | Weight 400 only; italic only for Libertinus Serif; no letter spacing; wgpu draft uses the shell font (notes); Rust not compiled | yes (`t`, arrows, Enter/Space, Escape; RH and wgpu) | yes (`content_text`, `font_family`, `italic`, `text_color` rows) |
| T2 | Shapes (rectangle, ellipse, line, polygon) | absent | **complete** | Key `u`: `modes/edit/🦀️.rs:35`; `addShapeLayer` `app-assembly/🦀️.rs:262-264`; `setShapeKind` `:274-276`; config `shape_kind`; RH content tool (shape); PT `content-tool/🦀️.rs:238` | Polygon is a triangle from the drag; no point placement; existing shape's kind cannot be changed in the inspector (notes) | yes (`u`, Shift+arrows, Enter) | yes (`shape_kind`, `shape_polygon` rows) |
| X1 | Move layer on canvas | partial | **complete** | Tool `transformMove` (`q`): `modes/edit/🦀️.rs:16`; RH `✍️editing/🔄️transform/🟦️.tsx:308-323`; PT `🖥️raster-host/🦀️.rs:193`; commands `E/🎮️commands/🔀️transform-layer` (2 test files), `👣️nudge-layer`; mutation `change-layer-transform` | — | yes (arrows; Shift 10 px per notes) | yes (`modes/edit/🦀️.rs:16` "Move / Verschieben") |
| X2 | Scale, rotate, shear layer | partial | **complete** | Tool `transformFree` (`shift+t`): `modes/edit/🦀️.rs:17`; RH `🔄️transform/🟦️.tsx:239,376-378` (handles, flip buttons); PT `🕹️transform-tool/🦀️.rs:387` (`Handle`), keys `:468-522`; command `transform-layer` | wgpu shows no visible Apply or Cancel (notes); inspector has no vertical skew, pivot or constrain control (notes) | yes (Tab, Enter, Escape, arrows, `h`, `v`) | yes (`modes/edit/🦀️.rs:17` "Free Transform / Frei transformieren") |
| X3 | Flip pixels horizontally or vertically | complete | complete (carried) | not re-checked | — | `h`, `v` in transform tool (notes) | — |
| X4 | Rotate 90 degrees | complete | complete (carried) | not re-checked | — | — | — |
| X5 | Rotate pixels by arbitrary angle | absent | **complete** | Free transform on a pixel selection: `E/🎮️commands/🫳️transform-selection/🦀️.rs:8,119-120` (`TransformJob` with a general `Matrix` and `Filter`); tool `transformFree` | Applies to the selected pixels. Whole-layer rotation is a non-destructive transform (X2). Selection move is config | yes (via `transformFree`) | yes (labels as `transformFree`) |
| X6 | Crop to selection | complete | complete (carried) | not re-checked | Sync path inconsistency (12-22 note) | — | — |
| X7 | Numeric crop and resize from the image grid | complete | complete (carried) | not re-checked | — | — | — |
| X8 | Document canvas size and canvas resize | absent | **complete** | Inspector size section `E/📌️panels/🔍️inspection/📐️size`; command `E/🎮️commands/📏️change-canvas-size/🦀️.rs:36,56` (anchor `:20`); `crop-canvas` command folder; mutation `RX/🧬️schema/🧬️mutations/🖼️change-canvas` (tag 26); tests `change-canvas-size/🧪️tests` (2 files) and `change-canvas/🧪️tests` (TS 4 pass per notes) | Layers do not move on resize (anchor only); Rust not compiled | — | yes (`app-assembly/🦀️.rs:155-158` geometry rows) |
| X9 | Image resize with resampling | complete | complete (carried) | not re-checked | — | — | — |
| A1 | Levels | absent | **complete** | `addLayer` kind `levels` `app-assembly/🦀️.rs:288`; parameters `RX/🧬️schema/🎛️adjustment-params`; inspector `E/📌️panels/🔍️inspection/🎛️parameters`; mutations `change-layer-adjustment-kind` and `-parameter`; tests `adjustment-params/🧪️tests` | Rust not compiled | — | yes (`app-assembly/🦀️.rs:288` "Levels / Tonwertkorrektur") |
| A2 | Curves | absent | **partial** | `addLayer` kind `curves` `app-assembly/🦀️.rs:289`; numeric point editor (2 to 16 pairs) in `🎛️parameters`; mutation `change-layer-adjustment-parameter` | No pointer-draggable curve in RH or PT; `Component` has no plot kind (notes) | — | yes (`app-assembly/🦀️.rs:289` "Curves / Gradationskurven") |
| A3 | Hue and saturation | partial | **complete** | `addLayer` kind `hueSaturation` `app-assembly/🦀️.rs:290`; hue, saturation and lightness parameters in `🎛️parameters` | — | — | yes (`app-assembly/🦀️.rs:290` "Hue/Saturation / Farbton/Sättigung") |
| A4 | Brightness and contrast | complete | complete (carried) | not re-checked | — | — | — |
| A5 | Blur | complete | complete (carried) | not re-checked | — | — | — |
| A6 | Sharpen | complete | complete (carried) | not re-checked | — | — | — |
| A7 | Noise (add or reduce) | absent | **complete** | `addLayer` kind `noise` `app-assembly/🦀️.rs:294`; effect in `adjustment-params` (seed, amount, distribution, monochrome per notes) | Rust not compiled | — | yes (`app-assembly/🦀️.rs:294` "Noise / Rauschen") |
| A8 | Invert | complete | complete (carried) | not re-checked | — | — | — |
| A9 | Other pixel filters | complete | complete (carried) | not re-checked | — | — | — |
| H1 | Undo, redo and editable history | complete | complete (carried) | not re-checked | — | `mod+z`, `mod+shift+z` | — |
| K1 | Copy and cut layer pixels | partial | **complete** | Keys `mod+c`, `mod+x`: `FW/🔨️modules/🛂️manifest/🕹️actions/⏪️history-and-host-event-actions/🦀️.rs:179,182`; shell routes `copy`/`cut` to the app (`FWE/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs:122`); `E/📋️clipboard/🦀️.rs:61`; `E/📋️clipboard/✂️copy/🦀️.rs:83-84` | Shell routing and copy job read, not run. The raster manifest does not declare `copy`; the shell's framework action does | yes (`mod+c`, `mod+x`) | — (framework labels) |
| K2 | Paste | partial | **complete** | Key `mod+v`: `FW/🔨️modules/🛂️manifest/🕹️actions/⏪️history-and-host-event-actions/🦀️.rs:185`; raster paste admission `E/📋️clipboard/🦀️.rs:61` (`PasteWork`); `importPngFile` with `media_clipboard` `app-assembly/🦀️.rs:142-144`; picker `E/🎮️commands/📥️import-png/🦀️.rs:16` | Non-image clipboard data is not read; not run | yes (`mod+v`) | yes (`importPngFile` "Add Image Layer / Bildebene hinzufügen") |
| Z1 | Zoom | complete | complete (carried) | not re-checked | — | `mod+=`, `mod+-` (notes) | — |
| Z2 | Pan | complete | complete (carried) | not re-checked | — | held Space pan (notes); `panCanvas` `app-assembly/🦀️.rs:363` | — |
| Z3 | Recenter | complete | complete (carried) | not re-checked | — | — | — |
| Z4 | Rulers | absent | **complete** | Drawing `PT/📏️rulers/🦀️.rs`, `PT/🖥️raster-host/🦀️.rs`; RH `🖌️Paint2dHost/📏️view-aids/🟦️.tsx`; settings `E/🎚️config/🧭️view-aids`; inspector section `E/📌️panels/🔍️inspection/🧭️view-aids`; tests `PT/📏️rulers/🧪️tests/🟦️.ts` (3 pass per notes) | Rulers are view settings, not undoable (by design) | — | yes (`rulers` "Rulers / Lineale") |
| Z5 | Guides | absent | **complete** | Bridge `E/🔁️action-bridge/🦀️.rs:187-190` (`addGuide`, `moveGuide`, `removeGuide`, `clearGuides`); fold `app-assembly/🦀️.rs:159-162`; command `E/🎮️commands/🧭️view-aids/🦀️.rs:191`; mutation `change-guides` (tag 27); PT `🧭️view-aids/🦀️.rs:126`; RH `view-aids/🟦️.tsx` | Guide creation is pointer (ruler drag). Keyboard on a focused guide is in RH per notes | yes (RH: Enter on ruler, arrows, Delete; notes) | yes (`add_horizontal_guide`, `clear_guides` rows) |
| Z6 | Snapping | absent | **complete** | PT `🧲️snapping/🦀️.rs`; RH `useViewSnap` in `🖌️Paint2dHost/🟦️.tsx`; setting `snapping` in `E/🎚️config/🧭️view-aids`; test in `PT/📏️rulers/🧪️tests` (snap case) | Snapping is a view setting, not undoable | — | yes (`snapping` "Snapping / Einrasten") |
| I1 | Import PNG | complete | complete (carried) | not re-checked | — | — | — |
| I2 | Import JPEG, GIF, BMP, TIFF, WebP | absent | **complete** | Stdio kinds `app-assembly/🦀️.rs:127` (bmp, gif, jpg, png, tiff); clipboard media list `:144` (includes `image/webp`); picker accept list `E/🎮️commands/📥️import-png/🦀️.rs:16` (includes `.webp`); ingress `E/🎞️reserved-import/🪜️base64`; decoders in `FW/🔨️modules/🔲️pixels` (`🧇️bmp`, `🗂️tiff`, `🕸️webp`); fault codes per notes | WebP has no stdio artifact kind; WebP enters through the picker and ingress, not a stdio kind. Not run | — | yes (`importPng` describe, `app-assembly/🦀️.rs:140`) |
| I3 | Export PNG | complete | complete (carried) | not re-checked | — | — | — |
| I4 | Export JPG, GIF, BMP, TIFF, SVG, JSON | partial | **partial** | JPEG `app-assembly/🦀️.rs:148-151`; BMP, TIFF, GIF, WebP `E/🎮️commands/📤️export-formats/🦀️.rs:10-13` (folded at `app-assembly/🦀️.rs:152-154`); SVG serializer only in `RX/🚪️io/🎹️derived-composition-and-registry/🦀️.rs:174-178` | No raster action or UI route for SVG; no JSON export action declared (native save is framework, I6) | — | yes (`export-formats` rows EN/DE) |
| I5 | PSD and layered formats | absent | **absent** | No hits for `psd` in RX, PT, W, RH | — | — | — |
| I6 | Save and open native document | complete | complete (carried) | not re-checked | — | — | — |
| C3 | ICC and colour profiles | absent | **absent** | Composite output `RX/🚪️io/🧩️composite-and-media/🦀️.rs:205` (`colorspace: Rgba`, `icc: None`); no colour transform in RX | ICC appears only as a binary codec field (`🚪️io/💾️binary/…`), not applied | — | — |
| C4 | Bit depth above 8 bits | absent | **absent** | Same line `:205` (`bit_depth: 8`); content render output is straight RGBA8 (notes) | — | — | — |
| U1 | English and German labels | complete | complete (carried) | `E/🗣️terminology/🦀️.rs`: 269 EN rows, all with DE | — | — | yes |
| U2 | Keyboard shortcuts | partial | **complete** | 21 tool keys `modes/edit/🦀️.rs:15-35`; manifest keybindings `app-assembly/🦀️.rs:367-388`; view keys from `RASTER_VIEW_COMMANDS` (folded at `:163-165`); framework `mod+c`, `mod+x`, `mod+v`; Space pan (notes) | Lasso by key selects a rectangle (see S3) | — | — |
| U3 | Accessibility | partial | **partial** | RH `✍️editing/🟦️.tsx:853` (`role="status"`), `:866-867` (`aria-label`, `aria-description`), `:966` and `:968`, `:972` (`role="alert"`); `🔤️text-editor/🟦️.tsx:75-76` (`aria-label`, `aria-keyshortcuts`); live announcements (`setAnnouncement`) | No focus model for the canvas; no semantics evidence in PT or W; no assistive-technology run | — | yes (labels EN/DE) |
| U4 | Multi-user (presence, concurrency) | partial | **partial** | Presence schema `E/👥️presence/🧬️schema/🔣️.json`; optimistic `expected` guards in `patch-layer` | No conflict UI in raster source; live multi-user not run | — | — |

### New features (not in either list)

| ID | Feature | Exists | Evidence (file:line or search result) |
|---|---|---|---|
| N1 | History panel | No | Raster registers four panels (`app-assembly/🦀️.rs:135-138`: document, catalogue, masks, inspection). The framework has a command-history (time-travel) panel `FW/🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🪟️panel`, which raster does not register |
| N2 | Layer styles (drop shadow, stroke, glow) | No | No hits for `dropShadow`, `layerStyle`, `bevel`, `outerGlow` |
| N3 | Magic eraser | No | No tool id; manual route is `selectWand` (`w`) plus `deleteSelection` (`Delete`, `app-assembly/🦀️.rs:250,369`) |
| N4 | Brush presets | No | No hits for `preset` in RX, PT, W, RH (PT has only transform pivot presets) |
| N5 | Pressure sensitivity | No | The framework passes `pressure` in `PointerInfo` (`FW/🔨️modules/🖱️ui/🖥️host/📡️event/🦀️.rs:138`); no raster or paint code reads it |
| N6 | Lock transparent pixels (alpha lock) | No | Layer `locked` is whole-layer only (`RX/🧬️schema/📐️layer-model/🦀️.rs`); no alpha-lock field |
| N7 | Quick mask | No (pieces exist) | Mask from selection (M2) and paint target `mask` (M3) exist; no quick-mask mode or overlay toggle |
| N8 | Zoom tool | No (zoom commands exist) | No zoom tool id in `RASTER_TOOL_DEFINITIONS`; commands `zoomIn`, `zoomOut`, `zoomToFit`, `zoomToActualSize` exist in `E/🎮️commands/🔭️view/📇️contracts/🦀️.rs` |
| N9 | Export with scale | No | `exportPng`, `exportJpeg` and the export-format commands take no scale argument (`app-assembly/🦀️.rs:145-154`) |
| N10 | Select by transparency | No | Selection methods are rectangle, ellipse, lasso, wand, all, invert, none, colorRange and refinements; no alpha method |
| N11 | Auto-select layer | No | No auto-select option; layer picking is the `selectLayers` tool (`modes/edit/🦀️.rs:15`) |
| N12 | Layer thumbnails | No | No `thumbnail` hits in RX, PT, W, RH; tree rows show an icon (`artifact/🦀️.rs:106-107`) |
| N13 | Content-aware fill or inpainting | No | No `contentAware`, `inpaint` hits |
| N14 | Pen or path tool | No | No `pen`, `bezier`, `pathTool` hits |
| N15 | Symmetry painting | No | No `symmetr`, `mirrorBrush` hits |
| N16 | Pattern fill | No | No `pattern` hits in RX, PT, W, RH |
| N17 | Rotate canvas view | No | No `rotateView` hits; view commands are zoom, fit, actual size, recenter and pan |
| N18 | Drop an image file onto the canvas | No | No file-drop handler in RX, PT, W or RH; `dataTransfer` hits are in unrelated framework components (tree, table, block list) |
| N19 | Stroke selection (outline) | No | No `strokeSelection` hits |

## Label check (English and German, keyboard)

- **Terminology:** 269 `native_en` rows; each has a `native_de`. All keys the phase-3 notes add are present (`content_text`, `font_family`, `italic`, `text_alignment`, `text_color`, `line_height`, `box_width`, `shape_kind`, `shape_rectangle`, `shape_polygon`, `turn_into_pixels`, `rulers`, `grid`, `snapping`, `clipping_mask`, `view_aids`, `add_horizontal_guide`, `clear_guides`, `selection_color_range`).
- **Tool labels:** the 21 entries in `RASTER_TOOL_DEFINITIONS` are `[EN, DE]` pairs by type.
- **Fault notices, published table** (`RX/🧬️schema/📢️fault-notices/🦀️.rs`):
  - `raster.paint-tool.invalid` is emitted by `set-paint-tool` (`E/🎮️commands/🖌️set-paint-tool/🦀️.rs:69`) but is not in the published table. It exists only in the separate list `E/🎮️commands/🚫️paint-refusal/🦀️.rs:34`, which the app does not publish.
  - `raster.view-aid.invalid` is emitted by `E/🎮️commands/🧭️view-aids/🦀️.rs:191` and has no EN or DE notice anywhere.
  - `raster.paint.tool-invalid` (`fault-notices/🦀️.rs:68`) still says "Only the brush and the eraser paint strokes", which omits the pencil. The updated text ("brush, pencil and eraser") is only in the unpublished `paint-refusal` list.
  - `raster.paint.tool.invalid` (`fault-notices/🦀️.rs:19`) is never emitted (stale).
  - `raster-layer-locked` (emitted by `paint-refusal/🦀️.rs:65`) is a bare identifier with no entry in the published table. How `refusal_notice_code` maps it was not read.
- **Keyboard, wgpu-only gaps still open (notes, confirmed by reading):** no notice when a stroke is pressed on a locked layer (`W/✍️gesture/🦀️.rs:65` silently ignores it); no notice when clone or heal has no source point; retouch on a mask is refused only by the command, not at the press. React has all three (`🖌️tools/🟦️.ts:54-62`: `locked`, `pixelsOnly`, `noSource`).

## Could not determine by reading

- **Compilation and tests.** No cargo was run, by instruction. The phase-3 notes say the new Rust was never compiled. Every "complete" for the 31 re-checked features that depends on new Rust is a source-chain label only.
- **Runtime behaviour** of canvas tools in either host: pointer feel, previews, frame cost, caret and IME. The browser checks in the notes were not repeated.
- **Framework-side drop and shell routing** (L4 tree drop, K1 and K2 shell copy and paste): read, not executed.
- **Heal, smudge and dodge and burn correctness**, the 16 blend formulas, and bilinear quality (X9). Only dispatch and parameters were checked.
- **Mapping of bare refusal identifiers** (`raster-layer-locked` and similar) to notices: the `refusal_notice_code` lookup was not read.
- **Whether the framework shows a history panel for raster**: the time-travel component exists, but its use in the shell was not traced.
- **Assistive-technology behaviour** (U3) and **multi-user conflicts** (U4).
- **Carried-over features** (41 rows marked "complete (carried)") were not re-checked in this pass.
- **Conflicting notes on wgpu Tab and Escape for paint2d:** the phase-3 notes say they were not added, but `PT/🕹️transform-tool/🦀️.rs:468-522` handles both keys. Not resolved by a run.
