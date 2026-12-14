# 📝️ Lane fable-courtyard-slope: HG-2, HG-3, HG-5 (2026-12-12)

Houses: courtyard-pool-house (HG-2, HG-3, HG-5) and slope-cantilever-house (HG-5). H is the house ticket `🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY`, G is `🗑️generated/fable-courtyard-slope` in this ticket. The lane was interrupted once (session limit, then a reboot); the second run re-checked every result against the files on disk.

## What changed

- HG-2 courtyard: front opening of `wall-cantilever-tip` and the loggia glazing widened from 4.7 to 4.9 m at all four scales with the plan and elevation shapes. Glass share 60.7 % (was 58.2 %, ruling 11 asks 60 %).
- HG-3 courtyard: fixed bone `loggia-track` (child of `east-cantilever`, turned across the cantilever) and prismatic bone `loggia-slider` (-2.3..0 m, length 0); the solid `glass-loggia-sliding` sits on it at all four scales; pose `glazing-open` and clip `doors-open` move it by dx -2.3; descriptions en/de name the loggia leaf. Fix on the way: the court columns moved 5 cm to clear a volume collision.
- HG-5 both houses: the 1:500 bodies carry the tiny-window glass solids; the 1:500 west and east elevations and section A-A show the squares, en and de.

## Changed geometry of the second pass (for the style lanes)

courtyard-pool-house, 2D only (`author-courtyard-pool-house.py`: `tiny_panes`, `pierced`, `blind`, `painted`, used in `views_of` and `Sheet.project`):

- Nothing outside `representations` changed: no solid, bone, pose, clip, mass or thermal value.
- In `geometry.elevation` and the drawings `section-a`, `section-d`, `elevation-west`, `elevation-east` at 1:50, 1:100, 1:200, 1:500 (`section-d` does not exist at 1:500) the wall shapes `wall-west`, `wall-east`, `wall-east-leg-court`, `wall-cantilever-court`, `wall-cantilever-east` (in sections also their `-core` and `-cheek` leaves) no longer have holes for the tiny windows, and the paint order (`z`) changed: the `glass-tiny-window-*` and `frame-tiny-window-*` shapes come right after the nearest leaf of their wall. Shape ids and counts are the same. `geometry.front`, `geometry.plan` and all other drawings are byte-equal in content.
- Why: the strokes were real sightlines, not hidden lines. Glass is not filled in line views, so through the hole of the west window at x 7.0 to 7.4, y 2.4 to 2.8 one saw through the court glazing of `wall-west-leg-court` (6.7 to 9.7) and `wall-east-leg-court` (7.0 to 10.0) and east tiny window 2 to the balcony stair and rail outside the east wall (the diagonal); the windows at x 8.2 and 9.4 showed the leaf edges of the court glazing (8.15, 8.25, 8.45, 8.55, 9.7) and veranda columns 1 to 4. A wall with tiny windows now hides what is behind it when seen face on, as HG-6 does for the hillside house. Things in front of the wall (the roof stair in the east elevation, cut parts in sections) still cover the windows.

slope-cantilever-house, 3D and 2D (`model.py`: `tiny_centres(0, TINY_N - 1)` instead of `TINY_N - 3`):

- Each bridge wall has 14 openings; openings 13 and 14 lie in the outdoor loggia and were holes without a pane, so 3D had 12 panes and the elevations 14 squares per wall. Now all 14 carry a pane: new solids `tiny-window-west-13`, `-14`, `tiny-window-east-13`, `-14` on bone `cantilever`, at every scale.
- Per scale: body solids 120 to 124 (1:50), 99 to 103, 80 to 84, 65 to 69 (1:500); +4 thermal entries; +4 shapes in the standard views, the elevations and the plan, +2 in section A-A. 28 panes, 14 per wall, at all four scales (read back from the catalog file).
- Numbers: cantilever bone mass 141818.1 to 141852.7 kg (comX 4.9754 to 4.9763), `dimensions.massKg` 595641.3 to 595675.9, thermal glazing area 91.74 to 93.33 m².

## Evidence (second pass, one job `🧰️fable-courtyard-slope/finish.sh` under `repo capacity run --memory=1500`, logs in G)

| Step | courtyard-pool-house | slope-cantilever-house |
| --- | --- | --- |
| Candidate from author script | `🔣️.json` 18:00:06, same second as the script | `🔣️.json` 18:01:36, same second as `model.py` |
| Full proof (`r3-validate.ts --file … --volumes`) | 18:09 `VALID file/courtyard-pool-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`, exit 0 | 18:19 `VALID file/slope-cantilever-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`, exit 0 |
| Check CLI (`🩺️check/🟦️.ts --file …`) | 18:15 `✓ courtyard-pool-house (1/1)`, 41 drawings suitable, exit 0 | 18:24 `✓ slope-cantilever-house (1/1)`, 42 drawings suitable, exit 0 |
| `H/publish.ts <slug>` | 18:24 published, manifest row replaced, exit 0 | 18:24 published, manifest row replaced, exit 0 |
| Catalog file against candidate (`cmp`) | identical | identical |
| Renders | 18:24 to 18:36, exit 0 | 18:24 to 18:36, exit 0 |

Also: `pane-strokes-courtyard-pool-house.py` 957 findings before, `total 0` after; `glass-share-courtyard-pool-house.py` still 60.7 % at all four scales; the first pass results (same proof, check and publish lines, 05:32 to 10:58) are replaced by these.

## Renders opened (second pass)

- courtyard, `H/assets/courtyard-pool-house/🗑️generated/2d/`: grids of section A-A, section D-D, west and east elevation at 1:50 en and de, 1:100 en, 1:200 en and de; grid of plan, south and north elevation, section C-C at 1:100 en; 1:500 west elevation de, section A-A de, east elevation en; 1:500 standard views in the open pose. Before the change also the 1:50 plan grids en and de and the 1:100 and 1:200 grids of the first pass. All tiny windows are clean squares at every scale; lettering en and de is right (decimal comma in de).
- slope, `H/assets/slope-cantilever-house/🗑️generated/`: grid of west elevation, east elevation, section A-A, upper floor plan at 1:100 en and 1:50 de; 1:500 west elevation de; 1:500 standard views. 14 squares per bridge wall in both elevations and the side view.
- HG-3 seen in the first pass: `🧰️fable-courtyard-slope/pose-diff.ts` compares the 1:100 standard views closed against `glazing-open`: only the loggia glazing differs in the front view (387 px).

## Observations, not changed

- Courtyard east elevation: the stair to the roof and its rail run in front of four tiny windows; they stand outside the wall, so this is right.
- Section A-A of both houses shows fewer squares than the elevation where cut or nearer parts cover them.
- HG-3 asked for `dz` -2.3; the track bone is turned by `abductionDeg` 90, so the joint axis is the frame z and the pose value is `dx` -2.3 on that bone.

## Files

- `H/assets/courtyard-pool-house/author-courtyard-pool-house.py`, `glass-share-courtyard-pool-house.py` (new), `pane-strokes-courtyard-pool-house.py` (new), `🔣️.json`
- `H/assets/slope-cantilever-house/author-slope-cantilever-house.py`, `model.py`, `🔣️.json`
- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/courtyard-pool-house/🔣️.json`, `…/slope-cantilever-house/🔣️.json`, `🗂️catalog/🔣️.json` (two manifest rows)
- `H/requests.md` (status lines HG-2, HG-3, HG-5), `H/reports/courtyard-pool-house.md`, `H/reports/slope-cantilever-house.md` (status sections)
- This ticket: `📝️fable-courtyard-slope.md`, `🧰️fable-courtyard-slope/finish.sh`, `pose-diff.ts`

## Left

- Nothing open for HG-2, HG-3, HG-5. The logs in G (`proof-*.log`, `check-*.log`, `publish-*.log`, `render.log`, `finish.log`, `capacity.log`) are kept as evidence; delete G with the ticket.
