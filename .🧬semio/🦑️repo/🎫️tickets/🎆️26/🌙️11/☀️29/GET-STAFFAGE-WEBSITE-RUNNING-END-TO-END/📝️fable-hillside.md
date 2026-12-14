# 📝️ Lane fable-hillside: hillside-badminton-house script drift, HG-6, HG-7, ruling 13

Lane taken over on 2026-12-12 after the first agent was cut off while its final proof was queued. The first agent had finished the edits and the renders; this pass re-verified from the files on disk, removed the cantilever exemption, published and wrote this report. House ticket (H): `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY`. Staffage (S): `🎓️teaching/🏛️architecture/🧍️staffage`. Details of the modelling: `H/reports/hillside-badminton-house.md`, section "Script realignment, HG-6, HG-7, ruling 13".

## What changed

**SCRIPT-DRIFT.** `H/assets/hillside-badminton-house/author-hillside-badminton-house.py` was replaced by the true fork side (recovered from the replica store) and `areas.json` got the published `interior` area. Proof of the realignment (`T/🗑️generated/fable-hillside/realign-diff.txt`, made before HG-6): the regenerated document differed from the published file in exactly 20 leaves, all HG-7 (two room texts in en and de with their label x at 1:50 and 1:100, two legend entries at 1:200). Storey names, label geometry, the ten 1:500 drawings, the German audit pass and the provenance notes are reproduced.

**HG-7.** Room 0.05 is "Bathroom / Bad", room 2.08 is "Hobby room / Hobbyraum": room texts in the 1:50 and 1:100 ground and second floor plans, legend entries "0.05 …" and "2.08 …" at 1:200, en and de.

**HG-6.** The strokes were not mullions: the elevation drew whatever stood behind a pane through it (ends of cross partitions, a door jamb, the stair flight), and three windows sat on a wall split. Fix in the author script: the 0.5 m windows stand on a 1.5 m grid and leave out every position within 0.1 m of something abutting the wall inside; a pierced wall hides what lies behind it except its own glazing. Window counts east 13 / 6 / 1, west 11 / 7 / 1 (top / upper / ground), the same at all four scales, so the 1:500 elevations and section A-A changed with them. `T/🧰️fable-hillside/window-strokes.py`: foreign vertical edges inside a pane, published 1:100 east elevation 36, now 0 in both side elevations at every scale.

**Ruling 13 (request 7).** The plane of section A-A stays at x = 3.5 m (through the stair). At 1:200 and 1:500 the storey slabs `ground-slab`, `upper-slab`, `top-slab` are structure members of their cantilever bone, so the plane runs through a cantilever member. `T/🧰️fable-hillside/cantilever-probe.ts`: published file `through: false` (members: the three east walls), candidate `through: true` (members: three slabs and three east walls). With the house fixed, the exemption is gone in this pass: `SECTION_CANTILEVER_DEFERRED` removed from `S/🔨️modules/🗂️catalog/🏠️house/🟦️.ts` (the rule is enforced for every house), and its mirror removed from `S/🧪️tests/🏠️house-drawing-set/🟦️.ts`, `🐍️.py` and `🥒️.feature` (every house must pass; no rule or tolerance was loosened).

## Evidence (this pass, 2026-12-12 evening)

The author script with `areas.json` reproduces the candidate byte for byte (run in a scratch copy): sha1 `102481ea2e7d9a6882387e97113a61e22e2d89b0`.

Full proof, `repo capacity run --memory=2000 -- bun r3-validate.ts --file H/assets/hillside-badminton-house/🔣️.json --volumes` (admitted 19:36, done 19:45):

```
VALID file/hillside-badminton-house (file as it is): schema 0, validateAsset 0, checkVolumes 0
```

Check CLI, `repo capacity run --memory=1500 -- bun S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts --file …`:

```
✓ hillside-badminton-house (1/1)
  1:500 authored, suitable under office-laser: min stroke 0.100 mm, min gap – mm, min feature 0.210 mm
  1:200 authored, suitable under office-laser: min stroke 0.100 mm, min gap – mm, min feature 0.320 mm
  1:100 authored, suitable under office-laser: min stroke 0.100 mm, min gap – mm, min feature 0.330 mm
  1:50 authored, suitable under office-laser: min stroke 0.130 mm, min gap – mm, min feature 0.380 mm
```

All 46 drawings suitable (smallest feature 0.210 mm).

Publish, `repo capacity run --memory=1500 -- bun H/publish.ts hillside-badminton-house` (20:12):

```
published hillside-badminton-house: …/🧍️staffage/🗂️catalog/🏠️houses/hillside-badminton-house/🔣️.json
manifest row replaced; collection single-family-houses has 8 assets; powerW 3600
```

Catalog file and candidate are identical (sha1 `102481ea…`). After the publication `cantilever-probe.ts` gives `through: true` for a section of each of the eight catalog houses.

Renders: the pixel comparison of the candidate with the published file (`T/🧰️fable-hillside/prove.sh compare`, 3800 × 2800 px per drawing, en and de, all four scales, made from the final candidate) differs only in the drawings the changes touch: ground and second floor plan (one label each; legend at 1:200), the three sections (windows in view), east and west elevation at every scale, a few pixels in the 1:500 south elevation; cellar, first floor, roof and site plans and the north elevation are identical. Read in this pass: 1:100 east elevation en, published and candidate (strokes in windows 7 and 12 of the upper row and 3 and 6 of the lower row are gone, every pane is empty); 1:50 west elevation de (clean); 1:500 east elevation de (13 / 6 / 1 squares, clean); 1:100 section A-A de (stair, storey markers "1. Obergeschoss", "2. Obergeschoss", windows in view, clean); 1:100 ground floor plan de ("Bad" 11.7 m²); 1:200 second floor plan en (legend "2.08 Hobby room").

Tests: see "Tests" below.

## Tests

`repo --language=en test-file -- S/🧪️tests/{🏠️house-drawings,🏠️house-building,🏠️house-drawing-set,✂️section-views,🧬️schema-twin,🧬️schema-conformance}/🥒️.feature` (20:13 to 20:20, after both publications and after the removal of the cantilever exemption; every scenario runs in TypeScript and in the Python oracle, `parity` counts the scenarios on which both agree):

```
[test] level=quick cases=1 executed=18 passed=18 failed=0 errored=0 parity=9/9     🏠️house-drawings (shapely; turned-cut, turned-marker, turned-cut-rule among them)
[test] level=quick cases=1 executed=10 passed=10 failed=0 errored=0 parity=5/5     🏠️house-building
[test] level=quick cases=1 executed=8 passed=8 failed=0 errored=0 parity=4/4       🏠️house-drawing-set (numpy; cantilever rule, all eight houses pass)
[test] level=quick cases=1 executed=24 passed=24 failed=0 errored=0 parity=12/12   ✂️section-views
[test] level=quick cases=1 executed=6 passed=6 failed=0 errored=0 parity=3/3       🧬️schema-twin
[test] level=quick cases=1 executed=12 passed=12 failed=0 errored=0 parity=6/6     🧬️schema-conformance
test-file: 6 passed, 0 failed, 0 SKIPPED (not passed), 0 not run, 275.5 s
The 339 files this command used are unchanged on the live tree: the result holds for it.
```

The fleet had no idle machine (`--remote-only`: `no-idle-machine`), so the run was local under the gate of `repo test-file`.

Typecheck: **not run, with the coordinator.** `repo typecheck --no-importers` asks the gate for 4096 MB and did not start in 24 minutes; it was cancelled on the coordinator's request, and the coordinator runs one typecheck for the whole library. Source files of this lane to cover: `S/🔨️modules/🗂️catalog/🏠️house/🟦️.ts` (exemption and the unused `Slug` import removed), `S/🧪️tests/🏠️house-drawing-set/🟦️.ts`.

## Files changed by the lane

- `H/assets/hillside-badminton-house/`: `author-hillside-badminton-house.py`, `areas.json`, `areas-hillside-badminton-house.py`, `🔣️.json` (candidate).
- `S/🗂️catalog/🏠️houses/hillside-badminton-house/🔣️.json` and the row of the house in `S/🗂️catalog/🔣️.json` (publish).
- `S/🔨️modules/🗂️catalog/🏠️house/🟦️.ts`, `S/🧪️tests/🏠️house-drawing-set/🟦️.ts`, `🐍️.py`, `🥒️.feature` (exemption removed).
- `H/requests.md` (status lines SCRIPT-DRIFT, HG-6, HG-7, ruling 13), `H/reports/hillside-badminton-house.md`.
- `T/🧰️fable-hillside/` (`prove.sh`, `render.sh`, `render-file.ts`, `compare.ts`, `jsondiff.py`, `window-strokes.py`, `cantilever-probe.ts`), this report.

## Left

- The ground floor now has two rooms named "Bathroom / Bad" (0.05, 11.7 m², the former sauna, and the bathroom of 9.7 m² beside it). The name follows the HG-7 ruling; a distinct listed word would read better.
