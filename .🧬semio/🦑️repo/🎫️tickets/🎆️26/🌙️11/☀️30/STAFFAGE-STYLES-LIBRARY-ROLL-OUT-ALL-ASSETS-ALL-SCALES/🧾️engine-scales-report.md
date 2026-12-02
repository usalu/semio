# 🧾️ Engine: styles at every scale

S = `🎓️teaching/🏛️architecture/🧍️staffage`. Tools and commands: `🧾️tools-ready.md`.

## What changed
- **Registries** (`S/🗂️catalog/🎭️styles/*/🔣️.json`): pens for 1:100, 1:200 and 1:500 exactly as `🎚️<style>-scale-rules.md` ask (goofy 0.2/0.16/0.12/0.08 on all roles; aquarell, manga, futuristic, retro as in their rules; no pen is null). Retro got the two flat twins `teal-flat` and `burnt-orange-flat` its rules request. Goofy got `look.outline.scales` {100: 0.4, 200: 0.3, 500: 0.2} (hull = pen of the scale times factor, as its rules say); the other styles keep one `look.outline.widthMm` for all scales (their rules say so).
- **Schema (schema-first)**: `🧬️schema/🎭️style/🔣️.json` + `🟦️.ts`: `look.outline.scales` (optional paper-mm width per preset denominator). New `outlineWidthMm(style, denominator)` in `🔨️modules/🧊️volume/🎨️looks`, used by the 3D hull (`🧊️volume`) and the axonometric outline. All other paint/look values (`offsetMm`, `dotMm`, `spacingMm`, `misregisterMm`, wash jitter cap, hull width times denominator over 1000) were already paper millimetres, applied unscaled: verified, nothing hard-coded to 1:50 remained in style code (grep of `50` literals in evaluation, depiction, volume, export, catalog and React style modules).
- **Evaluation** (`🔨️modules/🧮️evaluation`): `styledPick(asset, styling, requested)` picks the drawn scale with the asset's own rule among the scales the rendition has (before: the asset's pick, which threw when the rendition lacked exactly that scale although another drawn scale covered the request at a range border). Exported; used by `evaluate`, so pens, `sourceOf`, axonometric and depiction follow.
- **Validator** (`🔨️modules/🗂️catalog/🎭️styles`): `validRange` must equal the asset's (`style-range-invalid`); `style-volumes-mismatch` now means: a drawn scale without body, or a body without drawing where the asset does have a drawing at that scale. A body without a drawing is allowed where the asset's own 2D is `unavailable` (77 assets at 1:500, 7 at 1:200; the realistic asset still has volumes there). Envelopes (2D and 3D) were already measured against the realistic scale of the same denominator.
- **Viewer** (React `🎭️styles`): the style select is offered exactly at the drawn scales (2D) and modelled scales (3D model, axonometric); the `range` reason now names the drawn scales ("drawn for 1:50, 1:200, not for 1:100", en and de) instead of a min..max that could include gaps. `drawnScalesOf` added.
- **Manifest**: `styles` stays a list of ids. Decision: no per-style scales in the manifest, the rendition file is the single source (the viewer loads it on demand), a second list across 375 files edited concurrently would only drift. `T1/🧰️manifest-styles.py` is unchanged and still correct.
- **Tools** in T2: `🧰️styled-model-preview.ts --scale`, `🧰️check-styles-all.ts`, `🧰️check-volumes.ts` (filters `--style --asset --scale`), `🧰️rollout-status.py`.
- README "Styles" has an "Every scale" paragraph.

## Tests (all through `repo test-file`, `SEMIO_TEST_LEVEL=long SEMIO_TEST_FILE_OFFLOAD=never`)
- New `S/🧪️tests/🎭️style-scales` (`🟦️.ts`, `🥒️.feature`, python oracle `🐍️.py`; fixtures `🧫️fixtures/🎭️style-scales`, `🎭️styles/style-scales`, `🎭️styles/rendition-scales`): 21 tests. Pick of the drawn scale and outline width per scale cross-checked by an independent python oracle; envelope per scale (2D at 1:200 and 3D at 1:500 name only their scale); range, pens, volumes mismatch and the 2D-unavailable case; drawing at every scale uses pen x factor; partial renditions refuse missing scales by name; hull offset = paper width x denominator/1000 per scale; modelOfAsset over all four or the modelled scales; GLB at 1:200/1:500 loaded by three and accepted by the Khronos validator; MuPDF raster of every scale; ajv on the fixtures.
- Existing: style-schema 88/88, style-paint 28/28, style-volumes 23/23, axonometric-depiction 65/65, model-looks 14/14, model-scales 39/39, model-exports 18/18, evaluation-state 7/7, representation-resolution 8/8, React style-model 16/16 (new multi-scale viewer test), style-select 17/17 (assertions follow the new reason text). Not re-run: model-batch (unchanged paths).
- Typecheck (`repo typecheck --local <files>`): touched modules, tests and React files pass.
- Real catalog today: `🧰️check-styles-all.ts` problems 0 on the existing renditions.

## Notes for modellers
- Preview at 1:100/200/500 needs the rendition to carry that scale; where the asset has no 2D at the scale the tool validates only and exits 3.
- Hatches of the registry are paper-mm and not per scale; the rules of each style drop them at coarse scales.

Generated output of this work (`T2/🗑️generated/engine`) is deleted.
