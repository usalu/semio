# 📝️ Lane fable-corner-twin: Coping over the Glass Railing (HG-1) and the Twin Sliding-Door Arrow (2026-12-12)

Both requests are fixed in the author scripts, regenerated, proven, checked and published. The lane was interrupted by a usage limit while the corner check was queued and finished by a second agent from the same state (candidate regenerated from the script byte-identical before continuing).

## What changed

- **corner-football-house, HG-1.** At 1:50 and 1:100 the single ring `us-coping` is replaced by three strips `us-coping-north`, `us-coping-west`, `us-coping-east` that end at the plate ends (z = ±7.2 m), so no coping runs along the nose. The glass plate `roof-railing-glass` rises to +7.92 (`Y_NOSE_RAIL`, 0.07 m above the parapet, 0.05 m above the 20 mm coping `COPING_T`). South, west and east elevations, section A and the roof plan are derived from the same solids and follow. At 1:200 and 1:500 the model never had a coping solid (0 occurrences in the previously published file as well), so the plate stays flush with the parapet at +7.85 there and nothing overlaps.
- **twin-cantilever-house.** The loggia sliding-door arrow of the upper floor plan carries both barbs at 1:50, 1:100 and 1:200; the ground-floor sliding arrow had the same half arrow and is corrected too.

## Evidence

| Step | corner-football-house | twin-cantilever-house |
| --- | --- | --- |
| Regenerate (`python3 author-<slug>.py`) | reproduces the candidate byte-identical | reproduces |
| Full proof (`r3-validate.ts --file … --volumes`) | `VALID file/corner-football-house (file as it is): schema 0, validateAsset 0, checkVolumes 0` | `VALID`, schema 0 |
| Check CLI (`🔨️modules/🗂️catalog/🩺️check/🟦️.ts --file …`) | `✓ corner-football-house (1/1)`, exit 0, every drawing suitable under office-laser | `✓ twin-cantilever-house (1/1)`, exit 0 |
| `publish.ts <slug>` | `published corner-football-house`, manifest row replaced, 8 assets in the collection, powerW 4950; catalog file byte-identical to the candidate | published 08:56, byte-identical |

All heavy runs went through `repo capacity run --memory=1000…2048`, one at a time.

Renders opened (PNG read) for corner-football-house, product depiction, en and de:

- Whole sheets of `elevation-south`, `elevation-west`, `elevation-east`, `section-a`, `roof-plan` at 1:50, 1:100 and 1:200 in en and de were rendered (30 sheets); the 1:50 en set was opened whole.
- Nose details opened: south elevation 1:50 en, 1:100 de, 1:200 en; east elevation 1:50 en, 1:100 de; section A 1:50 en, 1:100 de, 1:200 de; roof plan 1:50 en (east corner), 1:100 en (west corner). In the elevations the coping stops at the plate end and the plate edge stands above the parapet line; in the section the cut plate rises above the coping level; in the roof plan the side copings end at the plate and only the thin plate runs along the nose.
- Standard views (elevation, front, plan, axonometric) at 1:50 and 1:200 opened; 1:100 rendered.
- Twin: upper floor plan loggia detail at 1:50 and 1:100 in en and de opened by the first agent, both barbs present.

In the east and west elevations a coping line is still visible behind the glass plate. That is the coping of the far long side seen through the glass (the nose is oblique in plan), not a coping on the plate.

## Left

- The geometry of en and de sheets is identical (only lettering differs), so details were opened in one language per scale and sheet, not in both. The west-elevation nose detail and the 1:200 east and west details were only seen on whole sheets and as low strips.
- At 1:200 the plate top coincides with the parapet line, so the railing does not read as a separate element in the south elevation at that scale (unchanged behaviour).
- `🗑️generated/fable-corner-twin/` holds the logs and PNGs of this lane for the coordinator; delete it when the ticket closes.

## Files changed

- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/assets/corner-football-house/author-corner-football-house.py` and `🔣️.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/assets/twin-cantilever-house/author-twin-cantilever-house.py` and `🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/corner-football-house/🔣️.json`, `…/twin-cantilever-house/🔣️.json`, `🗂️catalog/🔣️.json` (two manifest rows, through `publish.ts`)
- House ticket: status lines in `requests.md`, `reports/corner-football-house.md`, `reports/twin-cantilever-house.md`
- This ticket: `🧰️fable-corner-twin/crop.ts` (window cut in the SVG viewBox, raster at most 2000 px), `views.ts`, `corner-crops.sh`, `📝️fable-corner-twin.md`

## Note for the coordinator

- While this lane published (19:14), another lane was writing style renditions into `🗂️catalog/🏠️houses/corner-football-house/🎭️styles/` (`aquarell` 18:47, `futuristic` 19:04, `goofy` 19:15). They were not touched here. If they were derived from the catalog file before 19:14 they still show the coping over the glass plate and need to be re-derived from the published file; the manifest row's `styles` list is the one `publish.ts` read at 19:14.
