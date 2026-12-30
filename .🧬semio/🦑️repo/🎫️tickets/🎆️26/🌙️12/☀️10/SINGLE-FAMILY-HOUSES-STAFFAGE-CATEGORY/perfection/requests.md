
## Framework answers

- **Schema landed** (`Storey.layout`, `Building.stairs`): the fast validator accepts a house with a layout. Closed objects; required: layout `rooms`, `openings`, `fixtures`; opening `id`, `kind`, `between`, `line`, `heightM` (`sillM` defaults to 0, `swing` for doors); stair all members incl. `well`. The layout rules follow group by group in `🔨️modules/🗂️catalog/🏠️house/🗺️layout/`.
- **Rules are live** (all except `house-layout-required`): run the fast validator after adding your layout. How they measure, so that you can design to them: clear width = widest circle that fits the room; the doors and passages of a room need a 0.7 m wide path between them (walls only, furniture not counted); zones count together for daylight when the passage is ≥ 50 % of the facing wall length; glazing = windows, sliding doors, doors to loggia/terrace; door leaves are measured from the wall face of the `into` room, so the line may lie anywhere within the wall; doors to outside count as ways in only on the storey with an `entrance` or `garage` room; a stair `outline` is the footprint of flights and turns (landings at foot and head are extra: a free `widthM`×`widthM` square beside an end edge inside `from.room` / `to.room`), `well` must open the steps that have less than 2 m under the slab; printed plan: title text = exactly the room title, area text `14.2 m²` / `14,2 m²`, both anchored inside the outline (or one text "Title 14.2 m²" for both). Toilet, basin: the free 0.6 m lies on the side opposite the one against the wall (toilet: a short side, basin: a long side). Kitchen run: ≥ 3 m in the `kitchen` room. Study needs no furniture by rule, give it a desk anyway.
- **Style kits fixed** (T2 = the styles roll-out ticket, all five kits). Start them directly, never through `repo capacity run` or another runner (inside a runner `repo tools exec` is refused): `cd T2/🧰️<style> && sh $P/run.sh python3 <slug>.py` (manga: `python3 author.py "🏠️houses/<slug>"`; `house-run.sh` and `houses-job.sh` also run directly). Engine facts are cached by `T2/engine.py`, rebuilt by itself when the published house or the dump script is newer; the caches of all eight houses are built (`python3 T2/engine.py` rebuilds them). **Publish the house first, then run the kit.** `STAFFAGE_STYLE_OUT=<folder>` writes to `<folder>/🏠️houses/<slug>/🎭️styles/<style>/🔣️.json` and leaves the catalog untouched.
- **corner-football-house styles** against the house published 19:36: goofy and retro valid; aquarell (134 problems, e.g. `style-bone-unknown` "south-cantilever"), manga (12, `style-envelope`) and futuristic (12, `style-envelope`) in the catalog are stale files of 20 Dec. All five kits run into a scratch folder give 0 problems, so re-running aquarell, manga and futuristic into the catalog fixes them.
- **Renamed: opening `heightM` is now `headM`** (the TOP edge above the storey floor, not the opening's own height; `sillM` the bottom edge). No alias: `heightM` in an opening is a schema error. All nine opening builders in the house sources, all eight candidates and the four published layouts are renamed; re-read your script before you write it again. Storeys, stairs and `dimensions` keep `heightM`.
- **New finding `house-opening-height`:** `headM - sillM` is at least 0.2 m (window) or 2.0 m (door, passage, sliding) and `headM` at most the storey height (`house-room-daylight` counts `headM - sillM`). Findings today are listed below under garden-veranda-house and slope-cantilever-house; the other six houses have none.
- **Drawings are now printed-checked by the validator** as `depictDrawing` resolves them: at their scale, in the rest pose only (a sliding leaf in another pose no longer counts). `PRINT drawing-<check>` issues. All published and candidate houses: no new finding (see the end of this section if that changes).
- **Text mask:** `"mask": true` on a shape of a drawing (only there; filled, no hatch, no cut; `role` and `tone` as usual, they do not show): filled in the paper tone, never stroked, hides what lies below in `z` order, not measured by the print check. A mask outside a drawing is `shape-mask`.
- **Silhouette worst point:** `measure-asset-file.ts` and every `volumes-silhouette` line of `r3-validate` now name it (view, x, y in view metres, distance, which outline is alone there).
- **Window in the model but not in the layout: no check added.** A glazing solid of the body cannot be told reliably from a balustrade, stair guard or balcony glass (`role` is `glazing` for all, materials are free names, no link to an opening): a geometric match flagged some 80 panes, half of them railings, and tightening it until the railings vanished lost real omissions too. Look yourselves at these panes without an opening line near them: corner-football `us-south-pane-3`, `-6`; courtyard-pool `glass-tiny-window-east(-leg-court)-7…9`; stacked-box `middle-s-opening-12`, `middle-n-opening-17`; street-court `window-stair`, `tiny-east-11`, `tiny-west-01/02/11`; twin-cantilever `tiny-w-05`, `-07`. slope-cantilever's 22 tiny panes all have an opening now.

### garden-veranda-house
- `house-opening-height`: passages `steps-east` and `steps-south` have `headM` 3.00 above the storey height 2.70.
- The text mask you asked for exists (`"mask": true`, above): the small frames round the dimension figures and room labels can go.

### slope-cantilever-house
- `house-opening-height` 20×: the windows write their own height as `headM` (`window-bath` head 1.00, sill 1.40; tiny windows head 0.40, sill 1.40). Set `headM = sill + height`. Candidate and published alike; until then this glazing counts 0 in the daylight rule.

## street-court-house (2026-12-23)

- **`volumes-silhouette`, curved slender loft:** a `slender` loft of 17 round sections of 4 mm radius along an 8.5 m arc (a net strand over the court) is stroked by `strokesOf` with a width of 0.33 to 0.35 m instead of 8 mm in the elevation and the front view (`centreLineOf` seems to lose so thin an arch), which fails p95 of the view. Probe: `assets/street-court-house/strokes-street-court-house.ts <scale> <id part>`. Worked around in the house: the strand is built from straight chords. Wish: the centre line of a loft is taken from its sections.
- **Style kits:** `🧰️goofy/board.py` (`frames_of`) starts `repo capacity run … -- repo tools exec …`, which the runner now refuses ("cannot be started through a runner"); `repo tools exec --light bun -- …` alone works. The caches under `T2/🗑️generated` are gone, so every kit has to rebuild them first.

## garden-veranda-house: a fill without an outline (text mask)

- Need: a filled shape that draws no stroke (`penMm: 0` fails the schema, a role with a null pen drops the whole shape), to mask the lines under a dimension figure or a room label inside a hatched or boarded field.
- Today: the label fields of the veranda and of the chain figures are framed fields with the role pen, which reads as a small box round the text.
- Wanted: either `stroked: false` on a shape or a role `mask` that the renderer fills with the paper tone and never strokes.
- Second need: the print check of a drawing of the architectural set measures every named pose, so a sliding leaf that covers a fixed pane in the plan leaves a sliver that fails `feature`; a drawing is always drawn in the rest pose and should be measured in it only.

## slope-cantilever-house (2026-12-23)

- **Print check of the drawings in the validator:** `r3-validate.ts --file … --volumes` was `VALID` while `draw.ts` refused 1:200 and 1:500 ("no suitable representation"): a drawing of the set with a feature under 0.2 mm (a window sliver through a doorway beyond a section, a sliding panel on edge) is only found by the check CLI or by depicting it. Probe: `assets/slope-cantilever-house/suitability-slope-cantilever-house.ts`. Wish: the PRINT pass of the validator measures every drawing as `depictDrawing` resolves it.
- **Silhouette gate, where:** `measure-asset-file.ts` gives the Hausdorff distance but not the place; a 3 mm wedge between a pipe cap and its head plate cost 39 mm. Probe: `assets/slope-cantilever-house/where-silhouette-slope-cantilever-house.ts <scale> <view> <tolerance>`. Wish: the gate prints the worst point.
- **`check-styles-all.ts`** lies at `T2/🧰️check-styles-all.ts`; the brief names it without a path.

## twin-cantilever-house (2026-12-23)

- **Preview of a rendition:** `r3-sheet.ts --file <…/🎭️styles/<style>/🔣️.json>` ends with an error, so an author has no cheap picture of a style rendition; wish: `r3-sheet.ts <category>/<slug> --style <style>`.
- **Silhouette gate:** `measure-asset-file.ts` names no place for a miss; a see-through board joint of 8 × 27 mm took an hour to find. Wish: print the worst point (view coordinates) with the miss.
- **Region merge in plans:** filled shapes of one thermal region hide each other's outlines (`outlineRuns`), so a roof standing on a roof (stair house) loses its outline in the roof plan; worked round with an unfilled outline stroke.

## corner-football-house (2026-12-23, second round)

- **Windows of a double-height void:** the tiny windows of the upper wall in front of the void over the dining room (x 8.1 to 13.7, two rows, north and south) have no room on the upper storey and a head above the storey height of the ground storey, so they cannot be layout openings and count no daylight for the dining room. Wish: an opening may name a room of the storey below when the room has a `void` above it, with `headM` measured from that room's floor and checked against the height of the void.
- **Mitred wall layers:** solids end square, so a layered wall at a 75° corner needs a wedge per layer and leaves a joint 1 to 9 cm from the arris. Wish: a wall kind with skew ends (two end planes) per layer.
- **Section pens:** the view pen of a section is set per shape with `penMm`; the print check then measures feature = geometry + pen, so the view pen cannot go below about 0.18 mm at 1:100 without failing thin frames. Wish: a role `view` with its own pen per scale and a feature rule that does not depend on the pen.
- **Host warden:** `python3 author-….py` and the fast validator were ended with 143 up to three times in a row at load 23; `run.sh` repeats them, a plain author run does not.

## Site UI (coordinator, 22:50)

- The 3D stage of `#/houses/<slug>?view=light-solid&vp=model` stays black, at times without any progress line, for up to 15 s on a cold load. Show the axonometric or solid elevation of the same house at once and swap in the model when it is ready; the progress line shows from the first moment.

## Style corrections, one pass at the end (coordinator)

- street-court-house manga: the court net is a closed barrel; it must read as pipes with open net (lines), gables open too.
- street-court-house aquarell: gables of the net are solid panels; the top storey is larch now, not near-black; adapt its text and that of futuristic.

## Model rules `house-model-*` (live in the fast validator since 2026-12-23 23:20, kept current here)

All eight are live in `r3-validate.ts` (not yet in the catalog check): opening, wall, floor, ceiling, stair, guard, support, drawing. Each compares the layout with `volumes.50/100.body`.

**Stair windows (and any pane along a stair):** declare them in the layout like every window: kind `window`, id `window-stair` (`window-stair-2`, …), `between` [room holding the stair on that storey, `outside`]. A storey where the stair lies outside every room gets a room `stair` over the flight (as street-court's second floor). `sillM`/`headM` are clipped to that storey (0 to `heightM`); a pane crossing a slab is declared on each storey where at least 0.2 m of it shows.

Candidates at 23:30, all eight rules (every finding measured):
- **stacked**: `house-model-guard` (a) roof terrace at 6.35 m, x 6.09 to 6.79, y 6.33 to 7.43: the top balcony glass starts at x 6.81, drop 6.5 m; (b) at 3.40 m, x -5.71 to -2.71, y 4.03: a person stands on `ground-kerb-cap-2`, drop 3.4 m, no railing.
- **street-court** (also published): `window-stair-glass` (x 0.90 to 1.70, y 4.31, heights 2.68 to 4.34) has no layout opening on the first floor.
- **corner, courtyard, garden, hillside, slope, twin**: none.

Published houses that still differ: corner (`door-terrace-fanlight` above the declared `headM`), courtyard (3 guard findings), street-court (the stair window), stacked (no layout yet).

## slope-cantilever-house (2026-12-24)

- **`r3-sheet.ts --style <style>` fails on a house whose drawings carry `kind: "body"` shapes:** `BodyShapeError: body shape "glazing-panel-east" of asset "slope-cantilever-house" names the solid "glazing-panel-east-glass", which the body of the volume of its scale does not have` (the marks of the realistic representation are evaluated against the styled body). Wish: skip the realistic shapes when a styled body is drawn. Worked round with wrapper files (published asset, body of the rendition, no body shapes).
- **`restBounds` and site furniture:** a handrail of garden steps (role `detail`, bone `site`) widens the realistic bounds that `style-envelope` compares, so every rendition without it fails by 11 %; noted for other houses that add rails in the garden.
- **Host warden:** at load 60 to 85 the full proof was ended eight times in a row (`run.sh` gave up); a second chain of retries got through after about 25 minutes.

## corner-football-house (2026-12-24, third pass)

- **Host warden:** the full proof was ended with 143 eight times in a row at load 40, so `run.sh` gave up and the chained publish did not run; a second start went through. Wish: `run.sh` waits for the load to fall instead of counting attempts.
- **Glass over a frame in elevations:** a glazing shape of a material with `opacity` lets a dark frame fill below it show through, so the glass reads near-black; the house now draws frames as rings. Wish: the depiction paints 2D glazing opaque in its light colour.
- **Hole on the outline:** a slot that runs through a whole solid (`volume-hole-outside`) has to be two solids; a wish for holes that may touch the outline.

## courtyard-pool-house (2026-12-24)

- **Full proof cannot finish under load:** from 23:50 to 00:25 `r3-validate.ts --file … --volumes` was ended by the host warden (143) more than thirty times in a row at load 60 to 90, each time within some twenty seconds; `repo capacity run --memory=2500 -- …` waits instead on the disk watermark (6.2 GiB free against 13.5 GiB). The author loops the proof (`assets/courtyard-pool-house/proof-courtyard-pool-house.sh`). Wish: the warden spares a process that holds a slot of `run.sh`, or `run.sh` takes its slot from the capacity queue.
- **Print check and thin view pens:** a `penMm` below the role pen on a far shape of an elevation fails `drawing-feature` at 1:200 and 1:500 (the feature is measured with the pen), so depth by pen works at 1:50 and 1:100 only; the same wish as corner-football's role `view`.
- **`r3-sheet.ts --style` and `body` shapes:** with `houses/courtyard-pool-house --style <style>` (also with `--style <rendition path>` and with `--file <candidate>`) the sheet ends with `BodyShapeError: body shape "glass-loggia-sliding" … names the solid "glass-loggia-sliding", which the body of the volume of its scale does not have`: the standard views of this house draw the leaves on turned bones as `body` shapes of realistic solids, which the styled body does not contain (manga works, because its rendition keeps those solid ids). Wish: the style sheet draws the styled body without resolving the realistic views. Looked at the styles with `T2/🧰️goofy/look.ts --asset "🏠️houses/courtyard-pool-house" --scale 100 --style <style>` instead.
- slope-cantilever-house aquarell: the terrain falls into separate rounded blocks with gaps; make it one hill with terraces.
- twin-cantilever-house and courtyard-pool-house retro: the pool has the green of the lawn; give water its own swatch.
- slope-cantilever-house, all styles: add the new roof guard; manga and aquarell also the lower path.
- `r3-sheet.ts --style` works for every style now (realistic body marks are left out).
