# 🧾️ Engine: the 3D hull follows the contour of its figure

S = `🎓️teaching/🏛️architecture/🧍️staffage`. Written by `engine-hull`.

## Problem
`look.outline.widthMm` and `look.outline.scales` give one hull width per style and scale. A small figure draws its 2D shapes with a thinner `penMm` (goofy rules: cat, chair from 1:100, adult at 1:500), but its 3D hull (stage, axonometric, GLB, FBX) kept the style width and became almost all ink.

## Decision (schema-first)
`StyleVolume.outlineMm` (optional, paper millimetres, `exclusiveMinimum 0`) in `S/🧬️schema/🎭️style/🔣️.json` and `🟦️.ts`: the hull width of this figure at this scale. Chosen over deriving it from `penMm` because the pen is optional per shape (many shapes, any value, none for non-small figures), a derivation would be an implicit rule between 2D and 3D, and the body already is the per-scale 3D artefact; one number beside `body` is explicit, validated and readable by every language.

Width resolution, `outlineWidthMm(style, denominator, figureMm?)` (`🔨️modules/🧊️volume/🎨️looks`): `figureMm`, else `look.outline.scales[denominator]`, else `look.outline.widthMm`; `undefined` without `look.outline` (a style without outline has no hull to thin).

Followed by: `styledAt` (carries `outlineMm` in the new `StyledVolume`, so the cached volume object stays one per styled volume) then `fragmentOf` (3D hull shell of GLB, FBX, model, stage, batch) and the axonometric depiction (ink edges of `-solid` views, through `styledAssetOf`). Validator: `style-outline-unused` when `outlineMm` is stated for a style without `look.outline` (en, de).

## Data and rule for modellers
Rule: `outlineMm` = `penMm x paint.outline.factor` of the small figure (the 2D contour on paper); state it on every scale where the figure uses `penMm`. Goofy values: cat 1:50 0.3, 1:100 0.2, 1:200 0.15, 1:500 0.1 (body only); cafe-chair 1:100 0.2, 1:200 0.15, 1:500 0.1; standing-adult 1:500 0.1. `T2/🧰️goofy/board.py` writes it automatically (`Figure(slug, scale, pen=...)`; the cat 1:500 call now passes `pen=0.04`); the 1:50 cat entry was added by hand.

## Tests
`S/🧪️tests/🎭️style-scales` extended (24 tests, was 21): python oracle of the width (`figures` vectors, `🧫️fixtures/🎭️style-scales`), model hull offsets per scale (figure scale thin, other scales style width, `modelOfAsset` per scene), GLB of the thin scale accepted by the Khronos validator, axonometric edge width, `style-outline-unused`, ajv accepts `outlineMm` and refuses 0 and negative. `style-schema` code list gains `style-outline-unused`. Check: `check-styles-all` no problem in the three goofy files (only others' `manifest-styles-mismatch` rows). Suites run: style-scales, style-schema (87/88, the one failure is the manifest/disk mismatch of other modellers' new rendition files), see summary for the rest.

## Incident
While adding the field, a faulty script truncated the goofy standing-adult rendition to 0 bytes for about a minute; restored from HEAD and regenerated 1:100, 1:200, 1:500 with `T2/🧰️goofy/standing-adult.py` (shape and solid counts equal the approved table). cat and chair 1:100..500 were regenerated with their scripts too (counts equal the approved table).
