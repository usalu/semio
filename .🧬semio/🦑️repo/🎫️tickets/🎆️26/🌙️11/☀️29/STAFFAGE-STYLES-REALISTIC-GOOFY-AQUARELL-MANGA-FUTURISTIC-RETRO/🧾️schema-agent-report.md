# 🧾️ Schema Agent Report

S = `🎓️teaching/🏛️architecture/🧍️staffage`

## Decisions

- Style schema is draft-07 like the main schema (not 2020-12: the main schema is draft-07 and mixed drafts break the cross-`$ref`s). Its `$id` is `semio.staffage-style` (the document version const stays `semio.staffage-style/v1`): a sibling of `semio.staffage/v2`, so the relative ref `semio.staffage/v2#/$defs/...` resolves in ajv and python-jsonschema alike.
- `StyleId` lives in the main schema (`$defs.StyleId`, twin `STYLE_IDS`/`StyleId` in `🧬️schema/🟦️.ts`) so the main schema never depends on the style schema; the style schema aliases it.
- `Style` = `oneOf [AssetStyle, FileStyle]`. `AssetStyle` (realistic, rendition `asset`) carries id/title/summary only; `FileStyle` (goofy, aquarell, manga, futuristic, retro) requires envelope, pens (per preset denominator, at least one), hatches, swatches, ink, paper, paint.
- `PaintFill` is `oneOf` by `kind`: `flat`, `wash{layers,opacity,offsetMm,edgeDarken}`, `tone{dotMm,spacingMm,angleDeg}`, `bands{steps,direction: "darker"|"lighter"}` (the contract left `direction` open), `halftone{spacingMm,angleDeg,misregisterMm}`. Outline `{factor,cap,join,texture}`, light `{azimuthDeg}`.
- `RenditionShape` = main `Shape` + `required: [swatch]`. Rendition representation has no pens/hatches (they come from the registry).
- `swatch` is optional on all 8 Shape kinds; `style-swatch-forbidden` is raised by `validateAsset` (replaces `shape-field` for that member).
- Envelope: both the styled and the realistic geometry (same asset, same denominator, default pose, ground role excluded) are evaluated; the largest deviation of any bounding-box edge, relative to the realistic extent of that axis, must be `<= envelope.tolerance`.
- `validateRendition(asset, style, rendition)`; `style` is the registry `Style`. A rendition with range/bone errors skips the envelope measurement.
- `validateManifest(manifest, assets, renditions?)`: new optional map asset id -> styles on disk; `manifestStylesIssues` also exported. Without the map only `realistic` is expected.

## Files

Created
- `S/🧬️schema/🎭️style/🔣️.json`, `S/🧬️schema/🎭️style/🟦️.ts`
- `S/🗂️catalog/🎭️styles/realistic/🔣️.json`
- `S/🔨️modules/🗂️catalog/🎭️styles/🟦️.ts` (`validateStyle`, `validateRendition`, `manifestStylesIssues`, `boxDeviation`, `STYLE_CODES`, `STYLES_FOLDER`)
- `S/🧫️fixtures/🎭️styles/style/🔣️.json`, `S/🧫️fixtures/🎭️styles/rendition/🔣️.json` (fixture style and rendition of the sample figure), `S/🧫️fixtures/🎭️style-schema/🔣️.json` (54 vectors)
- `S/🧪️tests/🎭️style-schema/🟦️.ts`, `🥒️.feature`, `🐍️.py`
- Ticket scripts: `🧰️schema-main-apply.py`, `🧰️manifest-styles.py` (re-runnable), `🧰️make-style-fixtures.py`, `🧰️vector-check.py`

Edited
- `S/🧬️schema/🔣️.json` (swatch on 8 shapes, `StyleId`, `ManifestEntry.styles` required), `S/🧬️schema/🟦️.ts`
- `S/🗂️catalog/🔣️.json` (375 rows get `styles`)
- `S/🔨️modules/🗂️catalog/🟦️.ts` (`style-swatch-forbidden`, `validateManifest` third argument), `S/🔨️modules/🗂️catalog/📥️files/🟦️.ts` (`loadStyles`, `readRendition(categoryFolder, slug, style, root?)`, `availableStyles`, `availableStylesByAsset`, `LoadedStyle`), `S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts` (registry and rendition validation, manifest styles)
- `S/📦️packages/🟦️typescript/🟦️.ts` (exports)
- `S/🧪️tests/🧰️support/🐍️.ts`, `🐍️oracles/pyproject.toml`, `uv.lock` (group `schema`: jsonschema)
- `S/🧪️tests/🧬️schema-conformance/🟦️.ts` (catalog scan skips `🎭️styles`), `S/🧫️fixtures/✅️asset-validation/🔣️.json` (manifest rows get `styles`)
- `S/README.md` (section Styles)

## Verification

See the end of this file.

Run with the provisioned bun runtime of the repo directly, because `repo exec` queued 25 minutes on host memory capacity (reservations held by other agents). Vitest filters style-schema, schema-twin, asset-power, bounded-catalog-load, schema-conformance, asset-validation, tag-titles, valid-range-coverage, fill-rule, course-coverage: 10 files, 331 tests, all green. `🧪️tests/🎭️style-schema` covers 54 vectors (ajv, python-jsonschema and the owned validator agree), every style document and rendition file on disk at that time (6 style documents, the approval-set renditions against their assets and the registry), the manifest `styles` against the disk and the loader.

Catalog scanners that took every `🗂️catalog/*/*/🔣️.json` for an asset now skip the registry folder `🎭️styles`: `🧫️fixtures/🌡️thermal`, tests fill-rule, `🧰️support/🧊️`, `🧰️support/🧊️volumes`, tag-titles, valid-range-coverage, `🧊️three-views/🧰️`, `🔭️multiview-coverage/🧰️`, react catalog-payload.

Re-run `python3 🧰️manifest-styles.py <S>` after more rendition files land; the manifest test in style-schema fails while a row disagrees with the disk.

Not run: `style-analytic-view` (depiction, CLI and viewer own it), a full typecheck, the whole-catalog `🩺️check` CLI.
