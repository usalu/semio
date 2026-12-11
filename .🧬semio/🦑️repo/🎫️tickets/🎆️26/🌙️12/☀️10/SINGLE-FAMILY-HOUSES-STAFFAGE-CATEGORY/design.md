# Design — Single-Family Houses Category

Normative decisions of the coordinator for the new staffage category `houses`. Framework and authors build against this file in parallel; a change is made here first.

## Category

| field | value |
|---|---|
| `CategoryId` | `houses` (appended to `CATEGORIES` in `🧬️schema/🟦️.ts` and the `CategoryId` enum of `🧬️schema/🔣️.json`) |
| manifest category | `{ "id": "houses", "emoji": "🏠️", "folder": "🏠️houses", "title": { "en": "Single-Family Houses", "de": "Einfamilienhäuser" }, "description": { "en": "Modern asymmetric single-family houses with long cantilevers, curved colourful pipes as columns and railings, flat roofs, pools, verandas and rooftop courts, each on its modelled terrain with floor plans, sections and elevations.", "de": "Moderne asymmetrische Einfamilienhäuser mit weiten Auskragungen, geschwungenen farbigen Rohren als Stützen und Geländer, Flachdächern, Pools, Veranden und Sportfeldern auf dem Dach, jeweils auf modelliertem Gelände mit Grundrissen, Schnitten und Ansichten." } }` |
| catalog folder | `🗂️catalog/🏠️houses/<slug>/🔣️.json` |
| collection | `single-family-houses` (written by `publish.ts` of this ticket) |
| required tag | `house` |

## Building block (`asset.building`, required exactly for category `houses`, forbidden elsewhere)

```json
"building": {
  "site": { "terrain": "slope" | "plain", "access": "street" | "garden", "slopePercent": 0, "terrainSolids": ["terrain-..."] },
  "storeys": [
    { "id": "cellar", "title": { "en": "Cellar", "de": "Keller" }, "floorLevelM": -2.8, "heightM": 2.6, "belowGrade": true },
    { "id": "ground-floor", "title": { "en": "Ground floor", "de": "Erdgeschoss" }, "floorLevelM": 0.15, "heightM": 3.0, "belowGrade": false }
  ],
  "cantilevers": [
    { "id": "east-cantilever", "storey": "upper-floor", "spanM": 8.5, "structure": "bridge-wall" | "pipe-supported" | "slab", "roof": "balcony" | "plain" | "court" }
  ],
  "pipes": [ { "id": "red-pipe", "role": "column" | "railing" | "column-and-railing" | "court-fence", "colour": { "en": "signal red", "de": "Signalrot" }, "ral": "RAL 3020", "outerDiameterM": 0.168 } ],
  "features": ["cellar", "pool", "veranda", "swing", "loggia", "roof-balcony", "rooftop-court"],
  "court": { "sport": "basketball" | "football" | "badminton" | "volleyball" | "tennis" | "padel", "lengthM": 15, "widthM": 8, "fenceHeightM": 4 },
  "grossFloorAreaM2": 210
}
```

Rules (validator `🔨️modules/🗂️catalog` plus the house validator, codes with `{ en, de }` messages):

- `house-storeys`: 1 to 3 storeys with `belowGrade: false`; at most one `belowGrade` storey (the cellar); storeys ordered by `floorLevelM`, not overlapping.
- `house-cantilever-span`: every `spanM` in (0, 10].
- `house-roof-flat`: every roof solid of the body (role `body`, material of a roof) is horizontal: houses have flat roofs only (falls ≤ 2 % drawn as flat).
- `house-court`: `court` exists exactly when `features` contains `rooftop-court`; its fence is a `court-fence` pipe.
- `house-feature-unknown`, `house-storey-unknown`, `house-terrain-solid-unknown` (ids must exist in the volumes of every authored scale).
- `house-drawings`: see below.

## Architectural drawing set (`representation.drawings`)

Every authored representation of a house carries, next to the three standard views (`geometry.elevation`, `.front`, `.plan` — the side elevation, the front elevation and the roof/top view), the full drawing set of the house at that scale. The type is domain-neutral (any asset may carry drawings); only the house validator requires them.

```json
"drawings": [
  {
    "id": "ground-floor-plan",
    "kind": "floor-plan" | "roof-plan" | "site-plan" | "section" | "elevation",
    "title": { "en": "Ground floor plan", "de": "Grundriss Erdgeschoss" },
    "viewpoint": "plan" | "elevation" | "front",
    "facing": "forward" | "reverse",
    "section": { "plane": 1.15, "label": { "en": "Ground floor", "de": "Erdgeschoss" }, "retained": "far" },
    "storey": "ground-floor",
    "geometry": [ /* Shape[], same grammar and frame as geometry.<viewpoint> */ ]
  }
]
```

- `viewpoint` + `facing` give the projection. `forward` is exactly the standard view (`elevation` seen from the asset's right, `front` from ahead, `plan` from above). `reverse` is the opposite side: `elevation` seen from the left (+z), `front` seen from behind (−x); `plan` allows `forward` only. Shapes of every drawing are authored in the coordinates of the **forward** view of their viewpoint (bone-local, as in `geometry.<viewpoint>`); a `reverse` drawing contains what is visible from the opposite side and the depiction mirrors paper x. Authors therefore never mirror numbers by hand.
- `section` reuses `ViewSection` (plane, label, retained). Floor plans cut horizontally 1.0 m above the finished floor level of their `storey` (`plane = floorLevelM + 1.0`); sections cut vertically (`viewpoint` `elevation` for the longitudinal section, `front` for the cross section). Cut elements are drawn with the heavy section pen and the hatch of their material (`role` stays the shape role; a shape that is cut carries `"cut": true`), elements beyond the cut with the view pen.
- Required set per authored scale 1:50, 1:100, 1:200: one `floor-plan` per storey (cellar included), one `roof-plan`, at least two `section`s (one longitudinal `elevation` + one cross `front`, both through the cantilever and through the stair), four `elevation`s (`elevation` forward/reverse, `front` forward/reverse). At 1:500: `site-plan` (plan, with terrain contours, pool, veranda, access), one `floor-plan` per storey, one `section` through the cantilever and the four elevations (ruling 13). Missing items are `house-drawings` issues naming the missing drawing.
- Drawings show what an architect's set shows at that scale: walls with their real layers (1:50 shows the insulation layer and finishes, 1:100 the structural wall and insulation, 1:200 a solid poché), openings with sills and the opening direction of doors (quarter arcs) and windows, the stair with its run arrow and treads, sanitary and kitchen fittings, built-in furniture at 1:50/1:100, room labels with areas (`text` shapes, `{ en, de }`), levels (±0.00 at the ground-floor finished floor), dimension chains (outer and opening chains), north arrow and section markers in the plans, terrain line and the cut ground hatch in sections and elevations, pipes in their colour tone.
- The section planes must agree with the body: what a drawing marks as cut lies within 1 paper millimetre of the corresponding cut of the volume of that scale (test `🧪️tests/🏠️house-drawings`).
- Export: `sheet-*` and the CLI accept `--drawing <id>` and `--drawings all`; the archive app lists the drawings of a house in its views panel with their bilingual titles.

## Terrain

The terrain is part of the asset: solids with role `ground` (material `soil`, `gravel`, `lawn`, `paving`, `water` for the pool water) under bone `site`, as clean polygonal extrudes/lofts (no noise). World y = 0 is the finished ground level at the main entrance; a slope rises or falls along world x or z as stated by `slopePercent`. The terrain block reaches at least 4 m beyond the building (garden sites the whole plot), is cut by the cellar and pool, and shows its section faces (`sectionFaces`) where drawings cut it. Its bottom face lies at a flat datum (≥ 1 m below the lowest excavation) so the block reads as a site model.

## Rig, poses and clips (minimum)

- Bones: `site` (root, fixed), `house` (fixed on site), one bone per cantilever (fixed, for structure), `swing-seat` (revolute pendulum under a cantilever, where there is a swing), one bone per sliding glass panel that opens (prismatic), `pool-water` where there is a pool.
- Poses: `self-weight` (default), `live-load` (EN 1991-1-1 category A, 2.0 kN/m² floors, balconies 4.0 kN/m², roof court 5.0 kN/m² category C3/C4), `snow` (EN 1991-1-3, 1.0 kN/m² illustrative lowland), `wind` (EN 1991-1-4, illustrative 0.6 kN/m² peak pressure), plus `glazing-open` and `swing-out` where they exist.
- Clips: `sun-and-shade` (a day of sun over the house, thermal), `swing` (pendulum, where there is a swing), `doors-open` (sliding glazing opening), `load-ramp` (live load ramping on the cantilever).

## Structure

The cantilever is modelled as what it is: a storey-high **bridge wall** (wall beam / Vierendeel / truss in the side walls, hence the tiny windows in those walls) back-spanning over the supporting volume with a back-span ≥ 0.6 × span, or carried by a **curved pipe** column (CHS, S355, real section properties of EN 10210 sizes). Members along member bones with real sections; supports at foundations; masses from section × density sum to `dimensions.massKg`. Results must show the hogging moment over the support of the cantilever and the tip deflection ≤ span / 250 at service load (say so in the report with the numbers).

## Thermal

Regions: roof, each wall orientation, glazing (triple glazing, U ≈ 0.6 W/m²K), cantilever soffit (exposed underside), terrain, pool water. Emitters: none required. Power: a heat pump (electrical input ~ 2–4 kW, `electrical-input`), pool pump where there is a pool, lighting; all `authored-estimate`.

## Scales

As every staffage asset: representations and volumes at 1:50, 1:100, 1:200, 1:500, each its own handcrafted model for its smallest feature (7.5 / 15 / 30 / 75 mm). A house of 20 m is 400 mm at 1:50; the sheet tools handle it.

## Styles

The realistic style is required. The five rendition styles (goofy, aquarell, manga, futuristic, retro) are a second wave after the realistic houses are published.

## Coordinator rulings (2026-12-10, from `requests.md`)

1. **Tags**: `house-tag-missing` and `publish.ts` test `tags.some(tag => tag.id === "house")`; Tag objects stay as the schema says. Fixed in both places.
2. **`r3-2d.ts`** passes the style (`"realistic"`) first to `defaultDepictionOptions`; it works again. Own renderers of authors stay valid.
3. **Dimensions of a house are those of its site model** (house plus terrain block): the 3D bounds include the role-`ground` terrain; in the three standard views the terrain projections carry role `body` or `detail` so the 2D extents agree. Say it in `provenance.notes`.
4. **Pipes** are `loft` solids of circular sections along the smooth arc (no `sweep` kind exists); do not flag them `slender` (it drops them from the 3D silhouette).
5. **Text in drawings**: engineer B admits the `text` shape kind (`{ en, de }`) to drawing geometry in schema and validator. Until it lands, stroke lettering of language-neutral figures (numbers, areas, levels, dimensions) is the accepted workaround; switch room names to `text` once the schema accepts it.

## Coordinator rulings on drawing lettering (2026-12-10, after reports/german-drawing-audit.md)

6. Numbers follow the language: German uses the decimal comma ("2,50", "16,2 m²"), English the dot. Dimension figures are metres with two decimals at 1:50/1:100 and metres at 1:200; levels are metres with sign and two decimals ("±0,00", "+3,30", "−2,80"). No millimetre chains.
7. Room name and area are two `text` shapes (name above, area below in smaller size), never one glued string. Name and area share the room's free area; no text touches a line, hatch, door arc, section line or other text.
8. German room vocabulary, identical in every house: Eingangshalle, Wohnen, Essen, Kochen (open-plan zones keep the activity noun), Wohnzimmer, Küche, Schlafzimmer, Elternzimmer, Kinderzimmer, Gästezimmer, Arbeitszimmer, Bad, Duschbad, WC, Ankleide, Flur, Galerie, Treppe, Abstellraum, Vorratsraum, Waschküche, Technikraum, Keller, Kellerflur, Garage, Loggia, Terrasse, Veranda, Dachterrasse, Sportplatz, Elternbad, Hobbyraum.
9. Vertical and slanted dimension figures use `rotationDeg` (readable from bottom or right).
10. Every drawing carries text: plans with rooms, levels and dimensions at 1:50/1:100/1:200 (1:200 may use room numbers plus a legend on the drawing); sections and elevations at least level figures and overall heights; site plans the house name, north and levels.

## Coordinator rulings after reports/goal-coverage-audit.md (2026-12-10)

11. Every house has at least one cantilever of the goal's type: storey-high bridge side walls with a row of tiny windows (each pane ≤ 0,6 m in its larger dimension, modelled as glazing solids in the bridge wall, not only named in text) and a huge glass front (glazing ≥ 60 % of the front face) with a loggia behind a glass-plate railing (modelled glass solid). Text claims must match geometry.
12. Every house has at least one single curved colourful pipe that is structure, railing or both; pipes are non-slender `loft` solids (ruling 4) with a measurably curved axis (not straight segments only). Court fence pipes count as railings.
13. Drawing set at 1:500 adds one floor plan per storey and one section through the cantilever (schematic, walls as single poché) next to the site plan and the four elevations. Every 1:500 site plan carries house name, north arrow and levels.
14. Terrain extends at least 4 m beyond the building footprint on every side (slope houses: the modelled slope too).
15. Structural results (support moment, tip deflection) stay computed by the product's solver; authors cite them in their reports, they are not stored in the asset.