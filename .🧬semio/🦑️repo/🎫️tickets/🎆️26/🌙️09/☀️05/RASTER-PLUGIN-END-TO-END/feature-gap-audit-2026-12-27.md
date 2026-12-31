# 🔍 Raster feature gap audit, 2026-12-27

Read-only audit of the raster editor source against a full image-editor expectation (Photoshop, Photopea, Affinity Photo, Procreate class). No product files changed, no tests or builds run. The only file written is this report.

## Method and scope

- Entry point: `post-poc-command-coverage-2026-12-27.md`. That note is a POC census of registered commands and authored scenarios. It states that registration is not proof of working behaviour, and this audit follows that rule.
- Command registry (96 commands) was compared against the action bridge. Every registered command except `importPngFile` (an app-level action) has a bridge arm. Action-to-tool wiring was checked per tool id.
- Each handler was opened where it mattered. Export `handle` functions refuse by design and route to download jobs; those jobs were traced to the encoder (framework `📤️export/🦀️.rs:41-103`).
- The 21 tool ids in `RASTER_TOOLS` were checked for a command or gesture path. Only tool ids that have no command were classified as missing.
- Greps covered the whole plugin tree for stubs, `todo!`, `unimplemented!`, and refusals. Five TODO-class hits were found, all in comments or error text; none is a stub. No handler returns an unconditional no-op.

Limits (not verified):
- No runtime behaviour. The release gates listed in the POC note were not run, so pixel accuracy, blend output, and undo fidelity are read from code, not observed.
- Pointer, keyboard, and touch gesture handling in the host app lies outside this plugin tree. Where a claim depends on host wiring, it is marked as such.
- Visual rendering of guides, rulers, and grid in the host is not evidenced inside the plugin.
- German translations were checked for structure (every label has an en and de form), not for wording or layout fit.
- Framework crates under `🧰️framework/` were read only at the lines cited.

## Path legend

| Tag | Prefix |
|---|---|
| ED | `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/` |
| SC | `…/🪆️subsets/✳️any/🧬️schema/` |
| IO | `…/🪆️subsets/✳️any/🚪️io/` |
| FW | `🧰️framework/🔨️modules/🔲️pixels/` (repo root `/Users/ueli/Documents/semio/`) |

All `🦀️.rs` files are cited by their folder path with line numbers.

## Status counts

Totals are in the table at the end of this file.

---

## A. Documents and canvas

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| A1 | Open document | partial | Images open as new layers: `ED🎮️commands/📥️import-png/🦀️.rs:16,24` (PNG, JPEG, GIF, BMP, TIFF, WebP, raster JSON). Editor accept list at `ED🔌️app-assembly/🦀️.rs:145`. | No PSD, PDF, SVG, AVIF, RAW. No blank new document with chosen size found; `set-active-example` only loads committed examples (`SC🌳️layer-tree-helpers/🦀️.rs:147-149`). |
| A2 | Save / persist document | present | `ED🖥️app/🦀️.rs:425` (`artifact:out` pack encode). JSON export at `ED🎮️commands/📤️export-formats/🦀️.rs:16`. | Persistence scope is host-side; not verified here. |
| A3 | Change canvas size / anchor | present | `ED🎮️commands/📏️change-canvas-size/🦀️.rs` (proof list `ED🖥️app/🦀️.rs:72-78`). | None found. |
| A4 | Crop canvas | present | `ED🎮️commands/✂️crop-canvas/` (geometry proofs `ED🖥️app/🦀️.rs:80`). | None found. |
| A5 | Resize image (resampling) | present | `ED🎮️commands/🖼️resize-image/🦀️.rs`; sampling modes `FW🎨️sampling/↗️affine/🦀️.rs:8` (Nearest, Bilinear, Area, Auto). | UI exposure of the sampling choice not verified. |
| A6 | Rotate or flip whole canvas | partial | Only layer-image ops: `SC🧬️mutations/🔄️transform-image/🦀️.rs:20` (rotateClockwise, rotateCounterclockwise, resize, crop). Per-layer flip only as destructive filter `SC🧬️mutations/🌈️apply-filter/🦀️.rs:24-44`. | No canvas-level rotate or flip. |
| A7 | Maximum size and resource limits | present | `SC🧬️mutations/🔄️transform-image/🦀️.rs:22` (16384 px side); `ED🎮️commands/📥️import-png/🦀️.rs:7` (16 MiB file). | None found. |
| A8 | Colour mode and bit depth | partial | RGBA8 only: `IO🧿️image-hub/🦀️.rs:186-187,199` (16-bit input reduced to 8 with diagnostic). CMYK TIFF refused `SC📢️fault-notices/🦀️.rs:117`. | No 16-bit editing, no CMYK, no mode conversion. |
| A9 | Multiple documents / tabs | partial | Not in this plugin; multi-tab takeover is a host concern (POC note item 4). | Not verified. |

## B. Selections

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| B1 | Rectangular marquee | present | `ED🎮️commands/🎯️select-pixels/🦀️.rs:213-218` (`rectangle` box shape); tool defs `ED🎭️modes/✏️edit/🦀️.rs:19`. | None found. |
| B2 | Elliptical marquee | present | `ED🎮️commands/🎯️select-pixels/🦀️.rs:218` (`ellipse:true`); tool `ED🎭️modes/✏️edit/🦀️.rs:20`. | None found. |
| B3 | Lasso (polygon) | present | `ED🎮️commands/🎯️select-pixels/🦀️.rs:217` (polygon, needs 3+ points); tool `ED🎭️modes/✏️edit/🦀️.rs:21`. | Polygon only; no freehand path capture evidenced. |
| B4 | Magic wand | partial | `ED🎮️commands/🎯️select-pixels/🦀️.rs:219,225` (flood from seed with `fillTolerance`). | Contiguous flood only; no global (all matching pixels) mode, no sample-all-layers option found in `select-pixels`. Contiguity switch exists only in `🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🔲️pixel-compute/🧽️erase-similar/🦀️.rs:26`. |
| B5 | Colour range | present | `ED🎮️commands/🎯️select-pixels/🦀️.rs:205-208,261-267` (`advance_colour_range`, single seed plus tolerance). UI row `ED📌️panels/🔍️inspection/🌈️operations/🦀️.rs:97` (`select-color-range`). | One seed colour only; no multi-sample or skin-tone presets. |
| B6 | Select all, none, invert | present | `ED📌️panels/🔍️inspection/🌈️operations/🦀️.rs:93-95`; methods `ED🎮️commands/🎯️select-pixels/🦀️.rs:99`. | None found. |
| B7 | Add, subtract, intersect | present | `ED🎭️modes/✏️edit/🪟️windows/🖼️composite/☑️options/🎯️selection/🦀️.rs:16-17` (UI); merge modes in `select-pixels` step 5. | None found. |
| B8 | Feather | present | `SC🎯️selection/🪄️refinement/🦀️.rs:16-22` (`Feather`, box passes); UI row `ED📌️panels/🔍️inspection/🌈️operations/🦀️.rs:97`. | Radius set globally, not per-edit. |
| B9 | Grow and shrink (expand, contract) | present | `SC🎯️selection/🪄️refinement/🦀️.rs:16-22`. Stroke grow/shrink reuse `ED🎮️commands/🖊️stroke/🧮️kernel/🦀️.rs:106-109`. | None found. |
| B10 | Border | present | `SC🎯️selection/🪄️refinement/🦀️.rs:16,21` (`Border`, 4 passes); UI `ED📌️panels/🔍️inspection/🌈️operations/🦀️.rs:97`. | None found. |
| B11 | Smooth selection | missing | No smooth or round method; `from_method` accepts only grow, shrink, feather, border (`SC🎯️selection/🪄️refinement/🦀️.rs:18`). | Whole feature. |
| B12 | Quick mask | missing | No quick-mask mode in `RASTER_TOOLS` (`ED🎭️modes/✏️edit/🦀️.rs:11`) or commands. `paint-target=mask` is layer-mask editing, not quick mask. | Whole feature. |
| B13 | Refine edge (smart radius, decontaminate, output) | missing | Refinement is morphological only (`SC🎯️selection/🪄️refinement/🦀️.rs`). | Whole feature. |
| B14 | Transform selection | present | `ED🎮️commands/🫳️transform-selection/🦀️.rs` (298 lines). | None found. |
| B15 | Selection to layer mask | present | `ED🎮️commands/🎭️mask-from-selection/🦀️.rs:35` (routes to retained job). | None found. |
| B16 | Delete and duplicate selection | present | `ED🎮️commands/🧹️delete-selection/`, `ED🎮️commands/📑️duplicate-selection/`; keybindings `ED🔌️app-assembly/🦀️.rs:372-373`. | None found. |

## C. Layers

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| C1 | Add, delete, duplicate, rename, visibility, lock, opacity | present | `ED🎮️commands/🩹️patch-layer/🦀️.rs:22-23` (clipping and locked setters); `ED🎮️commands/🗑️delete-layer/`, `ED🎮️commands/📋️duplicate-layer/`, `ED🎮️commands/➕️add-layer/🦀️.rs:20`. | None found. |
| C2 | Layer groups | present | `SC🌳️layer-tree-helpers/🦀️.rs:113` (group node); `ED🎮️commands/🦀️.rs` (`groupLayers`, `ungroupLayers`); keybinding `ED🔌️app-assembly/🦀️.rs:374-375`. | None found. |
| C3 | Reorder, raise, lower, to top and bottom | present | `ED🎮️commands/🗂️arrange-layers/🦀️.rs`; keybindings `ED🔌️app-assembly/🦀️.rs:376-379`. | None found. |
| C4 | Layer masks (pixel and group) | present | `IO🧩️composite-and-media/🦀️.rs:41-44,57` (enabled, linked, invert). Paint target mask `ED🎮️commands/🖌️paint-stroke/🦀️.rs:81`; `ED🎮️commands/🎭️set-mask-value/`. | None found. |
| C5 | Clipping masks | present | Flag set via `ED🎮️commands/🩹️patch-layer/🦀️.rs:22`. Carried into stack `IO🧩️composite-and-media/🧵️prepare/🦀️.rs:40`. Clip-run composited as the move tool mirrors it, `🧰️framework/🔨️modules/🗺️surface/🎨️paint/👆️auto-pick/🦀️.rs:112-113`. | Clipping to the layer below only. |
| C6 | Adjustment layers | partial | Created via `SC🌳️layer-tree-helpers/🦀️.rs:139-146`; composited `IO🧩️composite-and-media/🦀️.rs:58`. | Only 8 adjustment kinds (see K rows). |
| C7 | Layer effects | partial | Drop shadow and outline only: `FW💄️layer-style/🦀️.rs:110-117`. Command `ED🎮️commands/💄️layer-style/🦀️.rs`. | No inner shadow, outer or inner glow, bevel, colour, gradient or pattern overlay, or stroke as a general effect. |
| C8 | Smart objects | missing | No smart-object layer kind. `create_layer_of_kind` offers group, adjustment, pixel only (`SC🌳️layer-tree-helpers/🦀️.rs:139-146`). | Whole feature. |
| C9 | Merge down, merge selected, flatten | partial | `ED🎮️commands/🫳️merge-down/`, `ED🎮️commands/🧲️merge-layers/`, `ED🎮️commands/🥞️flatten-layers/` (retained bake jobs, `ED🖥️app/🦀️.rs:105-115`). | Merge refuses or changes behaviour for non-Normal blend modes and adjustment layers (`ED🎮️commands/🧲️merge-layers/🪢️selection/🦀️.rs:90,131-145`). |
| C10 | Rasterize text or shape layer | present | bake proof `ED🖥️app/🦀️.rs:113`; app action `ED🔌️app-assembly/🦀️.rs:269` ("Turn into Pixels"). | None found. |

## D. Blend modes

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| D1 | All 16 blend modes (schema, compositor, picker) | present | Schema `SC📐️layer-model/🦀️.rs:160-185`; compositor `FW🧩️compositing/🦀️.rs:19,30-33,113-128` (Multiply, Screen, Overlay, Darken, Lighten, ColorDodge, ColorBurn, HardLight, SoftLight, Difference, Exclusion, Hue, Saturation, Color, Luminosity). Picker `ED📌️panels/🔍️inspection/🦀️.rs:104`. | Pixel output not verified at runtime. |
| D2 | Blend mode on groups | present | `SC🌳️layer-tree-helpers/🦀️.rs:113` (group carries `blend_mode`). | None found. |

## E. Brushes

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| E1 | Size, hardness, opacity, colour | present | `SC🧬️mutations/🖌️paint-stroke/🦀️.rs:114-119` (`RasterBrush`). Keys `ED🔌️app-assembly/🦀️.rs:388-389` (size). | None found. |
| E2 | Pencil (hard edge) | present | `ED🎮️commands/🖌️paint-stroke/🦀️.rs:55-63` (pencil is brush with hardness 1.0, no antialias). UI `ED🎭️modes/✏️edit/🛠️tools/🦀️.rs:15`. | Hard-edge mapping is in plugin code; the host gesture that selects it is not verified. |
| E3 | Eraser | present | `SC🧬️mutations/🖌️paint-stroke/🦀️.rs:50` (`brush`, `eraser`); eraser on mask target `SC🧬️mutations/🖌️paint-stroke/🦀️.rs:612`. | None found. |
| E4 | Brush presets | partial | Built-in list only: `ED🎚️config/🖌️paint-tools/🖊️presets/🦀️.rs:35-63`. | No user-saved or edited presets evidenced. |
| E5 | Pressure (size and opacity dynamics) | missing | Presets declare `pressure_size` and `pressure_opacity` (`…/🖊️presets/🦀️.rs:18-19`), but no pressure field exists on stroke points (`SC🧬️mutations/🖌️paint-stroke/🦀️.rs:57-60`, x and y only) and no consumer of the flags in the plugin tree. | Flags are declared and never read. |
| E6 | Tablet pen pressure and tilt input | missing | No pressure, force or tilt input anywhere in the plugin source (searched all `.rs` and `.ts`). | Whole feature. |
| E7 | Brush tips (shape, texture, custom) | missing | `RasterBrush` has only size, hardness, opacity, colour (`SC🧬️mutations/🖌️paint-stroke/🦀️.rs:114-119`). | Round dab only. |
| E8 | Spacing and flow | missing | No spacing or flow field in `RasterBrush`. | Whole feature. |
| E9 | Symmetry | missing | No symmetry field, command or tool. | Whole feature. |
| E10 | Stabiliser | missing | No stabiliser in stroke model or commands. | Whole feature. |

## F. Retouching

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| F1 | Clone stamp | present | `SC🧬️mutations/🖌️retouch-stroke/🦀️.rs:69` (`clone` with offset); kernel `SC🧬️mutations/🖌️pixels/🧮️kernel-job/🦀️.rs:92`. Tool `ED🎭️modes/✏️edit/🦀️.rs:28`. | None found. |
| F2 | Healing brush | partial | Tone-matched transfer, not true healing: each pixel is source plus the alpha weighted mean of destination minus source over a box (`FW🎛️adjust/🩹️heal/🦀️.rs:1-2`). | No gradient-domain or texture-synthesis heal. |
| F3 | Smudge | present | `SC🧬️mutations/🖌️retouch-stroke/🦀️.rs:71`. | None found. |
| F4 | Dodge and burn with tonal range | present | `SC🧬️mutations/🖌️retouch-stroke/🦀️.rs:72-73` (range). | None found. |
| F5 | Content-aware fill and inpaint | missing | No inpaint code found (grep for content-aware, inpaint). | Whole feature. |
| F6 | Red-eye removal | missing | No red-eye code found. | Whole feature. |
| F7 | Liquify | missing | No liquify or warp-brush code found. | Whole feature. |

## G. Fills, gradients, patterns

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| G1 | Bucket fill with tolerance | partial | `ED🎮️commands/🪣️fill-region/`; flood tolerance `ED🎮️commands/🎯️select-pixels/🦀️.rs:225`. Tool `ED🎭️modes/✏️edit/🦀️.rs:26`. | Contiguous fill; no global fill mode found. |
| G2 | Fill selection | present | `ED🎮️commands/🫗️fill-selection/`; proof `ED🖥️app/🦀️.rs:101`. | None found. |
| G3 | Gradient (linear and radial), stops, dithering | present | Schema `SC🧬️mutations/🌈️gradient-fill/🦀️.rs:1`; config `ED🎚️config/🖌️paint-tools/🦀️.rs:72`; stops and shape `ED🎮️commands/🖌️set-paint-tool/🦀️.rs:60-68`. | None found. |
| G4 | Gradient into layer mask | present | `SC🧬️mutations/🌈️gradient-fill/🦀️.rs:1` (blended into mask). | None found. |
| G5 | Pattern fill | missing | No pattern type or command (grep for pattern found none). | Whole feature. |

## H. Text

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| H1 | Create text layer at a point | present | `ED🎮️commands/🔤️add-text-layer/`; app action `ED🔌️app-assembly/🦀️.rs:261`. | None found. |
| H2 | Edit text on canvas (inline caret, commit, cancel) | partial | Begin, commit and cancel exist: `ED🎮️commands/🔤️begin-text-edit/`, `ED🎮️commands/✅️commit-text-edit/`, `ED🎮️commands/🚫️cancel-text-edit/`. Text is entered through an inspector form field (`ED🔁️action-bridge/🦀️.rs:131-147`). | No inline on-canvas caret or editing evidenced in the plugin. |
| H3 | IME and composition input | missing | No composition or IME handling in plugin (grep). | Whole feature. |
| H4 | Fonts | partial | Five bundled families only: `SC🔤️content/🦀️.rs:41-47` (Anta, KellySlab, ShareTechMono, NotoEmoji, LibertinusSerif). | No font import, no system fonts. |
| H5 | Weight and italic | partial | Regular 400 and synthetic bold 700 (`SC🔤️content/🦀️.rs:24-29`). Italic only for Libertinus (`…/🦀️.rs:65-78`). | No true bold face; italic limited to one family. |
| H6 | Alignment | partial | Left, centre, right (`SC🔤️content/🦀️.rs:87-92`). | No justify. |
| H7 | Wrapping, line height, colour, size | present | Text content fields `SC🔤️content/🦀️.rs:223-235` (`box_width`, `line_height`, `color`, `size`). | None found. |
| H8 | Text on path, per-run styling, text effects | missing | No such fields in text content model. | Whole feature. |

## I. Vector shapes and paths

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| I1 | Rectangle, rounded rectangle, ellipse, line, polygon layers | present | `SC🔤️content/🦀️.rs:144-153` (`RasterShape`); add `ED🔌️app-assembly/🦀️.rs:264`; kind setter `ED🖥️app/🦀️.rs:64` (`setShapeKind`). | None found. |
| I2 | Shape fill and stroke | partial | Shape content has `fill: Option<String>`, `stroke: Option<RasterStroke>` (`SC🔤️content/🦀️.rs` Shape variant). Stroke width editable (`ED🔁️action-bridge/🦀️.rs:140`). | No gradient fill, no dash or cap or join control evidenced. |
| I3 | Pen, Bézier and path editing | missing | No pen or path tool in `RASTER_TOOLS` (`ED🎭️modes/✏️edit/🦀️.rs:11`); no path type in schema. | Whole feature. |
| I4 | Boolean shape operations, vector masks | missing | Not found. | Whole feature. |

## J. Transforms

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| J1 | Move layer | present | Tool `ED🎭️modes/✏️edit/🦀️.rs:16`; command `ED🎮️commands/🚚️move-layer/`; nudge `ED🎮️commands/👣️nudge-layer/`. | None found. |
| J2 | Free transform (scale, rotate, skew, flip) | present | `ED🎮️commands/📐️geometry/🎛️controls/🦀️.rs:14-36` (pivot, translate, scale, rotation, skew x and y, flips). Handler `ED🎮️commands/🔀️transform-layer/🦀️.rs:1-30`. | Affine only. |
| J3 | Perspective, distort, warp | missing | `RasterTransform` is a 2×3 affine (`SC📐️layer-model/🦀️.rs:257-264`); no perspective or warp type. | Whole feature. |
| J4 | Crop (layer and canvas) | present | Tool `ED🎭️modes/✏️edit/🦀️.rs:18` (`transformCrop`); canvas crop `ED🎮️commands/✂️crop-canvas/`. | None found. |
| J5 | Transform selection contents | present | `ED🎮️commands/🫳️transform-selection/`. | None found. |
| J6 | Resampling quality choice | partial | Engine has Nearest, Bilinear, Area, Auto (`FW🎨️sampling/↗️affine/🦀️.rs:8`); `bilinear` flag on transform-image (`IO📝️text/🧬️mutations/🦀️.rs:211`). | UI exposure not verified. |

## K. Adjustments

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| K1 | Brightness and contrast | present | Kind `SC🎛️adjustment-params/🦀️.rs:12,17`; validation `…/🦀️.rs:173-174`; also filter route `SC🧬️mutations/🌈️apply-filter/🦀️.rs:140-141`. | None found. |
| K2 | Levels | present | `FW🎛️adjust/🎚️effect/🦀️.rs:131` (`Effect::Levels`, gamma, black and white points, channel). | None found. |
| K3 | Curves | present | `FW🎛️adjust/🎚️effect/🦀️.rs:149` (`curve_table`, per channel). | None found. |
| K4 | Hue, saturation, lightness | present | `FW🎛️adjust/🎚️effect/🦀️.rs:96` (`hue_saturation`); schema `SC🎛️adjustment-params/🦀️.rs:20`. | None found. |
| K5 | Colour balance | present | `FW🎛️adjust/🎚️effect/🦀️.rs:156` (shadows, midtones, highlights, preserve luminosity). | None found. |
| K6 | Threshold, posterize | present | Kinds `SC🎛️adjustment-params/🦀️.rs:12`; posterize law `FW🎛️adjust/🎚️effect/🦀️.rs:173`; threshold mapping `SC🎛️adjustment-params/🦀️.rs:146`. | Threshold framework law not separately read. |
| K7 | Vibrance | missing | No vibrance kind or effect (grep). | Whole feature. |
| K8 | Exposure | missing | No exposure kind or effect (grep). | Whole feature. |
| K9 | LUT import and apply | missing | No LUT parser or kind (grep). | Whole feature. |
| K10 | Black and white, desaturate with channel mix | partial | Grayscale filter `SC🧬️mutations/🌈️apply-filter/🦀️.rs:26` (destructive, no channel mixer). | No channel-mix control. |
| K11 | Selective colour, channel mixer, gradient map, photo filter, shadows and highlights | missing | Not found. | Whole feature. |
| K12 | Noise (adjustment) | present | `SC🎛️adjustment-params/🦀️.rs:153` (uniform and gaussian distributions, monochrome); law `FW🎛️adjust/🎚️effect/🦀️.rs:180`. | None found. |

## L. Filters

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| L1 | Gaussian blur | missing | Blur is a box filter: `FW✍️editing/🦀️.rs:43,138,145` (`Blur(u8)`, `box_radius`). Gaussian not present. | Gaussian and better kernels. |
| L2 | Box blur (radius 0–16) | partial | `SC🧬️mutations/🌈️apply-filter/🦀️.rs:34` (range 0–16, integer). `FW✍️editing/🦀️.rs:189` (≤16). | Box only; integer radius. |
| L3 | Sharpen | partial | `SC🧬️mutations/🌈️apply-filter/🦀️.rs:35` (0–5). Kernel is a box radius 1 (`FW✍️editing/🦀️.rs:138`). | Box-based sharpen; no unsharp mask with radius and threshold. |
| L4 | Unsharp mask, median, motion or radial blur, emboss, pixelate, oil paint, lens | missing | Not in `RASTER_FILTERS` (`SC🧬️mutations/🌈️apply-filter/🦀️.rs:24-44`). | Whole set. |
| L5 | Invert, grayscale, flips, clear | present | `SC🧬️mutations/🌈️apply-filter/🦀️.rs:25-29`. | None found. |
| L6 | Brightness, contrast, saturation, gamma (filters) | present | `SC🧬️mutations/🌈️apply-filter/🦀️.rs:30-33`. | None found. |
| L7 | Filter preview | present | `ED🫧️draft-preview/🦀️.rs:36` (live blur preview). | Preview scope for other filters not verified. |
| L8 | Fade last filter, smart filters | missing | Not found. | Whole feature. |

Latent defect (not a feature gap): `SC🧬️mutations/🌈️apply-filter/🦀️.rs:148` maps any unknown filter name to Sharpen via the `_` arm. Admission (`…/🦀️.rs:82`) should reject unknown names first; the fallback is still a silent wrong result if reached.

## M. Colour management and bit depth

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| M1 | ICC profiles | partial | Profile is kept with assets (`IO🧿️image-hub/🦀️.rs:201`; `IO💾️binary/🧬️mutations/original.rs:94`). | Never applied: no colour conversion on import or export. |
| M2 | 16-bit and high-bit-depth editing | missing | Reduced to 8 bit (`IO🧿️image-hub/🦀️.rs:186-199`). | Whole feature. |
| M3 | CMYK | missing | Refused (`SC📢️fault-notices/🦀️.rs:117`). | Whole feature. |
| M4 | Colour-space conversion, soft proof | missing | Not found. | Whole feature. |

## N. Histogram and info

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| N1 | Histogram | partial | Mean value and a text sparkline only (`ED📌️panels/🔍️inspection/🎛️parameters/🦀️.rs:232-240`). | No channel histogram graph, no levels overlay. |
| N2 | Info panel | partial | Layer and selection properties in inspection (`ED📌️panels/🔍️inspection/🦀️.rs`). | No cursor position or colour readout evidenced. |

## O. Rulers, guides, snapping, grid

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| O1 | Rulers | partial | Toggle only: `ED🎚️config/🦀️.rs:352,364`; command `ED🎮️commands/🧭️view-aids/🦀️.rs`. | No ruler rendering in plugin tree. |
| O2 | Guides | partial | Add, move, remove, clear by numeric entry (`ED🖥️app/🦀️.rs:64`; `ED🔌️app-assembly/…`). Serialized to scene (`IO🎞️scene-projection/🦀️.rs:25-26`). | Not drawn on canvas and not snapped in plugin code. |
| O3 | Snapping | missing | Flag stored (`ED🎚️config/🦀️.rs:360,364`; set `ED🎮️commands/🧭️view-aids/🦀️.rs:178`) but no consumer in move, transform or paint code. | Flag without effect. |
| O4 | Grid | partial | Spacing and flag (`ED🎚️config/🦀️.rs:356,364`); `setImageGrid` (`ED🔁️action-bridge/🦀️.rs:253`). | Overlay drawing not in plugin tree. |

## P. History

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| P1 | Undo and redo | present | Keybindings `ED🔌️app-assembly/🦀️.rs:370-371`; inverse mutations `🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🧩️mutation-candidate/↩️inverse/🦀️.rs`. | Pixel-exact behaviour not run (POC gate not executed). |
| P2 | History panel | missing | No history panel (`ED📌️panels/` lists only inspection, artifact, catalogue, masks). | Whole feature. |
| P3 | Named snapshots | missing | "snapshot" hits are persistence codecs only. | Whole feature. |

## Q. Clipboard

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| Q1 | Copy, cut, paste inside document | present | Routing by action string `ED📋️clipboard/🦀️.rs:61`; copy and cut `ED📋️clipboard/✂️copy/🦀️.rs:83-84`; paste `ED📋️clipboard/📌️paste/`. | No app action or menu entry declared in the plugin. |
| Q2 | System clipboard image (PNG) | present | `ED📋️clipboard/🖼️system-png/🦀️.rs`. | None found. |
| Q3 | Paste placement | present | `ED📋️clipboard/📌️placement/`. | Behaviour not run. |
| Q4 | Clipboard keyboard shortcuts (mod+C, mod+X, mod+V) | missing | Keybinding table has 21 entries and none is clipboard (`ED🔌️app-assembly/🦀️.rs:370-390`). | Shortcuts absent in plugin. |

## R. Formats

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| R1 | PNG import and export | present | Export `ED🖥️app/🦀️.rs:147` (`exportPng`); import list `SC📸️snapshot/🦀️.rs:38`. | None found. |
| R2 | JPEG import and export | present | Export with quality `ED🎮️commands/📤️export-jpeg/🦀️.rs:33` and `FW📤️export/🦀️.rs:44` (`Jpeg{quality,background}`); import `ED🎞️reserved-import/🪜️base64/🦀️.rs:459`. | None found. |
| R3 | WebP import | partial | Still image decode (`ED🎞️reserved-import/🪜️base64/🦀️.rs:256,264`). Refusals for animated WebP and some alpha compression (`…/🦀️.rs:23`). | Animated WebP refused; some lossless variants refused. |
| R4 | WebP export | partial | Lossless, uncompressed only (`ED🎮️commands/📤️export-formats/🦀️.rs:13`; encoder `FW📤️export/🦀️.rs:48,91`). | No lossy WebP. |
| R5 | AVIF | missing | No AVIF code or kind. | Whole feature. |
| R6 | GIF import | partial | First frame only (`ED🎮️commands/📥️import-png/🦀️.rs` description). | Animation dropped. |
| R7 | GIF export | partial | 252 fixed colours with dithering (`ED🎮️commands/📤️export-formats/🦀️.rs:12`). | No animation. |
| R8 | TIFF import and export | present | Import kind `SC📸️snapshot/🦀️.rs:38`; export uncompressed `ED🎮️commands/📤️export-formats/🦀️.rs:11`. | CMYK refused. |
| R9 | BMP import and export | present | `SC📸️snapshot/🦀️.rs:38,40`; export 32-bit `ED🎮️commands/📤️export-formats/🦀️.rs:10`. | None found. |
| R10 | PSD import and export | missing | No PSD code, kind or dialect (grep). | Whole feature. |
| R11 | SVG import | missing | Deserializer exists (`IO📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs:1-4`) but SVG is excluded from `RASTER_IMPORT_STDIO_KINDS` (`SC📸️snapshot/🦀️.rs:38`) and from the editor accept list (`ED🔌️app-assembly/🦀️.rs:145`). | Wired code is unreachable from the editor. |
| R12 | SVG export | partial | Embeds raster; layers and guides dropped (`ED🎮️commands/📤️export-formats/🦀️.rs:14`). | Not vector. |
| R13 | PDF export | partial | One-page raster PDF, layers dropped (`ED🎮️commands/📤️export-formats/🦀️.rs:15`). | Not layered, not vector. |
| R14 | PDF import | missing | Not in import kinds (`SC📸️snapshot/🦀️.rs:38`). | Whole feature. |
| R15 | RAW camera formats | missing | Not found. | Whole feature. |
| R16 | JSON document import and export | present | Export `ED🎮️commands/📤️export-formats/🦀️.rs:16`; import prefix `ED🎮️commands/📥️import-png/🦀️.rs:24`. | None found. |
| R17 | HEIC, ICO, EXR and others | missing | Not found. | Whole feature. |

## S. Batch and actions

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| S1 | Batch processing over files | missing | No batch runner, folder processing or action recorder (grep). | Whole feature. |
| S2 | Recordable and playable actions | missing | No action recorder or playback. | Whole feature. |

## T. Keyboard shortcuts

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| T1 | Tool letter shortcuts | present | Tool keys `ED🎭️modes/✏️edit/🦀️.rs:14-33`. | None found. |
| T2 | Command shortcuts | partial | 21 keybindings `ED🔌️app-assembly/🦀️.rs:370-390`. | No customisation evidenced; clipboard missing (see Q4). |

## U. Touch and pen

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| U1 | Pen pressure and tilt | missing | See E5 and E6. | Whole feature. |
| U2 | Touch gestures (pinch, pan) | partial | Camera zoom commands exist (`ED🎮️commands/🔭️view/…`, `setCameraZoom`, `zoomIn`). | Gesture mapping is host-side; not verified. |

## V. Accessibility

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| V1 | Labels for controls | partial | Inputs carry labels (`ED📌️panels/🔍️inspection/🦀️.rs:110` `try_label`); tool names have en and de (`ED🎭️modes/✏️edit/🦀️.rs:14-33`). | Structural check only. |
| V2 | Keyboard operability | partial | Tool and command keys (T1, T2). | Focus order, roles and screen-reader names not verified in plugin. |
| V3 | Contrast, reduced motion, large text | missing | No such settings found in plugin. | Whole feature. |

## W. Languages

| # | Row | Status | Evidence | Lacking |
|---|---|---|---|---|
| W1 | English and German | present | Labels are `native(en, de)` throughout (`ED🗣️terminology/🦀️.rs:40-80`); export notices bilingual (`ED📤️export/🦀️.rs:101-103`); fault notices (`SC📢️fault-notices/🦀️.rs`). | Wording and layout fit for German not verified. |

---

## Other observations

- Silent fallbacks: unknown layer kind becomes a pixel layer (`SC🌳️layer-tree-helpers/🦀️.rs:144`); unknown filter becomes Sharpen (`SC🧬️mutations/🌈️apply-filter/🦀️.rs:148`). Both are correctness risks.
- `ED🎮️commands/🧽️magic-erase/🦀️.rs:39` is registered with a handler, but no action, tool or keybinding in the plugin reaches it.
- `ED🎮️commands/🫥️select-opaque-pixels/` is registered, but no action or tool reaches it.
- `sampleColor` tool has a UI measure (`ED🎭️modes/✏️edit/🛠️tools/🦀️.rs:14`) but no command and no action arm. Repo-wide search for its gesture handler found none.
- `ED🖥️app/🦀️.rs:438` `import_media` returns `NotImplemented` by design (delegation to the reserved importer). It is not a gap.

---

## The 25 most valuable gaps (ranked by user value over effort)

Folder is the target taxonomy folder for the work. Items 1–7 are small, high-value wirings of code that already exists.

1. **Remove silent fallbacks** (unknown filter → Sharpen, unknown layer kind → pixel layer). Correctness, very low effort. Folder: `SC🧬️mutations/🌈️apply-filter/` and `SC🌳️layer-tree-helpers/`.
2. **Clipboard keyboard shortcuts** (mod+C, mod+X, mod+V) and a clipboard action row. Low effort, high daily value. Folder: `ED🔌️app-assembly/` (keybinding table) and `ED📋️clipboard/`.
3. **Eyedropper (`sampleColor`)**: command and action arm are missing, though the tool exists. Folder: `ED🎮️commands/` (new `🧪️sample-color/`) plus `ED🔁️action-bridge/`.
4. **Wire SVG import** (deserializer exists, kind excluded). Folder: `SC📸️snapshot/` (add to `RASTER_IMPORT_STDIO_KINDS`) and `ED🔌️app-assembly/` (accept list); deserializer stays in `IO📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/`.
5. **Gaussian blur and unsharp mask** (box blur only today). Folder: `FW✍️editing/` and `SC🧬️mutations/🌈️apply-filter/`.
6. **Canvas rotate and flip** (layer-only today). Folder: `SC🧬️mutations/🔄️transform-image/` and `ED🎮️commands/🔄️transform-image/`.
7. **Expose hidden commands**: `magicErase` and `selectOpaquePixels` have handlers but no action or tool. Folder: `ED🔁️action-bridge/`, `ED🔌️app-assembly/`, and `ED🎭️modes/✏️edit/🛠️tools/`.
8. **Pen pressure and tilt input**, with the existing preset pressure flags wired to the stroke kernel. Folder: `SC🧬️mutations/🖌️paint-stroke/` (add pressure to `RasterStrokePoint`), `ED🎮️commands/🖌️paint-stroke/`, `ED🎚️config/🖌️paint-tools/🖊️presets/`.
9. **Magic wand global mode and sample-all-layers option.** Folder: `ED🎮️commands/🎯️select-pixels/`.
10. **Guides, rulers and snapping on canvas** (flags exist, no consumer or drawing). Folder: `ED🎭️modes/✏️edit/🪟️windows/🖼️composite/` and `ED🎮️commands/🧭️view-aids/`.
11. **Quick mask mode.** Folder: `SC🎯️selection/` (new `🎭️quick-mask/`) and `ED🎭️modes/✏️edit/🪟️windows/🖼️composite/`.
12. **History panel and named snapshots** (inverse mutations already exist). Folder: `ED📌️panels/` (new `🕰️history/`).
13. **Exposure, vibrance and LUT adjustments.** Folder: `SC🎛️adjustment-params/` and `FW🎛️adjust/🎚️effect/`.
14. **Layer effects: inner shadow, glow, colour and gradient overlays, stroke.** Folder: `FW💄️layer-style/` and `ED🎮️commands/💄️layer-style/`.
15. **Refine edge** (smooth, contrast, decontaminate, output modes). Folder: `SC🎯️selection/🪄️refinement/` and `ED🎮️commands/🎯️select-pixels/`.
16. **Brush tips, spacing, flow, stabiliser and symmetry.** Folder: `SC🧬️mutations/🖌️paint-stroke/` and `FW🔲️pixels/✍️editing/`.
17. **Content-aware fill and inpaint.** Folder: `FW🔲️pixels/🎛️adjust/` (new `🪄️inpaint/`) and `SC🧬️mutations/🌈️fill-selection/`.
18. **Perspective and warp free transform.** Folder: `SC📐️layer-model/` (transform type) and `FW🎨️sampling/↗️affine/` (homography).
19. **Pen, Bézier and path tool with vector paths.** Folder: `SC🔤️content/` (new `🖋️path/` schema) and `ED🎮️commands/` (new path commands), with the tool in `ED🎭️modes/✏️edit/🛠️tools/🔷️shape/`.
20. **Text: inline on-canvas editing and IME composition.** Folder: `ED🎮️commands/🔤️layer-content/` and `ED🎭️modes/✏️edit/🪟️windows/🖼️composite/`.
21. **Smart objects** (non-destructive embedded documents). Folder: `SC📐️layer-model/` (new kind) and `IO🧩️composite-and-media/`.
22. **16-bit editing and ICC conversion on import and export.** Folder: `IO🧿️image-hub/` and `FW🔲️pixels/🎞️codecs/`.
23. **PSD import and export** (layers, masks, blend modes). Folder: `🗄️stdio/🗿️artifacts/` (new `🧬️psd/` stdio artifact) and `IO🏭️format-bridges/`.
24. **AVIF and RAW decode behind an interface.** Folder: `IO📥️import/🧩️deserializers/🗿️artifacts/` (new `🥑️avif/`), decoder behind the existing pixel-codec interface in `FW🔲️pixels/🎞️codecs/`.
25. **Batch processing and action recorder.** Folder: `ED🎮️commands/` (new `🎬️batch/`) and `ED🔌️app-assembly/`.

---

## Status counts

| Section | Rows | present | partial | missing |
|---|---:|---:|---:|---:|
| A. Documents and canvas | 9 | 5 | 4 | 0 |
| B. Selections | 16 | 12 | 1 | 3 |
| C. Layers | 10 | 6 | 3 | 1 |
| D. Blend modes | 2 | 2 | 0 | 0 |
| E. Brushes | 10 | 3 | 1 | 6 |
| F. Retouching | 7 | 3 | 1 | 3 |
| G. Fills, gradients, patterns | 5 | 3 | 1 | 1 |
| H. Text | 8 | 2 | 4 | 2 |
| I. Vector shapes and paths | 4 | 1 | 1 | 2 |
| J. Transforms | 6 | 4 | 1 | 1 |
| K. Adjustments | 12 | 7 | 1 | 4 |
| L. Filters | 8 | 3 | 2 | 3 |
| M. Colour management and bit depth | 4 | 0 | 1 | 3 |
| N. Histogram and info | 2 | 0 | 2 | 0 |
| O. Rulers, guides, snapping, grid | 4 | 0 | 3 | 1 |
| P. History | 3 | 1 | 0 | 2 |
| Q. Clipboard | 4 | 3 | 0 | 1 |
| R. Formats | 17 | 5 | 6 | 6 |
| S. Batch and actions | 2 | 0 | 0 | 2 |
| T. Keyboard shortcuts | 2 | 1 | 1 | 0 |
| U. Touch and pen | 2 | 0 | 1 | 1 |
| V. Accessibility | 3 | 0 | 2 | 1 |
| W. Languages | 1 | 1 | 0 | 0 |
| **Total** | **141** | **62** | **36** | **43** |

Each status is taken from the code cited in its row. No runtime result is counted, because no runtime check was run. The 25 ranked gaps below come from the partial and missing rows.


## December 31 update on whole-canvas orientation

The current reachable Raster route already has five native canvas commands in the Image panel. Each fixed Canvas Size tree row dispatches the existing transformCanvas operation, backed by the retained geometry tool. The current [browser release gate](site/raster-canvas-orientation-gate.ts) requires clockwise, counterclockwise and half turns plus both mirrors via those actual tree rows. It imports two distinct editable PNG layers through the native chooser, checks the exact rectangular RGBA export and preserved layer/image identities for each action, checks Undo after each, and checks Redo.

The [fixture](site/raster-canvas-orientation.json) includes a transparent asymmetric base, a transparent overlay, their expected composite, and five manually specified output grids. Sharp independently composited the two layers and applied all five orientations, matching every authored dimension and pixel. The orientation and PSD cases passed 6 tests and 52 assertions (20261231T171319573Z-58252-w8e899). A browser run on the retained successor is still required. The native review separately identified an eager lock-check walk that repeatedly traverses the layer tree and is examining the retained geometry path.
