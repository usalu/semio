# Model audit: courtyard-pool-house

House JSON: `🔣️.json` mtime 21:03:39 (rewritten after the 20:59 publish; this is the version audited). Renders: `T/🗑️generated/r3-sheet/file/courtyard-pool-house.*` (T = `.../☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE`), made by `P/🗑️generated/audit/render-courtyard.sh`.

## Findings

| # | location | what is wrong | evidence | severity |
|---|---|---|---|---|
| 1 | Roof balcony guard, east edge (x 13.0 to 20.2, z 11.1) | Guard glass floats 0.28 m above the deck. Open gap at deck level on a drop of about 4.2 m. No bottom member. | `rail-glass-1` … `rail-glass-20` bottom y = 4.8477 − 0.7355/2 = 4.480. `balcony-deck` top = 4.175 + 0.025 = 4.200. `balcony-threshold` top 4.200. No body solid between y 4.20 and 4.48 at x 13 to 14.4, z 11.1. | high (measured in JSON; not separately resolved in the 28° images) |
| 2 | Roof balcony stair foot, lawn at (5.9 to 8.5, 11.25 to 12.25) | The lower flight starts 0.87 m above the lawn on a 0.3 m footing block, with no step from grade. Reads as a flight from nowhere. | `balcony-stair-lower` profile y 0.87 to 2.45; `balcony-stair-footing` x 5.94 to 6.24, y 0 to 0.87; `balcony-stair-base-1` at y 0.88. Lawn top = 0.0 (`terrain-lawn`). | medium |
| 3 | Court-side wall, west elevation (turn 180, turn 135) | Small-window row: five windows, a gap, then two at the same height and axis. Rhythm breaks without an axis reason. | Turn 180 image, row at sill height under the balcony. | low |
| 4 | Roof balcony guard, north and south sides | Glass and posts drawn as dark solid at 1:200 and 1:500; generalised, acceptable. | 1:200 and 1:500 turn 45 images. | low |

## Checked and fine

- Column bases: 10 bases at y 0.88 on the veranda deck (0.88 above lawn), canopy columns stand on them.
- Cellar stair: 17 risers × 0.1765 = 3.00 m (level difference 3.00 m), going 0.28, 2R+G = 0.633; outline 4.48 × 1.0 matches 16 treads.
- Balcony stair landings `balcony-stair-landing` (top 2.62) and `balcony-stair-head` (top 4.20) level with the deck.
- Cantilever: `cantilever-floor-slab` and `cantilever-roof-slab` 4.0 m, carried by `wall-cantilever-tip` and the court wall.
- Entrance canopy, pool coping and pool steps: no float or intersection seen in any view.
- Parapet (4.15 to 4.45) with coping to 4.48; roof gravel to 4.15.

## Views opened

1:50 three-quarter, turn 0, 45, 90, 135, 180, 225, 270, 315 at tilt 28; turn 45 at tilt 70 and −20 (from below); turn 45 cut (near half removed); turn 45 at 1:100, 1:200, 1:500.

## Styles: not judged

- `r3-sheet` could not render the style files. They use `rendition` format (`volumes` at `rendition.volumes`, not `asset.volumes`); the renderer aborts with `asset.volumes[...]` undefined. No bridge was built, so no style was viewed. Read-only: no source file changed.
- File times (judged from JSON only): aquarell 2026-12-20 14:04, older than the 20:59 publish (stale). goofy 21:03, futuristic 21:03, retro 21:05, manga 21:06, all after the publish, so content unknown.
- Body solid counts at 1:50: goofy 105, aquarell 109, manga 207, futuristic 136, retro 166 (house: 332).
