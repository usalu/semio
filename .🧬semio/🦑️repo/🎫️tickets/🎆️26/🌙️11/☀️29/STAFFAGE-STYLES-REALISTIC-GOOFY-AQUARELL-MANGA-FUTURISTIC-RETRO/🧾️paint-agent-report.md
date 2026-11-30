# 🧾️ Paint agent report

S = `🎓️teaching/🏛️architecture/🧍️staffage`.

## Design

- Seam: `evaluate(asset, query, selector, styling?)` (also `evaluateDrawing`, `restated`). `Styling = { style: FileStyle, rendition: Rendition }` is defined in `🔨️modules/🔗️contracts/🟦️.ts` and carried as `EvaluatedState.styled?`. The rendition geometry of the preset denominator the realistic resolution picked replaces the authored geometry, on the same rig and the same carry/evaluate pipeline (poses and clips work). `style-unavailable` when the rendition has no representation or the requested scale is outside its `validRange` (never substituted). Pure, no I/O.
- `sourceOf(state)` takes pens and hatches from the style registry when styled. `DepictionCommon.style: StyleId` is required; `DrawingScene.metadata.style` carries it.
- `depict`: `checkStyle` throws `StyleError` (bilingual `reason`, stable `code`): `style-analytic-view`, `style-axonometric-view`, `style-mismatch`, `style-unavailable`, `style-symbol`, `style-swatch-unknown`, `style-pens-missing` (module `🎨️depiction/🎭️style/🚫️error`). Styled graphic views use the style paper and ink as background and ink.
- Paint module `🎨️depiction/🎭️style/🟦️.ts` (`fillItems`, `outlineItems`, `drawStyled`, `dotsIn`, `prng`, `seedOf`): flat, wash, tone (screentone, mirrored above 50 % coverage, spot black), bands (half-plane clips towards the shadow), halftone (misregister along the shadow + graded dots); outlines uniform, brush, pencil (two broken passes), glow (3 strokes). Dots are clipped by shrinking to the edge clearance; capped at 4000 per shape. Seeds: FNV-1a over `asset|style|shape|viewpoint`, mulberry32. Items are plain `path` items in the `fill` layer (z order preserved, ids `shape:<id>` first).
- `Stroke.cap/join` extended with `square`/`bevel`; the PDF writer maps them (opacity was already handled through ExtGState). SVG, PNG/MP4 (rsvg) and the React viewer draw the items unchanged.
- Export CLI: required `--style` for 2D formats (refused for model formats; refused with analytic views, axonometric and sheets unless realistic); style in the file stem (`...-<view>-<style>-<viewpoint>-1to<scale>`); `stylingOf` loads registry and rendition via `loadStyles`/`readRendition`. Preview CLI: required `--style` (non-realistic needs `--asset` + catalog, default views are the four graphic ones).

## Files changed

- `🔨️modules/🔗️contracts/🟦️.ts`, `🔨️modules/🧮️evaluation/🟦️.ts`, `🔨️modules/🎨️depiction/🟦️.ts`, `🔨️modules/🎨️depiction/🧩️shapes/🟦️.ts` (`drawHatches`, `ROLE_LAYER`, `OutlineRun` exported), `🔨️modules/🎨️depiction/🎭️style/🟦️.ts` (new), `🔨️modules/🎨️depiction/🎭️style/🚫️error/🟦️.ts` (new), `🔨️modules/🎨️depiction/🖨️preview/🟦️.ts`, `🔨️modules/📤️export/🎬️cli/🟦️.ts`, `🔨️modules/📤️export/📕️pdf/🟦️.ts`.
- Helpers `defaultDepictionOptions(style, view, ...)` / `textlessDepictionOptions(style, view, ...)` take the style first; every caller passes `"realistic"` (35 files: catalog check, cast, react pipeline `depictionOptions`, tests). CLI argv in tests got `--style realistic`; file-name expectations got `-realistic-`.
- New test: `🧪️tests/🎭️style-paint/{🟦️.ts,🥒️.feature,🐍️.py}`, vectors `🧫️fixtures/🎭️style-paint/🔣️.json`.
- Ticket: `🧰️render-approval.ts`, this report.

## Tests

- `🧪️tests/🎭️style-paint`: 19 passed (hand-derived vectors per paint kind, shapely for band areas, dot containment and coverage, independent FNV-1a/mulberry32 in Python, MuPDF raster: palette, no leak outside, screentone luminance, end-to-end `evaluate`+`depict` with the schema agent's rendition fixture, all refusals).
- Still green: seven-modes, view-synchrony, textless-depiction, line-hierarchy, representation-resolution. `multiview-sheet` was killed by the 15 s quick-level budget on a busy host (not re-run to completion).
- Typecheck of my files passes. The React viewer files currently fail only on the `style` field of `DepictionRequest`/`ComparePane`, which the viewer agent is adding concurrently (the pipeline passes `"realistic"` until then).
- Not done: sheets, cast and axonometric with a style (refused/realistic); styled 3D. Not run: the full suite.

## Render script

```
repo tools exec bun -- <ticket folder>/🧰️render-approval.ts [--assets apple-tree,domestic-cat] [--catalog <dir>]
```
(if `repo tools exec` is slow on a busy host, the provisioned bun under `.cache/b/t/m/bun/*/bun` runs it directly: 16 s for one asset). Output: `🗑️generated/approval/<style>/<slug>-<view>.svg` (light-solid) and `<slug>-<view>-line.svg` (light-line) at 1:50 for every asset that has a rendition file, plus `🗑️generated/approval/index.html` (rows assets, columns realistic + 5 styles; a cell that cannot be drawn shows the reason). Delete `🗑️generated` when the ticket is done.

## Follow-ups (coordinator round 2)

1. **No outline per role**: schema-first `paint.outline.roles` (optional `ShapeRole[]`, `🧬️schema/🎭️style/🔣️.json` and `🟦️.ts`): roles left out have no key line in the solid views; line views outline every role. Retro: `"roles": ["detail", "texture"]` gives unoutlined colour shapes (role `body`). Vector `outlineRoles` + test.
2. **Glazing**: decided opaque swatch in every style (no 45 % mixing); line views still draw none. Test updated.
3. **`🧰️render-approval.ts`**: no longer wipes anything; writes only its own files; `--asset a,b` (alias `--assets`) and `--style x,y` filters; `index.html` rebuilt from all files on disk; failures go to `<style>/<slug>.error.txt`.
4. **Sheets**: multiview sheets (`sheet-svg/pdf/dxf/dwg`, preview `--views`) work with a style: `DrawOptions.styling` threads the rendition through `drawingsOf`; the CLI passes it. Axonometric (also in a sheet) and analytic views stay refused. Test in `🎭️style-paint`.
5. **multiview-sheet**: 27/27 green with a 300 s test timeout (it exceeds the 15 s quick budget on a busy host, about 40 s).
6. **Accent lines**: an unfilled shape with a swatch strokes in that swatch colour (else ink). Vector + test.
7. **Pens for small assets**: decided no size-scaled pen rule (one outline weight rule per style); a shape states `penMm` itself, which `prepare` already honours. Documented in README "Styles" (Paint paragraph).

`🎭️style-paint`: 22 passed.

## Follow-ups (coordinator round 3, aquarell)

- **Wash knock-out**: every wash shape first draws `knockout:<id>`, an opaque fill in the paper colour of the style, then its translucent layers (`shape:<id>` is the first layer) and the edge. The wash stays translucent against paper but hides what lies behind; z order is the item order of the fill layer, so higher shapes cover lower ones as for every other paint. Vector + test (`🎭️style-paint`).
- **Jitter cap**: schema-first optional `wash.relativeJitter` (0..0.5, default `RELATIVE_JITTER` = 0.04): the jitter is `min(offsetMm, relativeJitter × minor extent of the shape)`, so small shapes keep crisp edges. Test: a 2 mm square never moves more than 0.08 mm.
- `🎭️style-paint`: 23 passed.

## Follow-ups (coordinator round 4)

- **No dot cap**: `DOT_LIMIT` and the spacing widening are gone. A shape keeps its exact spacing and all dots; they form one compound path item per shape (tone `tone:<id>`, halftone `halftone:<id>`); bands were never capped. Vector/test: a 100 mm square at 1 mm spacing has exactly 10000 dots, the last at 100 mm in x and y, in one item.
- **Approval renders**: `🧰️render-approval.ts` now also renders `dark-solid` (`<slug>-<view>-dark.svg`), rasterises every file it writes to PNG (MuPDF in the locked `documents` oracle env, via `🧰️rasterize-approval.py`, 8 px/mm, `--px-per-mm n`, `--png none` to skip) and `index.html` shows the PNGs with a light solid / light line / dark solid toggle.
- **Per-bone knock-out** (replaces the per-shape one): `knockoutOf` / `drawStyled` paint the `knockout:<id>` paper fills of all wash shapes of one bone together, beneath the lowest-order shape of that bone. Washes of one bone glaze over each other, forms of other bones behind stay hidden. Known limit: a shape of another bone that lies between two shapes of the same bone in z order is hidden by the group knock-out only for the lower one. Test with order a1 (bone b), c (bone c), a2 (bone b).
- **`outline.lineRoles`** (schema-first, optional, documented): roles outlined in the line views; absent = every role (explicit in the schema text; `roles` is the solid counterpart, absent = every role).
- **`swatch.treated`** (schema-first, **required** boolean): true = the fill treatment applies, false = flat in the swatch colour. Set `"treated": true` explicitly on every swatch of `🗂️catalog/🎭️styles/{aquarell,goofy,manga,futuristic,retro}/🔣️.json` (realistic has no swatches) and of `🧫️fixtures/🎭️styles/style/🔣️.json`; I inserted the key in place without reformatting the rest (re-read the file before editing: modellers, set `treated: false` for plain cream faces etc.). Test: an untreated swatch is flat for wash, tone, bands and halftone.
- `🎭️style-paint`: 27 passed, `🎭️style-schema`: 64 passed.

## Follow-up (coordinator round 5)

- **`lineRoles` is a drawing filter**: in a line view a role not in `outline.lineRoles` is not drawn at all (no paper fill, no outline, no occlusion of lines behind it; also no hatches); absent = every role. `drawStyled` filters the prepared shapes up front, the solid views are unaffected. Schema text updated; test "lineRoles: a role left out is not drawn in a line view at all" (a body shape in front of a detail line leaves the line and adds no `cloud` item; the solid view still draws it).
- Tests: `🎭️style-paint` 28 passed (it needs more than the 15 s quick budget on a cold, busy host), `🎨️seven-modes` 6 passed, `🎭️style-schema` 64 passed.
- Re-rendered every approval render (all styles, all assets that have a rendition, light solid, light line, dark solid, PNG) with `🧰️render-approval.ts`, no `*.error.txt`; `index.html` rebuilt (the sheet lists everything on disk, 60 slugs including stray files other agents wrote there).
