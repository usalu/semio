# 🎨️ generation2d fix: preview painting fidelity of 2D drawings

Scope: `🧰️framework/🔨️modules/◻️2d/🟦️.ts`, `📐️drawing-contract/**`, their TypeScript tests and fixtures, the vitest config under `◻️2d/🧪️tests/🎚️config`, and the text alignment case.

## Audit claims checked against the code

- **W3 `font` vs `family`: true.** The kernel serialises `family`; painter and contract read `font`.
- **W5 text without fill invisible: obsolete.** The kernel now gives new text a black fill and its SVG export writes `fill="none"` for an absent fill, so the painter keeps painting nothing without a fill.
- **W1/W2 exports drop clip and gradients, W6:** generation2d IO and operators, not owned here, not re-checked.
- **W8 TS SVG markup: true** (no text, gradient, clip, cap, join, dash; hard-coded `evenodd`).
- **Miter limit:** the kernel SVG and PDF export now use 10. Painter and markup set 10 explicitly.

## Changed

- Text node is `{ x, y, content, size, family?, anchor?, baseline? }`. The kernel emits `family` only; print charts (below) emit `anchor` and `baseline`, so these stay.
- Schema of the wire scene: `📐️drawing-contract/🧬️schema/🔣️.json`.
- Painter: quoted authored family (`sans-serif` when absent); anchor and baseline; explicit miter limit; circle and ellipse as arcs (were 64-gons); gradient offsets clamped and ordered (canvas threw outside 0..1); radial `r <= 0` is one colour; an empty clip hides the node (was ignored).
- `drawingSceneToSvgMarkup` writes text, gradients, clip, cap, join, dash, miter limit; no `evenodd`.
- Tests: `📐️drawing-contract/🧪️tests/` (schema by Ajv, `@napi-rs/canvas` against `sharp`/librsvg). Alignment case uses kernel-shaped text and loads the catalog fonts into Chromium.

## Needed outside this scope (report only)

- `🖍️drawing/🧾️svg-and-pdf-export/🦀️.rs`, `serialize_svg`: opacity is element (group) opacity; canvas applies it to fill and stroke separately. No operator sets opacity today, so the two cannot differ yet.
- `📦️packages/🟦️typescript/📋️project.json`: `namedInputs.default` does not list `📐️drawing-contract/**` or `📝️text/**` (only `reads` covers them).
- Product caller: no non-test TypeScript caller of `paintDrawingScene` was found in `✏️s` or `🧰️framework`. The host that shows generation2d drawings must be confirmed to use this painter.
- The painter does not load catalog fonts; the host must register `Anta`, `Kelly Slab`, `Share Tech Mono`, `Noto Emoji` before painting.

## Test runs: green for the contract test and the alignment case

- Run `20261222T203022717Z-35846-ye6osu` (wrapper, snapshot `faaa13e4d1b3`, exit 0): `📐️drawing-contract/🧪️tests/🟦️.ts` 25/25; `📝️text/🧪️tests/⚓️alignment/🥒️.feature` 16/16, parity 8/8.
- The run before it failed on two hand-derived fixture samples and a wrong font path in the alignment adapter; no painter change was needed.
- Not run: the text unit test, the 2d index suite, the renderer paint and path tests, the draw canvas/SVG agreement test (they also use this painter). No type check.
- No red run was observed against the old painter.

## Which code paints `generation2d.view.preview` (traced by reading, no runs)

**Not the `◻️2d` painter.** `paintDrawingScene` has no product caller; the fix above does not change the preview.

Path (`GEN` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any`, `ENG` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`):

1. `GEN/👁️viewer/🎭️modes/👁️view/🪟️windows/👁️preview/🦀️.rs:41-57`: `evaluated_drawing_layers`, then `Canvas2dScene { layers_json }`.
2. `GEN/🚪️io/📝️text/📸️snapshot/🦀️.rs:241` (`scene_layers_from_nodes`) turns kernel scene nodes into layers; `:158` segments, `:173` text, `:274` rectangle projection. The editor preview windows use `evaluated_drawing_layers_with_text`, whose `:188` (`received_text_layer`) takes the scene-read text wire (`🌊️flow/🖍️drawing/🔐️scene-read/📝️text/🦀️.rs:23-28`).
3. Painters: web `ENG/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts:355` → `🎨️paint/🟦️.ts:135` (`drawSceneNode`); native `ENG/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🖼️scene-nodes-and-image-upload/🦀️.rs:87` (`render_canvas_scene_node`), layer types at `🗃️scene-state/✍️editor-ink-gumball-and-canvas-layer-wire/🦀️.rs:270-440`.

| Defect | Web | Native wgpu |
| --- | --- | --- |
| Font family | fine (`text.fontFamily`) | fine |
| Fill, stroke cap/join/dash, miter 10, transform | fine | fine |
| Clip | **dropped**: the projection (`:241-272`) copies no clip into the layer's `clipPaths`, which both painters support | same |
| Fill rule | **wrong**: the layer sets no `fillRule`, painters default to `evenodd` (`🎨️paint/🟦️.ts:184`, `🎨️paint/🦀️.rs:50-55`); the kernel SVG export is `nonzero` | same |
| Text without fill | **wrong**: `:261` injects black (stroke-only text turns solid); the kernel writes `fill="none"` | paints it in the stroke colour (`:167-171` of the wgpu file) |
| Gradients | shapes fine; offsets are clamped but not made monotonic (`:90`, `:95`) | degenerate gradient paints nothing (`:223`) where web paints the last stop; text gradient is one colour (`:168`) |
| Editor text via scene-read | a stroke other than butt/miter removes the whole text (`snapshot/🦀️.rs:206`); dash is replaced by `[]`; clipped text is refused (`scene-read/📝️text/🦀️.rs:26`) | same |
| Group opacity | fine (`paintCompositedLayers`) | applied per primitive |

Ownership: none of these files is in `◻️2d`. The projection (`GEN/🚪️io/.../📸️snapshot/🦀️.rs`) belongs to generation2d and is where clip, `fillRule: "nonzero"` and the black-text injection are fixed. Both painters are the shared renderer. Scene-read is the drawing kernel. None were edited.

Fonts: the web preview relies on the `@font-face` rules in `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🤖️generated/🔤️palette-fonts/🎨️.css`, which name subsets as separate families (`Anta Extended`, …), so a canvas font of `"Anta"` alone may fall back for non-latin glyphs (not checked further).

## Publication check: g1-m04's placement scenario (restored)

- Their three alignment files are byte-identical to `HEAD` (sha256 prefixes match the held-back winners). The anchor x baseline scenario and its four vectors are back next to the catalog-family cases; vectors now carry `x`, `y`.
- No rule contradicts it. Removing `anchor`/`baseline` was my error: `🧰️framework/🛍️products/📓️print/🧬️schema/💡️inferences/🖼️render/🟦️.ts:289` emits them into this `DrawingScene` (my first search for producers was truncated).
- Their generic `monospace`/`serif` family vectors are replaced by catalog families.


## Print renamed to `family` (approved), and the remaining tests

Renamed: `📓️print/🧬️schema/💡️inferences/🖼️render/🟦️.ts` (emitter), `🔬️probes/🟦️.ts`, `DrawingNode` in `🧬️schema/💡️inferences/🔣️.json` and `🚪️io/📝️text/💡️inferences/🔣️.json`, three scene cases in `🧪️tests/📜️chart-inference-result/🧫️fixtures/🔣️.json`. Print's own `RenderItem.font` is not the drawing contract and stays. No other emitter of the contract's text `font` was found; print has no Rust drawing-scene type.

Gradient stops follow the SVG rule (decided by the parent): authored order, offsets clamped to 0..1 and each at least the previous one. The sorting tried in between is reverted.

Run `20261222T204304821Z-61695-hso4nd`: text unit 6/6, 2d index 3/3, renderer paint 20/20, path 6/6; print render-scene 138/272, chart-inference-result 13/16, canvas/SVG agreement 46/47.
Run `20261222T205322665Z-83165-dxkk6t` (after the fixes): chart-inference-result 16/16, contract 25/25, canvas/SVG agreement 46/47.

Still failing, not from this work:
- canvas/SVG agreement: draw's sampling fixture has new `conicGradient` cases that its own `fillStyleFixture` does not decode yet (draw owner).
- print render-scene: `tikz-mirrors-the-scene` writes 38 statements where the specification fixes 34; after it the adapter closes admission, so 133 further scenarios did not run (print owner).

Did not run: the print probe harness (`@semio-tech/print-viz-inference:test`), any type check, any Rust.

## Gradient rule: draw fixtures that expect sorted stops (draw owner, not followed)

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎨️fill/🎨️sampling/🔣️.json:165` (`authored-unsorted-stops`): samples expect stops sorted by offset.
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎨️fill/🎨️sampling/🔣️.json:684` (`collapsed-unsorted-tied-stops`): degenerate gradient expects the tied highest offset after sorting; under the SVG rule all offsets become 1 and the last authored stop (yellow) wins. This one reaches this painter through the canvas/SVG agreement test, which will fail on it for the raster renderer.

Run `20261222T210031264Z-3491-vvfgz2`: contract 25/25, generation2d svg-page 2/2. The canvas/SVG agreement test was not re-run after the revert.
