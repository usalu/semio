# 📝️ Lane sonnet-renditions (2026-12-13)

## Result
- 40 house renditions validated with `validateRendition` (script `T/🧰️sonnet-renditions/renditions.ts`, staged variant `renditions-staged.ts`, env `CATALOG=<root>`). 35 (7 houses x 5 styles) pass on the live tree. All 5 renditions of `courtyard-pool-house` failed with `style-bone-unknown`: they bind the loggia glazing shapes/solids (`loggia-slider`, `glass-loggia-sliding`, ...) to bone `loggia-slider`, which the current asset rig no longer has (the asset binds the sliding glass to `house`). Fix: rebind `"bone": "loggia-slider"` to `"house"` in the 5 files (asset-consistent, no modelling). Proven on a staged catalog: all 5 pass.
- Manifest: the 8 house rows now list `realistic, goofy, aquarell, manga, futuristic, retro` (order of the other rows). Whole-catalog comparison of every manifest row against the files on disk: 0 mismatches after the change (only the 8 houses were off before). `provenance.notes` is already a `Text` object in all 40 files (no string defect left).
- Release checker: `H/release/check-release-artifact.mjs` now finds renditions by content (`semio.staffage-style/v1`, not an import chunk), assets still by `🔣️.json-` chunk name. Run on the live dist: `390 valid catalog modules and 1950 style renditions verified` (was 0 renditions before).

## Replica set-back
The daemon reset my catalog edits to HEAD (manifest and the 5 courtyard files). Final files are in `T/🧰️sonnet-renditions/landing/` (relative to the catalog: `🔣️.json`, `🏠️houses/courtyard-pool-house/🎭️styles/<style>/🔣️.json`), before-versions in `before/`. The release checker survived on disk and is also copied to `landing-repo/<repo-relative path>`. Landing: copy `landing/*` over `S/🗂️catalog`. Note: do not land the manifest without the courtyard files (whole-catalog check requires files == rows).

## Tests (task 3)
Not run green/red: `repo test-file` (MCP and CLI, `.ts` and `🥒️.feature` paths) fails before running with "The test-file policy ... 🔣️.json of this checkout is not valid: /pool is not allowed" (and the live build tool fails to load: `nativeImageBudgetNowBytesV1` missing). Native fallback `bun test` under `repo capacity run` runs 0 tests (the suite adapter needs the repo runner). Needs the repo test-file policy fixed; then run quick and long of `🎭️style-schema`, `🎭️style-scales`, `🎭️style-volumes`, `🎭️style-paint` and the style-schema `catalog-documents` once the landing is applied.

## Modelling needed
None: no rendition needed envelope, scale or volume modelling.
