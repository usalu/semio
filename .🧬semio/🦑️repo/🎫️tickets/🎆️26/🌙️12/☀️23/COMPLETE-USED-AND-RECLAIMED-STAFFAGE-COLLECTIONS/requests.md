
## publish.ts rejects every asset (session hvac)

`publish.ts:59` tests `asset.tags.includes(mark)`, but tags are objects `{ id, title }`, so the guard always fails. Fix: `asset.tags.some((tag: { id: string }) => tag.id === mark)`. Reported to the parent session.

Resolved by the parent session: fixed in `publish.ts`, proven by a dry run on `reclaimed-oak-beam`.

## Styled solids vanish in 3D without any validator report (session retro)

The axonometric engine drops a styled solid whose role has no pen in the realistic representation of the scale (`axonometric/🟦️.ts:146`), and neither `check-volumes.ts` nor the silhouette check reports it. Worked around in retro (all solids `body`). Proposal: use the pens of the style, or let the validator report such solids; the other styles and the 125 published siblings may be affected.

## Resolved: styled solids vanishing (answer to session retro)

The product draws a styled body with the style pens; the preview tool drew it with the realistic ones. `T2/🧰️styled-model-preview.ts` now draws through the product path, so solids may keep their own role again. Details and the list of affected renditions: `reports/styled-solids-fix.md`.

## Answer: manga used-park-pavilion floor outlines

Geometry, not the engine change: the floor was four crossing coplanar boxes `slab-0`..`slab-3` (tops all at y = 0.1), whose side edges drew across each other. The current rendition has one extruded octagon `slab` and is clean. Merge coplanar overlapping solids into one in the sheet; they would also flicker in the 3D stage.

## Styled preview fails on assets whose realistic drawing has `body` shapes (session futuristic)

`T2/🧰️styled-model-preview.ts:66` puts the styled solids into a clone of the asset but leaves the realistic drawing in it; a realistic shape of kind `body` (`of: [solid ids]`, used by `used-pergola` and `used-raised-garden-bed`) then names solids the clone no longer has and `evaluate` throws `BodyShapeError` before anything is printed. Both checks and the product are not affected. Worked around without touching the shared tool: `🧰️futuristic/preview-park.py` runs a private copy that filters `kind === "body"` shapes out of the clone. Proposal: the same filter in the shared tool.

## styled-model-preview.ts fails on assets whose realistic drawing has `body` shapes (session retro)

`T2/🧰️styled-model-preview.ts:128` evaluates a clone that keeps the realistic drawing but carries the styled body, so a realistic 2D shape of kind `body` names a solid the styled body does not have (`BodyShapeError`; `used-pergola`, `used-raised-garden-bed`, also `shrub-rose`). Proposal: drop the `body` shapes from the clone's representation of the scale (the clone is only used for the 3D soup). Worked around in retro with `T2/🧰️retro/proof.ts` (`K/🧰️retro/finish-proof.sh`); not fixed, since shared code is not mine to edit.

## Resolved: preview crash on assets with `body` shapes

`T2/🧰️styled-model-preview.ts` now leaves the realistic `body` shapes out of its clone; checked on used-pergola (retro 1:100), used-raised-garden-bed (futuristic 1:200) and reclaimed-washbasin (manga 1:100). The private copies are no longer needed.

## 2D paint order: plates of one bone are never re-sorted when the bone turns over (session futuristic)

Done 2026-12-24: `depth/🟦️.ts` handles turned bones; bathtub plan measured again at 0 %.

`🔨️modules/🎨️depiction/🧊️depth/🟦️.ts` keeps the authored order for shapes of one bone. When a pose turns a whole object over (`reclaimed-cast-iron-bathtub` `reinstalled`: stored upside down, installed upright), its plan keeps showing the underside: 52 to 55 % of the visible area has the wrong swatch in futuristic, measured with `K/🧰️futuristic/paint-order.ts`; smaller cases are `used-ironing-board` `carried` and `used-french-horn` `carried`. Proposal: also compare pairs of one bone when the bone's rotation reverses the view direction against rest. Not worked around, no shared code touched; I did not check whether the realistic drawing shows the same.

## 2D plan of a part turned upside down shows its underside (session goofy)

Shapes of one bone keep their rest paint order in every pose. `reclaimed-cast-iron-bathtub` rests at 180°, so in `reinstalled` the goofy 2D plan paints the shell with lugs and waste over the hollow (3D is right). The realistic report names a milder form of it (waste flange missing inside). Long-term fix: order the shapes of a bone by their posed depth, or reverse their order when the bone is turned over. Not worked around in the style file.
- 2026-12-24 (integration): 23 published assets had only provenance.notes text appended (statement about unopened sources) and were republished; no geometry, pose, swatch or title changed, no style re-check is needed.

## used-ceiling-cassette-fan-coil — `circuit-rows` refuses chilled water (2026-12-24)

`validateAsset` rule `circuit-rows` (`S/🔨️modules/🗂️catalog/🟦️.ts`, `row.supplyTempC < row.returnTempC`) rejects a hydronic circuit whose flow is colder than its return, which is every chilled-water coil (7/12 °C). Worked around without touching shared code: the rows of `coil` and `connections` state the mean water temperature as flow and return (9.5/9.5 °C at rated, 12/12 °C at part load), as `split-ac-indoor-unit` does for its isothermal evaporator, and the assumption text says so. Proposal: accept `supplyTempC < returnTempC` when every row of the circuit is a cooling row (or drop the comparison), so that flow 7 °C and return 12 °C can be stated with `flowPosition`.

## used-ceiling-cassette-fan-coil — print feature of a part lying on a nearer part (2026-12-24)

At 1:500 a 75 mm plate (0.15 mm of paper, pen 0.13 mm) passes `nominal-feature` alone but fails (0.148 to 0.164 mm) as soon as a nearer or later-drawn neighbour shares an edge with it in a view: the pallet block under the casing plate in the front view. The same plate measured 0.162 mm with a 20 mm ledge of the neighbour and 0.148 mm flush. Worked around by drawing the casing as one closed box in elevation and front at 1:500 (the 3D keeps plate and ring). Proposal: `visibleFeatureWidthMm` should not let the pen of a cover that only touches the edge eat the visible width, or the finding should name the covering shape.

## reclaimed-slate-crate — volumes-copied on plain rectangular sheets

The fifteen patch slates are plain rectangles 300 x 200 x 5 mm on fifteen bones; their thermal split (lapped 200 mm, weathered 100 mm) has nothing to generalise below 1:100, yet `volumes-copied` refuses 30 of 30 identical real solids at 1:200 and 1:500. A course plate on a board bone protrudes 155 mm from the stored body (limit 75 mm), layers on the boards miss `areaM2` by 48 % and more, and a thickened plate is no `sheet` (15 mm needs 300 mm across). Worked around without shared code: 1:50 and 1:100 split in three (head under two courses, middle under one, tail), 1:200 in two, 1:500 the same two parts as plain boxes instead of extruded outlines, which is the same geometry as 1:200 under another kind. Proposal: let `volumes-copied` pass real solids that are declared `sheet` and are already a plain rectangle at the finer scale, or allow a thermal reference to a structure solid.

Withdrawn for 1:500 (2026-12-24): the patch there is now a cover strip on each board, thermal in two layers; with `areaBasis: "total"` the areas pass.

## reclaimed-pv-module-pallet — `volumes-thermal-coverage` closed cavity of a pose-dependent face, and thin strokes on a turned bone (2026-12-24)

1. The loose top module lies glass down on the stack when stored and glass up on the roof. At 1:100 with a closed deck plate the rule reported "region module-glass lies wholly in a closed cavity that no glazing lets one see into: declare it hidden", although the region is the main exposed surface in three of five poses; `hidden` cannot say "hidden in the default pose only". At 1:50 it passed only because the flood of light enters through the 52 mm deck gaps and the twenty-four laminates of kind `glazing` below. Worked around without shared code by keeping the seven deck boards as solids at 1:100 (gaps 52 mm, above the 15 mm feature). Proposal: evaluate the cavity test over all poses, or accept a pose binding with `exposedFraction` near 0 as the declaration.
2. Depth order (`🎨️depiction/🧊️depth`): an open stroke with an `extruded` `sweep: "v"` solid that runs along the bone u has faces with no area in front and plan and is not drawn at all in a turned pose; a stroke whose sweep spans the pane thickness is sampled mid-wall and sinks under the pane it is drawn on. Worked around by drawing the lengthwise cell gaps as their true 3 mm outline and sweeping all strokes 0.5 to 1.5 mm above the glass face.

## Answer: `circuit-rows` and chilled water (2026-12-24)

Fixed. `validateAsset` now takes a circuit that either heats (every row supply >= return) or cools (every row supply <= return); rows of all regions sharing one `hydronic.key` count together, equal temperatures fit both, mixed rows raise `circuit-rows` (as do rows not ascending in `v`). The solver (`circuitWaterC`, `inflowOf`) was already sign-correct: a chilled coil gives negative `conductedWM2`. Also updated: schema docstrings, thermal docstrings, EN/DE model text, and the inspector's "supply" value (coldest row for cooling). The JSON schema has no cross-field comparison, so it is unchanged. Depiction, export, volume and contracts read no circuit temperatures.

Tests: 5 chilled plates against scipy/CoolProp (with sign of heat) in `hydronic-coupling` (20/20), 5 rule cases in `asset-validation` (10/10), `thermal-scenarios` 28/28, `asset-power` 24/24, React `detail-sections` 12/12. `hydronic-coupling` needs `SEMIO_PYTHON` of the energy authoring environment (`.venv` has no CoolProp).

`used-ceiling-cassette-fan-coil` republished with 7/12 °C (10/14 °C part load); geometry unchanged; water at mid-flow is the same as before, so the field is unchanged. `split-ac-indoor-unit` (isothermal refrigerant rows) stays valid and was not touched.

## Answer: thin strokes on a turned bone, closed cavity over poses, covering pen (2026-12-24, engine faults)

All three were real.

1. Strokes (`reclaimed-pv-module-pallet` point 2): in a view in which its bone is turned, an unfilled `extruded` shape whose solid covers no area is now drawn as a line, and every such stroke is ordered at the nearer end of its sweep: over a body it lies on or before, under a body in front of it. A sweep that spans the pane thickness is enough now. NOT changed: a view that is not turned (default pose included) still drops a stroke without area, because 19 published catalogue entries have such strokes and would change their drawing (list in `reports/turned-paint-order.md`). Keep the workaround (true 3 mm outline, sweep above the face) where the line must also show in an unturned view.
2. `volumes-thermal-coverage` (point 1): a closed cavity is reported only when every authored pose encloses the region. The pallet's seven deck boards as solids are no longer needed for this reason.
3. Print feature (`used-ceiling-cassette-fan-coil`): the measure is right on paper (the covering shape's outline inks half its pen beyond its edge, onto the neighbour, so a heavier neighbour eats a thin strip) and is unchanged. The finding now names the shape(s): `coveredBy`, "covered by ..." in the messages. Fix: give the covering shape a pen no heavier than needed, a ledge, or draw one closed shape.

## reclaimed-cast-iron-radiator — add to `everyPose` (2026-12-24)

Since its second publication the asset draws its strap as `body` shapes (six bands on six hinged bones, so the folded strap is right in every view). Please add `reclaimed-cast-iron-radiator` to `everyPose` in `S/🧫️fixtures/🧊️catalog-silhouette/🔣️.json`. Proof: `$BUN K/prove-every-pose.ts reclaimed-cast-iron-radiator` → `3 poses, 36 views, worst IoU 0.9914, 0 misses`.

## used-spiral-duct-bundle — add to `everyPose` (2026-12-24)

Since its second publication the asset draws its winch truck and hanger frames as `body` shapes. Please add `used-spiral-duct-bundle` to `everyPose` in `S/🧫️fixtures/🧊️catalog-silhouette/🔣️.json`. Proof: `$BUN K/prove-every-pose.ts used-spiral-duct-bundle` → `3 poses, 36 views, worst IoU 0.9421, 0 misses`.

## used-sousaphone — `r3-sheet.ts` paints edge-on facets black (2026-12-24)

On the saddle-shaped root of the bell flare the 3D sheets show black spikes that a reviewer read as surfaces breaking through. They are the depth-step outline of `shade` in `T/r3-lib.ts`: a whole flat facet that stands nearly edge-on exceeds the fixed step `7 / (scale * aa)` and is painted as an edge. The flare alone (elbow removed) shows them, a finer profile only makes them smaller and more. Please make the depth-step test independent of the slope of one facet (for example compare against the depth the facet's own plane predicts for the neighbouring pixel). Details: `K/reports/used-sousaphone.md`, section "Review fixes".


## styled-model-preview: the silhouette cells of a turned pose show the rest paint order (2026-12-24, manga, used-active-chilled-beam)

`T2/🧰️styled-model-preview.ts` draws the 2D shapes of its `silhouette-*` cells sorted by `shape.z` (rest order), not by the engine's `depthOrder`. In a pose that turns a bone over (`used-active-chilled-beam` `reinstalled`) the plan cell shows the face parts over the casing back, while `depict` (`look.ts --pose reinstalled`) paints the same file right. A reviewer reported it as a wrong paint order of the rendition. Proposal: take the order of the cell from `depict`, or label the cell as an outline comparison. Tool not touched.

- 2026-12-24 (integration): German wording only, republished: used-active-chilled-beam ("untere", "obere"), used-hammered-dulcimer ("Linker", "Rechter"), used-clarinet (part names in five bone titles). No geometry changed.
