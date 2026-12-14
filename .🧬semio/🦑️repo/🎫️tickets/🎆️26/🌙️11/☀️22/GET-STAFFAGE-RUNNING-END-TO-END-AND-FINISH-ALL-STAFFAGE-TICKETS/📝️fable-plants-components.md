# 📝️ Lane fable-plants-components: Plants and Components E-1 (2026-12-13)

T is this ticket folder, S is `🎓️teaching/🏛️architecture/🧍️staffage`, L is `T/🧰️fable-plants-components`.

## Result

- 14 plants and the sectional garage door are landed in the live catalog (15 files), each byte-equal to its copy in `L/landing/`, and still there after the replica fix.
- Every one of the 15 changed assets, plus the unchanged `panel-radiator` and `spiral-stair`, is `✓` in the check CLI on the live tree (`--asset <id> --volumes`).
- `panel-radiator` and `spiral-stair` needed no change: the E-1 numbers (0.468, 0.687, 0.732) are stale. On the live files they pass the gate in every pose at every authored scale (radiator min IoU 0.977, stair min IoU 0.982).
- `rowan` went from 30.5 MB to 8.6 MB and `tulip-tree` from 25.8 MB to 8.4 MB (vegetation median 5.1 MB, 90th percentile 15.3 MB), silhouettes kept.

## Plants

What I found: the plant ticket (`STAFFAGE-PLANT-COLLECTION-WAVE/📝️volume-cure-final.md`, 12-12) had already cured, proven and landed all 14 plants (the 12 open ones plus compact typified `rowan` and `tulip-tree`); the replication wave of 10:47 set the catalog back to HEAD. The proven files survived in that ticket's `🗑️generated/volume-cure/landed/`. I did not re-model them; I took those files, corrected decision texts by hand, proved them again and landed them.

Text corrections (`L/texts.py`, only the `omitted` decisions, en and de; the script asserts nothing else changes): the English twig and shoot clause for `common-ash` 1:100/200/500, `horse-chestnut` 1:500, `european-beech` 1:500; the empty clause "0 crown masses …" removed; "1 crown masses that rise … their" corrected to the singular in both languages. Eight files changed text (beech, chestnut, ash, norway-maple, sycamore-maple, larch, spruce, black-alder); six are byte-identical to the plant ticket's proven file (field-maple, hawthorn, stone-pine, olive-tree, rowan, tulip-tree).

Proof per plant (`L/prove-plant.sh`, on the landing file, which is the live file byte for byte):

| Step | Command | Result for all 14 |
|---|---|---|
| Measure | `L/measure.ts --default-pose <file>` | 4 of 4 scales PASS, lowest IoU of any view 0.989 |
| Check CLI | `S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts --file <file>` | `✓` |
| Guard | plant ticket `guard.ts <file>` | `GUARD <plant>: ✓` (silhouette 0 failing rows, three-views 0 findings) |
| Whole asset | `r3-validate.ts --file <file> --volumes` | `VALID …: schema 0, validateAsset 0, checkVolumes 0` |
| Live check | check CLI `--catalog <live catalog> --asset <id> --volumes` | `✓` |

Four-scale sheets were rendered for all 14 (`draw.ts` and `sheet.py`). I looked at three of them, olive-tree, rowan and tulip-tree: typified crowns, plausible species silhouettes at 1:50 to 1:500. The other eleven sheets I did not look at; their drawings are the plant ticket's, unchanged by me.

### Not done: non-default poses of the plants

The measure passes in the default pose only. In wind, snow and fruit poses the plants miss the Hausdorff bound (olive-tree: 9 of 16 pose rows fail, worst front view in `storm` 0.44 m at 1:50, IoU stays at or above 0.954). Cause: the crown masses are rigid solids that rotate with their bones, while the path-drawn crown outlines cannot follow the foreshortening; in `storm` small gaps open between masses inside a filled crown.

This is the state of the whole path-drawn vegetation, not of these 14: `apple-tree` and `scots-pine`, both accepted, fail the same way (apple-tree 9 of 16 rows, scots-pine front IoU down to 0.863). The catalog guard (`S/🧪️tests/🧊️catalog-silhouette`) gates the default pose for every asset and every pose only for the four assets drawn with `body` shapes (agave, date-palm, hosta-clump, bamboo-clump). Making the plants exact in every pose means re-authoring their crowns as `body` shapes, the method of ticket `EXACT-STAFFAGE-DRAWINGS-IN-EVERY-POSE`, for all 67 vegetation assets. I did not start that; it is a category-wide decision for the coordinator.

## Sectional garage door

Before: closed and closed-wind passed, 1:50 and 1:500 passed in every pose; six pose rows failed at 1:100 and 1:200 (half-open and open), and the 1:200 closed plan sat at 0.920. The drawings of 1:100 and 1:200 left out parts the body has and the open leaf no longer hides.

Changes (`L/garage-door.ts`, handcrafted, refuses a file that already carries them):

- 1:100 and 1:200, all three views: jamb, flag and bearing brackets and the ceiling feet of hangers and brace added, taken from the 1:50 drawing.
- 1:100 front: the track drawn as its real 30 mm bar instead of 38 mm.
- 1:200 front: panel bars get the finger-guard nose the section and plan already have, which closes the slit on the curve in half-open.
- 1:200 plan: the anchor-bracket stroke removed (that scale has no such solid).
- Plans of 1:50, 1:100, 1:200: the wall angles (flag bracket, bearing plate, anchor bracket) are closed filled outlines of their 2.5 mm sheet instead of open strokes.
- 1:100 brackets carry a 0.18 mm line. Without it the strip of a bracket beside the track is narrower than the printable 0.2 mm and the check CLI marks 1:100 unsuitable; that is why the earlier author had omitted them.
- Decisions `retained` and `omitted` of 1:100 and 1:200 rewritten in en and de.

No solid changed; only drawings and texts.

Proof (`L/component.sh final <landing file>`, then the live check):

- Measure, every non-key pose at every scale: 16 of 16 PASS. Lowest IoU 0.925 (1:500 open front), at 1:100 and 1:200 lowest 0.965; Hausdorff within two features everywhere.
- Check CLI `--file … --volumes`: `✓`, 1:100 suitable (min feature 0.206 mm).
- Guard: `GUARD sectional-garage-door: ✓`.
- Live check CLI `--asset sectional-garage-door --volumes`: `✓`.
- Rendered with the export CLI (`L/render.sh`): closed, half-open, open at 1:100 and 1:200, three views, en and de (36 drawings). I looked at four of them (1:100 open section and front in en, 1:100 open plan in de, 1:200 half-open front in en): brackets, feet and closed joints show, German title "Sektionaltor" and decimal comma are right.

## Files changed in the catalog

All under `S/🗂️catalog`; before and after digests are in `L/landing/📜️manifest.tsv` (written before landing; the before version of every file is the git HEAD blob, for olive-tree too, whose row shows the already landed file).

| File | Before (sha-256 prefix, bytes) | After |
|---|---|---|
| `🌳️vegetation/black-alder/🔣️.json` | `56998c488270de49` 16829226 | `80d8ea8531043506` 8754783 |
| `🌳️vegetation/common-ash/🔣️.json` | `48c268449b841214` 9294354 | `b0cea2c363b39ebe` 8438265 |
| `🌳️vegetation/european-beech/🔣️.json` | `ad0bb391069b7471` 10205701 | `e91f9118e83bfec3` 11607734 |
| `🌳️vegetation/european-larch/🔣️.json` | `d3a644eeb64b4fca` 3856771 | `c8792e3eee9217cf` 4670840 |
| `🌳️vegetation/field-maple/🔣️.json` | `f3e80b634627aff8` 8830833 | `4ddf1000b843ae76` 6475226 |
| `🌳️vegetation/hawthorn/🔣️.json` | `371723d5553ace48` 12606373 | `510693449050369a` 8581059 |
| `🌳️vegetation/horse-chestnut/🔣️.json` | `e67c2e19e245dab8` 9850626 | `a2c48d682e5a2312` 10442527 |
| `🌳️vegetation/norway-maple/🔣️.json` | `8466abbbe2b23e54` 12012577 | `055c6a99036315b8` 7997771 |
| `🌳️vegetation/norway-spruce/🔣️.json` | `5910d2ef6a4a5c2f` 5720828 | `8ab8c6c293ebba56` 5377284 |
| `🌳️vegetation/olive-tree/🔣️.json` | `f671c0d43799a064` 2699087 | `f671c0d43799a064` 2699087 |
| `🌳️vegetation/rowan/🔣️.json` | `b1e629a6c0195397` 30494786 | `2a0f6ff51f8dc82a` 8583977 |
| `🌳️vegetation/stone-pine/🔣️.json` | `983dee558ddd2ce3` 5099439 | `64de6041711dfbee` 4224204 |
| `🌳️vegetation/sycamore-maple/🔣️.json` | `f7fdd6d891164d0a` 12092476 | `e2daf9de8c5583a5` 8859800 |
| `🌳️vegetation/tulip-tree/🔣️.json` | `d1175bd7266f633b` 25776747 | `5dc9852cb7e47243` 8396841 |
| `🧱️components/sectional-garage-door/🔣️.json` | `548106c8efca8d9d` 1326832 | `fca949d8fa2ee3ff` 1355535 |

## Kept scripts (L)

`texts.py`, `garage-door.ts`, `measure.ts`, `worst.ts`, `worst.sh`, `zoom.sh`, `diag.sh`, `shapes.py`, `prove-plant.sh`, `component.sh`, `stage.sh`, `stage-check.sh`, `render.sh`, `manifest.sh`, `land.sh`, and the landing copies `landing/🌳️vegetation/<plant>/🔣️.json` (14), `landing/🧱️components/sectional-garage-door/🔣️.json`, `landing/📜️manifest.tsv`.

## Notes

- The brief on disk has no "Replica set-back" section; I followed the coordinator's two messages (landing folder first, then land live after the fix).
- olive-tree was already live before the fix: an early run of my first proof script copied candidates into the catalog and that one copy survived. hawthorn and european-larch were set back at the time and landed properly now.
- While stopping my own reference measure I ran `pkill -f 'components-iou/measure.ts'`. If another lane was running that ENGINE-ticket script at about 18:36, its run was killed by me and needs a restart.
- The `semio` MCP server did not connect in this session; the `repo` MCP worked.
- Claims on the 17 files are released (15 as fixed, radiator and stair as released without change).

The tool outputs under `T/🗑️generated/fable-plants-components` are deleted; every result above is reproducible with the scripts in L.
