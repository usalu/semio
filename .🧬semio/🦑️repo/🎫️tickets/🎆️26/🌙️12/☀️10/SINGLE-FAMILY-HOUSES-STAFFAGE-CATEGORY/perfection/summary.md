# 🏛️ Third Pass: Result (2026-12-24)

All eight single-family houses were redesigned, proved and published, and their display was rebuilt. Reports per house: `<slug>.md` beside this file; the binding brief: `third-pass.md`; open wishes for tools: `requests.md`.

| House | What changed most |
|---|---|
| street-court-house | façades on one module, fourth bedroom and family room for a filler room, light court stair, open net; graphic reference of the set |
| twin-cantilever-house | one stair core with glazed stair house, continuous garden front, orange railing, deck, pool and swing in relation |
| corner-football-house | parents' wing, three equal children's rooms, double-height dining window to the garden |
| slope-cantilever-house | red pipe as one arc on a bolted foot, contour path and garden steps, guard where the lawn meets the roof |
| courtyard-pool-house | day and night wing round the pool court, hall no longer a passage, mass corrected (7410 t to 1156 t) |
| garden-veranda-house | larch deck with steps, one yellow pipe arc that becomes the handrail of the roof terrace |
| stacked-box-house | one stair core through four turned boxes, rooms in the frame of their box, guards at two open drops |
| hillside-badminton-house | terraced cantilevers, closed hill, open net tunnel, garden stair with landings |

## Display

- `Material.colour` and `opacity`: solid drawings, 3D view, GLB, FBX and JSON paint them; dark poché; no lines inside one surface; no symbolic ground where ground is modelled.
- 3D view: glass, sun shadows, camera on the building (`presentation.viewAzimuthDeg` where the automatic side is not the best).
- Site: grouped drawing set with previous and next, room schedule, stills on cards, stand-in drawing while a model loads, phone list with pictures. The dev server had not loaded any asset (`revision` undefined): fixed, regression test added.

## Rules that now hold for every house

- `house-layout-required` and `house-material-colour` are always on.
- `house-model-*` (openings, walls, floors, ceilings, stairs, guards, supports, drawings) judge the 3D body against the layout; the test `🏠️house-model` runs them over the published houses.

## Round after the first close (2026-12-24, 03:30 to 05:00)

- `house-model-guard` now also sees roofs and wall tops that can be reached from sloping ground. It found three true faults, all fixed and published: both forecourt walls of hillside-badminton-house, the stair landing of courtyard-pool-house (gap 60 mm).
- Room labels cleared at 1:50 and 1:100 in five houses (`audit-labels.md`: 0 overlaps); toilet and pool terrace of corner-football-house; `audit-agreement.md`: stairs, drawing sets, titles and masses right.
- Seven house suites pass at level long over the published files, parity 36 of 36.

## Remains

- The recolouring of the retro lawn and water was made with Sonnet 5.6; all styles are drawn with Fable 5.2 (hillside-badminton-house redrawn on 25 December).
- 2D drawings have no sun shadows: shapes carry no depth.
- Per house, small items stand at the end of its report.
- Repo tool: see `handoff.md`.
