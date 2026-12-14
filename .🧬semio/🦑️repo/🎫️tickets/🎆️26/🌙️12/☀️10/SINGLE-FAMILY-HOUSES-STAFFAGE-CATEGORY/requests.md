## SCRIPT-DRIFT (hillside-badminton-house only): realign the author script with the published catalog JSON before any regeneration (2026-12-11, coordinator audit)

The published JSON `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/hillside-badminton-house/🔣️.json` is the source of truth (the ticket candidate is byte-identical to it). Test: the script folder was copied to a scratch folder (no JSON), run there and the result compared with the published file; nothing in the ticket folder or the catalog was run or changed. The courtyard-pool, slope-cantilever and stacked-box disk scripts reproduce their published JSON exactly and need no realignment.

Differences of `assets/hillside-badminton-house/author-hillside-badminton-house.py` against the published file:
- Storey names: published "First floor / 1. Obergeschoss" and "Second floor / 2. Obergeschoss"; script "Upper floor / Obergeschoss" and "Top floor / Dachgeschoss" (also in drawing titles and section labels, the bone titles of the two upper cantilevers and the anchor title "Valley face of the ...").
- 1:500 drawings: published 10 (`site-plan`, `cellar-plan`, `ground-floor-plan`, `upper-floor-plan`, `top-floor-plan`, `section-a`, four elevations), script 5 (`cellar-plan`, `ground-floor-plan`, `upper-floor-plan`, `top-floor-plan`, `section-a` are missing).
- Drawing shapes (published / script): 1:50 3470 / 3065, 1:100 2959 / 2554, 1:200 2200 / 1875, 1:500 840 / 425; the German audit pass (rulings 6 to 10: ruling 8 room names, two-text labels, chains, levels) is missing.
- Also different: `provenance`, `rig`, `anchors`, `thermal` (a region `areaM2` type), `decisions.overlays` and `decisions.omitted` texts.
- Keep in the realignment: the two HG-7 label edits made at 06:54 in lines 250 and 252 ("Bathroom / Bad" for the former "Sauna and wellness / Sauna und Wellness", "Hobby room / Hobbyraum" for the former "Garden room / Gartenzimmer"). HG-7 itself stays deferred with the Fable batch and the realignment.
- Rule: make the script reproduce the published JSON first (compare parsed documents, apart from those two labels), only then regenerate.


## hillside-badminton-house — `house-tag-missing` and `publish.ts` compare Tag objects with a string

`S/🧬️schema` defines `Asset.tags` as `Tag[]` (`{ id, title }`), and every sibling asset uses objects. `🔨️modules/🗂️catalog/🏠️house/🟦️.ts:135` tests `asset.tags.includes("house")` and `K/publish.ts` tests the same, so a schema-valid house with the tag `{ "id": "house", … }` always gets `house-tag-missing` and cannot be published. Measured: `r3-validate.ts --file assets/hillside-badminton-house/🔣️.json --no-print` → `ASSET house-tag-missing tags` with the tag present. Needed: `asset.tags.some((tag) => tag.id === "house")` in both places. Decision meanwhile: I keep the schema-valid Tag objects.

## hillside-badminton-house — no `text` shape and no `sweep` solid in the schema

`design.md` asks for room labels with areas, levels and dimension numbers as `text` shapes and for pipes as `sweep` solids; `ShapeGeometry` has no `text` kind and `VOLUME_SOLID_KINDS` no `sweep`. Decision: pipes are `loft` solids of circular sections along the smooth arch (real diameter 139.7 mm); the drawings carry dimension chains, level marks, north arrow and section markers as strokes without lettering, and the room programme with areas is in the report.

## slope-cantilever-house — `house-tag-missing` confirmed (Tag objects against a string)

Same measurement as hillside-badminton-house: `r3-validate.ts --file assets/slope-cantilever-house/🔣️.json --no-print` → `ASSET house-tag-missing tags` although `tags[0]` is `{ "id": "house", … }` (`🏠️house/🟦️.ts` line 135 and `publish.ts` line 63 call `asset.tags.includes("house")` on `readonly Tag[]`). Needed: `asset.tags.some((tag) => tag.id === "house")` in both. Decision meanwhile: schema-valid Tag objects stay.

## slope-cantilever-house — `r3-2d.ts` no longer matches the product's `defaultDepictionOptions`

`defaultDepictionOptions(style, view, language, denominator, viewpoint)` now takes the style first; `T/r3-2d.ts` still calls `(view, "en", scale, viewpoint)`, so every panel fails: `r3-2d.ts --file …/slope-cantilever-house/🔣️.json --scale 100` and `r3-2d.ts components/cantilever-balcony --scale 100` both print `elevation light-line: asset "…" has no available representation at 1:elevation` for all six panels and write an empty sheet. No tool draws `representation.drawings` at all. Decision: `assets/slope-cantilever-house/draw-slope-cantilever-house.ts` renders the three standard views (line, solid, thermal, forces, moments) and every drawing of the set through the product's own `depict`/`depictDrawing` + `writeSvg`; it works for any house when the slug in its paths is changed.

## slope-cantilever-house — terrain: 2D extents exclude role `ground`, 3D bounds include it; no `text` shape in the JSON schema

Measured: with terrain shapes of role `ground` in `geometry.<view>` the document gets `extent-*` findings (the 2D extent skips `ground`), while `volumes-bounds` and `volumes-silhouette` measure the role-`ground` solids of the body (28 × 11.35 × 23 m site block). Decision: terrain solids keep role `ground` (as `building.site.terrainSolids` demands), their projections in the three standard views are written with role `body`, and `dimensions` is the whole site block. `🎨️depiction/🏛️drawing` already draws `kind: "text"` shapes of a drawing, but `🧬️schema/🔣️.json` has no such shape kind, so a document with them is schema-invalid. Decision: room numbers, areas, levels and dimension figures are stroke lettering (path shapes) generated by `drawings.py`; room names stand in the report and in `building`.

## hillside-badminton-house — confirmations and one new finding (slender loft arches)

- Confirmed: `r3-2d.ts` fails every panel with `has no available representation at 1:elevation` because `defaultDepictionOptions` now takes `(style, view, language, denominator, viewpoint)`; worked around with an own renderer `assets/hillside-badminton-house/render-hillside-badminton-house.ts` that calls `depict` and `depictDrawing` with the new signature.
- Confirmed: 2D extent rules skip role `ground` while `volumes-bounds` counts ground solids (22 × 20.52 × 37 m here); worked around by drawing the terrain with role `detail` in the three standard views and `ground` in the drawings.
- New: a `loft` tube flagged `slender: true` (arch Ø 0.14 m, 1:500) is dropped from the 3D silhouette while the 2D elevation draws it: `volumes-silhouette` p95 187.5 mm (limit 150 mm), largest 262.5 mm; without the flag p95 0 mm, largest 26.5 mm. Worked around by not flagging the arches slender.

## corner-football-house — `house-tag-missing` with a schema-valid `house` tag

Same finding as hillside-badminton-house, measured on `assets/corner-football-house/🔣️.json`: `r3-validate.ts --file … --no-print` ends with exactly one issue, `ASSET house-tag-missing tags`, although `tags[0]` is `{ "id": "house", "title": { "en": "house", "de": "Haus" } }`. `🏠️house/🟦️.ts:135` and `K/publish.ts:63` test `asset.tags.includes("house")` on `Tag[]`. Needed in both: `asset.tags.some((tag) => tag.id === "house")`. I keep the Tag objects (the schema rejects strings).

## corner-football-house — `dimensions` of a house must be those of the site model

`validateAsset` measures the 2D extents without `ground`-role shapes, the volume rule `bounds` measures the body including the `ground`-role terrain solids. A house therefore only passes when the terrain is drawn in the three standard views with role `body`/`detail` and `dimensions` states the whole terrain block (here 49.57 x 36.7 x 13.75 m instead of the house 28.4 x 19.2 x 10.6 m). Needed: either both measures exclude role `ground` (dimensions = the building) or `design.md` states that `dimensions` of a house are those of the site model. Decision meanwhile: dimensions = site model, said in `provenance.notes`.

## corner-football-house — no `text` shape for room names, areas, levels and dimension figures

`design.md` asks for room labels with areas as `text` shapes; `ShapeGeometry` has no such kind. The drawings carry dimension chains, level marks, section markers and the north arrow as strokes without lettering; the room programme with areas and the level list are in `reports/corner-football-house.md`.

## garden-veranda-house — confirmations (tag rule, `r3-2d.ts`, slender loft, terrain extents) and one new finding (print feature through glass)

- Confirmed: `house-tag-missing` although `tags[0]` is `{ "id": "house", … }` (`r3-validate.ts --file assets/garden-veranda-house/🔣️.json --no-print` → `validateAsset 1`, the only finding left); `🏠️house/🟦️.ts:135` and `publish.ts:63` need `asset.tags.some((tag) => tag.id === "house")`. Decision: schema-valid Tag objects stay.
- Confirmed: a `loft` pipe flagged `slender: true` (CHS 168.3 mm, 31 m long) fails `volumes-silhouette` in the elevation at 1:200 (p95 112.5 mm against 60 mm, largest 350.2 mm at the foot of the pipe, where the drawn pipe has no solid behind it); without the flag p95 is inside the limit at all four scales. Decision: the pipe is not flagged slender.
- Confirmed: 2D extents skip role `ground` (`extent-*`: drawing 6.034 m high against 7.234 m declared) while `volumes-bounds` counts the terrain solids. Decision: terrain solids keep role `ground`, their projections in the three standard views have role `body`, `dimensions` is the site block 32 × 7.234 × 28 m.
- Confirmed: no `text` shape kind in `🧬️schema/🔣️.json`. Decision: room numbers, areas, level and dimension figures and section letters are stroke lettering (open `poly` shapes of role `texture`) from `text()` in the author script; room names stand in the report.
- New: a region that no view shows must still be drawn in `geometry.elevation` (`region-undrawn`), but a hidden shape painted behind a `glazing` shape counts as visible in the print check: the heat-pump unit behind the house showed 50 mm above the sill through a window and failed `nominal-feature` (0.165 mm at 1:500). `hidden` on the region is refused when the region reuses a body solid (`Hidden region … reuses a body solid`). Decision: the outdoor unit stands at the west wall of the wing, where the south elevation shows it beside the house.

## courtyard-pool-house — `r3-2d.ts` calls `defaultDepictionOptions` with the old argument order

`🎨️depiction/🟦️.ts` now declares `defaultDepictionOptions(style, view, language, denominator, viewpoint)`; `T/r3-2d.ts:23` still calls `defaultDepictionOptions(view, "en", scale, viewpoint)`, so the viewpoint lands in `denominator` and every panel of `r3-2d.ts --file … --scale 100` prints `asset "courtyard-pool-house" has no available representation at 1:elevation` (also `1:front`, `1:plan`). Worked around without touching the tool: `K/assets/courtyard-pool-house/render-courtyard-pool-house.ts` calls `evaluate`, `depict` and `depictDrawing` with the style `"realistic"` first. Request: pass the style in `r3-2d.ts` (and add `--drawing <id>` there so authors need no private renderer).

## courtyard-pool-house — `text` shapes are drawn by the depiction but refused by the schema

`🎨️depiction/🏛️drawing/🟦️.ts` draws `DrawingText` (`kind: "text"`), but `ArchitecturalDrawing.geometry` is `Shape[]` in `🧬️schema/🟦️.ts` and `🔣️.json`, and `SHAPE_KIND_FIELDS` of the validator has no `text`, so a room name `{ en, de }` cannot be authored (same finding as hillside-badminton-house). Decision for this house: every label that is language-neutral is drawn as single-stroke digits by the author script (room numbers, areas in whole m², levels and dimension chains in millimetres, the N of the north arrow); the room names sit ready in the script behind `TEXT_SHAPES = False` and in the room table of the report. Request: admit `text` to the drawing geometry in schema and validator.

## stacked-box-house — full proof with PRINT checks takes 15 min for a 4 MB house; thin solids seen end-on fail `range-end-feature`

Measured: `r3-validate.ts --file assets/stacked-box-house/🔣️.json` (no `--volumes`, PRINT on) ran 15:05 min wall (730 s user) for a document of 4.0 MB with 700/534/284/105 body solids, so it cannot finish inside one foreground tool call (the harness moves a call to the background after 180 s). A railing glass of 32 mm at 1:200 projects to 0.192 mm at 1:350 and of 80 mm at 1:500 to 0.159 mm (`PRINT nominal-feature`, `range-end-feature`, `unsuitable $.representations.500`), although the same glass is a valid `glazing` sheet in the volume lists. Needed: a `--scale N` limit for the PRINT checks as for `checkVolumes`. Decision: the author script widens every projected shape below 0.21 mm of paper at the far end of its band to that width (`min_feature`, `fatten`); the solids keep their real thickness. `r3-2d.ts` is still broken as slope-cantilever-house reports; `assets/stacked-box-house/draw-stacked-box-house.ts` follows that author's renderer.

## slope-cantilever-house — `publish.ts` line 63 blocks a finished house (04:34)

The candidate is `VALID` in the full proof (`schema 0, validateAsset 0, checkVolumes 0`) and the check CLI prints `✓`, but `publish.ts slope-cantilever-house` stops with `asset.tags must include "house"`: line 63 is `asset.tags.includes("house")`, while the schema's `Tag` is `{ id, title }`, so the test can never be true for a schema-valid asset. Needed: `asset.tags.some((tag) => tag.id === "house")`. I retry the publish until it passes; nothing else is open on this house.

## garden-veranda-house — `publish.ts` line 63 blocks the second finished house; drawings and non-rest poses are print-checked beyond the three rest views

- Same block as slope-cantilever-house: full proof `VALID file/garden-veranda-house (file as it is): schema 0, validateAsset 0, checkVolumes 0`, check CLI `✓ garden-veranda-house (1/1)`, `distinction.json` written, but `publish.ts garden-veranda-house` (also `--dry`) ends with `asset.tags must include "house"`. `tags[0]` is `{ "id": "house", "title": { "en": "house", "de": "Haus" } }`; line 63 needs `asset.tags.some((tag) => tag.id === "house")`. Nothing published; the author does not edit `publish.ts`.
- Finding for other authors: `depictDrawing` resolves the print suitability of every drawing on its twin asset (`planOf(...).asset`), and `measureSuitability` measures every non-key pose, not only the rest pose. `r3-validate.ts --volumes` and the check CLI do not cover the drawings: with the three standard views suitable, `depictDrawing(asset, 500, "elevation-north")` still threw `RepresentationError … no suitable representation at 1:500` (pipe rail 34 mm above the north guard → 0.135 mm, heat pump 50 mm above the entrance podium → 0.166 mm), and the pose `glazing-open` failed at the far range end (slider 50 mm short of the fixed pane → 0.161 mm at 1:350). `assets/garden-veranda-house/print-drawings-garden-veranda-house.ts <scale>` lists these per drawing. Decision: fixed in the model (coarse guard flush with the pipe, heat pump 1.00 m at 1:500, slider travel 2.45 m).

## twin-cantilever-house — `publish.ts` line 63 blocks a third finished house; 22 m bar on an 8 m ground bar; hidden outdoor region

- `publish.ts:63` still tests `asset.tags.includes("house")` against `Tag` objects (the validator was fixed to `tags.some((tag) => tag.id === "house")`). Measured 05:10: `bun publish.ts twin-cantilever-house` → `asset.tags must include "house"`, while `r3-validate.ts --file …/twin-cantilever-house/🔣️.json --volumes` ends `VALID … schema 0, validateAsset 0, checkVolumes 0` and the check CLI prints `✓`. Needed: the same `some((tag) => tag.id === "house")` in `publish.ts`. Decision: Tag objects stay; I retry the publish until the script is fixed.
- `assign.md` row 04: an upper bar of 22 m with cantilevers of 7 m and 4 m leaves 11 m supported, the ground bar is 8 m deep. Decision: a 3 m deep, 7 m wide entrance and technical block under the bar on the street side carries the remaining 3 m, so the back span is 11 m (1.57 × the 7 m span).
- A region that only the plan shows (pool water, 0.10 m below the coping) gets `region-undrawn` in the elevation, and `hidden` is refused for it (`Hidden region … reuses a body solid`: hidden means inside the body). Decision: the elevation and front carry the water level as a stroke with the region id. A region flag "visible in plan only" would be cleaner.
- Confirmed with measurements of this house: extents ignore role `ground` while bounds and silhouette include terrain solids (24 `extent-*` findings, then silhouette IoU 0.51 at 1:500 with ground-role shapes); `r3-2d.ts` is broken; no `text` shape, so room names, areas, levels and dimension figures are missing from the drawings. Full proof with print checks: 6 to 9 min for this 1.9 MB document.

## street-court-house — confirmations and three findings (thermal leak locator, attached bodies with a section, proof duration)

- Confirmed and worked around as ruled: no `text` shape (stroke lettering of numbers, areas, levels, dimensions), terrain as role `body` with the ground pen in the standard views and role `ground` in drawings, pipes as `loft` without `slender`.
- `volumes-thermal-coverage` reports only that a region's outer area is off (here every wall about 100 % too large) when the envelope leaks; it does not say where the flood enters. Two leaks (a 0.4 m window straddling the loggia glass line; loggia glazing standing on a non-thermal floor finish) took a bisection script (`assets/street-court-house/bisect-street-court-house.py`, plugs openings one by one). Request: report the first air-reached interior face or the opening the flood passes.
- A fixed bone that carries a `section` is solved as a cantilever from its joint even when it lies along its parent: the court fence (15 m bone on the roof, CHS 114.3 section) got a tip deflection of 17.2 m. Worked around by leaving the section off (rigid attached body). Request: a rule that flags a deflection above span/10, or a way to declare a continuously supported member.
- Full proof with PRINT checks: about 6 min for this 1.9 MB house; the print check of 1:50 and 1:100 alone takes minutes, `--catalog-only` about 4 min. Every run above 3 min is moved to the background by the harness, against the brief's foreground rule; waited on it each time.

## corner-football-house — the proof does not test the print suitability of the drawings

`r3-validate.ts --file … --volumes` ended `VALID` and the check CLI printed `✓` while `depictDrawing` threw `RepresentationError … no suitable representation at 1:200` for `section-a` and `elevation-east`: a filled shape that a nearer shape covers except for a visible sliver of 0.14 to 0.20 mm fails the `feature` check of `office-laser`, but only the three standard views are checked by the proof and the check CLI. Wanted: the PRINT part of the proof (and the check CLI) should run the same suitability over every drawing of the set, so a house cannot be published with a drawing that the product then refuses to draw. Until then authors should call `depictDrawing` once per drawing and scale (my `draw-corner-football-house.ts <scale> grid all` does).

## twin-cantilever-house — shared staffage schema lost the house section (22:34), publish refused

`publish.ts twin-cantilever-house` ends `candidate is not valid, nothing published: SyntaxError: Export named 'BUILDING_FEATURES' not found in module '…/🧍️staffage/🧬️schema/🟦️.ts'`. `🧬️schema/🟦️.ts` (64 707 bytes) and `🧬️schema/🔣️.json` were rewritten at 22:34 together with contracts, depiction, the catalog module, the manifest and many tests, to a state without `Building`; `🔨️modules/🗂️catalog/🏠️house/🟦️.ts` still imports `BUILDING_FEATURES`. The candidate had a full proof VALID and check CLI ✓ minutes before. Please restore the house schema; then `cd K && $BUN publish.ts twin-cantilever-house` and `--catalog-only` are all that is left for this house. Earlier, at 20:50, the own tools in `assets/*/` were overwritten with their first versions (restored mine).

## garden-veranda-house — shared depiction modules reverted, full proof cannot load (23:04 CET)

- Command: `bun r3-validate.ts --file assets/garden-veranda-house/🔣️.json --volumes` under `repo capacity run --memory=2048`, started about 23:01 CET on 2026-12-10, exit code 1.
- Error: `SyntaxError: Export named 'drawSectionMarker' not found in module '🔨️modules/🎨️depiction/✂️section/🟦️.ts'`.
- `🔨️modules/🎨️depiction/🏛️drawing/🟦️.ts` line 22 imports `drawSectionMarker`; `✂️section/🟦️.ts` (modified 22:40:32, 8441 bytes) exports only `drawSectionMarkers`. Seventeen module files under `🔨️modules` carry modification times after 22:20 (depiction, its section, canvas, shapes and annotations parts, representation, contracts, catalog, check, volumes and its rules, and the export modules svg, pdf, dxf, sheet, batch, cli).
- The same proof on the same kind of candidate ended `VALID … schema 0, validateAsset 0, checkVolumes 0` at 22:10 CET. I changed nothing outside `assets/garden-veranda-house/` and my report.
- Needed: the section module that exports `drawSectionMarker` back. I wait with proof, check and publish.

## garden-veranda-house — solver gives no deflection for a propped cantilever

- `solveStructure` returns `members.cantilever.deflection: null` when the bone has a fixed joint to its parent and also carries a support anchor (`deflectionLine` in `🔨️modules/🏗️structure/🟦️.ts`: `else if (parentJoint === "fixed") return null`). A cantilever propped at its tip is therefore without a deflection line.
- Not worked around in the asset (coordinator ruling, 23:10 CET): the anchor `pipe-prop` stays on the bone `cantilever`, where the pipe really props the tip. A trial with the anchor on the bone `house` gave 0.365 mm under self-weight but misstates the structure and was reverted. The tip deflection stays "pending solver" in the report.
- Missing for a true propped member: a deflection line for clamp plus one support (statically indeterminate to the first degree).

## street-court-house — `depictDrawing` gone from the shared depiction module (22:39), no sheet can be rendered

`🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts` (36 495 bytes, written 22:39) no longer exports `depictDrawing`; the check CLI (`🗂️catalog/🩺️check/🟦️.ts:120`), `📤️export/📑️sheet/🟦️.ts:401`, `📦️packages/🟦️typescript/🟦️.ts:29`, the test `🧪️tests/🏠️house-drawings` and every house's draw script still import it. Same rewrite as the schema loss reported by twin-cantilever-house. Please restore it. Open for street-court-house until then: re-opening four 1:500 sheets (see the follow-up in `reports/street-court-house.md`); the published document `f78bb50757fc` is not affected.

## twin-cantilever-house — proof still refused after the schema restore (23:22)

- Schema (`BUILDING_FEATURES`) and manifest (8 house rows) are back. The full proof on my unchanged candidate (1 860 078 bytes) now stops with `SyntaxError: Export named 'drawSectionMarker' not found in module '…/🎨️depiction/✂️section/🟦️.ts'` (file written 22:40, 8 441 bytes; `🏛️drawing/🟦️.ts:22` imports it). Same revert as reported above by garden-veranda-house and street-court-house (`depictDrawing`).
- Needed: the depiction modules of 22:30 back (`drawSectionMarker`, `depictDrawing`). I poll for them and then proof, check, publish and reopen the English sheets.

## twin-cantilever-house — check CLI ✗ on a proven candidate while the solver is being rewritten; capacity tool down (23:47–23:56)

- 23:27 depiction exports back; full proof on my candidate at 23:39: `VALID … schema 0, validateAsset 0, checkVolumes 0`.
- Check CLI at 23:47 on the same file: `✗`, only for `pose live-load` and the eight samples of `clip load-ramp`: `force residual 1.16e-1, -8.24e+4 N`. The same file gave `✓` at 22:16 (residual 0 in all five poses). `🏗️structure/🟦️.ts` was written at 23:46 (new `compatibleMembers`, `🧵️compatibility/🟦️.ts` 23:46, backup `🟦️before-tmp.ts` 23:18): the run met the solver in flight.
- Since 23:50 every `repo capacity run` ends with `error: Closed repository cache partition declaration required` (`⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts:33`), so nothing heavy can be started.
- Needed: the capacity command working and the solver settled. I poll, then re-check; if the residual stays with the settled solver I look for the cause in my load anchors.

## twin-cantilever-house — new compatibility solver loses 82 kN of the live load (00:20), check CLI ✗

- Settled solver (`🏗️structure/🟦️.ts` and `🧵️compatibility/🟦️.ts` of 23:46), my unchanged candidate, `solveStructure` at 1:50, pose `live-load`: applied 679 063.2 kg × 9.81 + 644.6 kN live = 7 306.2 kN, reaction of the only support `foundation` (fixed, on bone `house`) 7 223.84 kN, residual `fyN −82 368 N, mxNm 11 811 696, mzNm −201 911`, note "Statically indeterminate members (house) … the parent a rigid clamp" and "Unbalanced". Before 23:18 the same file: reaction 7 306 kN, residual 0. Self-weight, snow (distributed on `house` 0–16 m), wind and glazing-open stay balanced; only the pose with the distributed load on `house` from 4 to 11 m fails, and with it the eight samples of `clip load-ramp`.
- Cause as far as I can read it: `house` (fixed joint to the root `site`, plus its own fixed support) is now solved as a clamped member with a redundant support, and the share the compatibility gives to the clamp goes into `site`, which has no support of its own, so it leaves the body. Every house with supports on `house` and a load on `house` is exposed (same rig in seven of eight houses).
- Not worked around in the asset: moving `foundation` to the bone `site` would hide it. Needed: the clamp share of a member whose parent chain has no support returned to the member's own supports (or the root not treated as a clamp). I reopen my English sheets meanwhile and re-run the check afterwards.

## street-court-house/wind is Unbalanced: asset needs lateral and roll restraint

RESOLVED: `foundation-south` is now fixed in the author script; wind balances (residual about 1e-9), proof VALID, check CLI ✓, published, `--catalog-only` VALID. See `reports/street-court-house.md`.

Cause (asset, not solver): wind acts laterally (z; 14.7 kN x 8 and 1.215 kN x 8). Foundation-south is a pin at x 0.5, z 0; foundation-north is a roller (normal 90) at x 19.5, z 0, so it carries no z. The pin alone takes all lateral force (-127 kN); yaw (my = -1.33e6 N m) and roll about x (mx = 1.46e5 N m) have no restraint because every support lies on the line z = 0.
Needed asset change: make foundation-north a pin (or add a lateral guide), and offset support points in z (for example two pins at z = +/- half the strip width on each foundation line). The solver correctly reports Unbalanced; no solver change fixes it.

## corner-football-house Unbalanced (6 poses): solver tolerance, fixed

Cause: moment residual (89 N m on loads of about 1.5e7 N, 6e-6 relative eccentricity of collinear foundations) was compared to a force scale. The solver now compares moments against load scale times the reach of the rig. No asset change needed.

## twin-cantilever-house — loggia sliding-door arrow has one barb (1:50 and 1:100 upper floor plan, EN and DE)

Rendered 2026-12-11 with `draw-twin-cantilever-house.ts` and `crop-twin-cantilever-house.ts` (`50|100 upper-floor-plan en 0.495 0.250 0.085 0.03`). In the loggia of the upper floor plan the arrow showing the sliding pane moving east (shaft x about 0.507 to 0.563 of the sheet width, y about 0.265 of the sheet height) has only the upper barb; the lower barb is missing, so it reads as a half arrow. Same at 1:50 and 1:100, in both languages. Needed from the modelling author: add the mirrored lower barb stroke of the arrow in the plan geometry (not changed by the coordinator). Minor, no collision or cut-off text found in any other opened sheet.

Minor note, no change requested: the 1:100 west elevation shows the level marks +6.55 and +6.25 only about 17 px apart at 2200 px (touching but legible); the 1:200 sheets omit +6.55.

## Spatial rigs the planar frame cannot solve: used-steel-string-acoustic-guitar/played and used-violin/played

Cause (rig and schema, not a missing support): the supported chain is spatial. In `played` the bending planes of `guitar`, `neck`, the strap segments (and for the violin `violin`, `bow`, `bow-hold`) are not parallel to the plane of the case (or of the bow stage): the guitar axis runs along z, the strap segments are twisted (`twistDeg`, `abductionDeg`). The solver now solves the whole rig as one frame (`wholeRig`, direct stiffness method) but only in one plane. A spatial frame needs for every section the second moment about the second bending axis and a torsion constant, and the section states only `secondMomentM4`.
Needed change: add `section.secondMomentLateralM4` and `section.torsionConstantM4` to the schema and to the sections of the sectioned bones of these two assets (guitar top/neck/strap, violin body/bow); the solver then gets a six-degree-of-freedom frame. Until then both poses keep the rigid-body reactions and say so in a note.

## used-steel-string-acoustic-guitar carry-tilt-15 / -30 / -45 and used-basketball-hoop/maintenance: solver, fixed

Not real mechanisms. The member-by-member solve treated a revolute joint as a hinge and the parent as a rigid wall, so the handle (guitar case) and the pole (hoop) looked like loaded mechanisms or clamped beams although the pose is held by the grip pin or the crane sling. The whole-rig frame freezes the joints of the pose as the rigid-body solve does: the hoop maintenance pose now solves as one frame (hinge pin plus crane sling, residual 0); the three carry-tilt poses are statically determinate in the plane (two coincident rear-edge contacts plus the grip pin), so the exact rigid-body reactions stand and no note is shown.

## Unbalanced poses that are asset defects (classified, solver note is correct)

The solver marks a pose Unbalanced when the active supports cannot equilibrate the loads. Re-run with the final solver over all 3403 catalog solves: 870 poses carry the note; none of them is caused by the solver (no house pose is among them except `street-court-house/wind`, above). Classes, with the exact asset change:

### 1. Flight phases solved quasi-statically (217 poses, 13 assets)
No support is active, the residual force equals the weight (`fyN` = W). Needed: the structure of these assets states `dynamics: inertial` and the poses (or clips) give the segment accelerations of free fall (d'Alembert then balances the weight), or the pose names the contacts it stands on.
- `basketball-player`: jump-shot-release
- `beach-volleyball`: in-flight, spike-contact
- `beach-volleyball-player`: spike-cocked, spike-contact, spike-follow, tip-contact, cut-contact, roll-contact, pokey-contact, soft-follow, block-reach, block-penetrate, jump-float-contact, dive-flight
- `herring-gull`: gliding, landing, gliding-up, gliding-down, approach-a, flare-key
- `jogger`: flight-rise-l, flight-l, flight-fall-l, flight-rise-r, flight-r, flight-fall-r
- `pigeon`: airborne-wings-up, airborne-wings-down, airborne-climb
- `red-fox`: pounce-flight, trot-phase-4, trot-phase-9
- `red-squirrel`: bound-reach, bound-flight
- `runner-with-blade-prosthesis`: flight, run-08, run-09, run-10, run-11, run-18, run-19, run-20
- `running-child`: airborne, toe-off, jump-apex, flight-1, flight-2, flight-3, jump-release, jump-extension, jump-rise, jump-gather, jump-unfold, jump-fall, jump-approach, jump-reach
- `skateboarder`: ollie-air
- `volleyball`: in-flight, spike-contact
- `volleyball-player`: jog-k10, jog-k11, jog-k12, jog-k23, jog-k24, jog-k25, run-k06, run-k07, run-k08, run-k09, run-k16, run-k17, run-k18, run-k19, crossover-left-k10, crossover-left-k11, crossover-left-k21, crossover-right-k10, crossover-right-k11, crossover-right-k21, approach-spike-k19, approach-spike-k20, approach-spike-k21, approach-spike-k22, approach-spike-k23, approach-spike-k24, approach-spike-k38, approach-spike-k39, approach-spike-k40, approach-spike-k41, approach-spike-k42, approach-spike-k43, approach-spike-k44, approach-spike-k45, approach-spike-k46, approach-spike-k47, approach-spike-k48, approach-spike-k49, spike-contact, approach-spike-k51, approach-spike-k52, approach-spike-k53, approach-spike-k54, approach-spike-k55, approach-spike-k56, approach-spike-k57, approach-spike-k58, approach-spike-k59, approach-spike-k60, approach-spike-k61, approach-spike-k62, block-jump-k13, block-jump-k14, block-jump-k15, block-jump-k16, block-jump-k17, block-jump-k18, block-jump-k19, block-jump-k20, block-jump-k21, block-apex, block-jump-k23, block-jump-k24, block-jump-k25, block-jump-k26, block-jump-k27, block-jump-k28, block-jump-k29, block-jump-k30, jump-serve-k31, jump-serve-k32, jump-serve-k33, jump-serve-k34, jump-serve-k35, jump-serve-k36, jump-serve-k37, jump-serve-k52, jump-serve-k53, jump-serve-k54, jump-serve-k55, jump-serve-k56, jump-serve-k57, jump-serve-k58, jump-serve-k59, jump-serve-k60, jump-serve-k61, jump-serve-k62, jump-serve-k63, jump-serve-k64, jump-serve-k65, jump-serve-k66, jump-serve-k67, jump-serve-k68, jump-serve-k69, jump-serve-k70, jump-serve-k71, jump-serve-k72, jump-serve-k73, jump-serve-k74, jump-serve-k75, jump-serve-k76, jump-serve-k77, jump-serve-k78, jump-serve-k79, jump-float-serve-k40, jump-float-serve-k41, jump-float-serve-k42, jump-float-serve-k43, jump-float-serve-k44, jump-float-serve-k45, jump-float-serve-k46, jump-float-serve-k47, jump-float-serve-k48, jump-float-serve-k49, jump-float-serve-k50, jump-float-serve-k51, jump-float-serve-k52, jump-float-serve-k53, jump-float-serve-k54, jump-float-serve-k55, tip-k25, tip-k26, tip-k27, tip-k28, tip-k29, tip-k30, tip-k31, tip-k32, tip-k33, tip-k34, tip-k35, tip-k36, tip-k37, tip-k38, tip-k39, tip-k40, tip-k41, tip-k42, tip-k43, tip-k44, tip-k45, tip-k46, tip-k47, tip-k48, tip-k49, tip-k50, tip-k51, tip-k52, celebrate-k10, celebrate-k11, celebrate-k12, celebrate-k13, celebrate-k14, celebrate-k15, celebrate-k16, celebrate-k17, celebrate-k18

### 2. Collinear supports (204 poses, 46 assets)
Every active support lies on one line in plan (same lateral position `z`), so a moment about that line cannot be carried (castors, wheels, feet on one axis). Needed: give each contact anchor of these poses its lateral position `z` (stance width, wheel track), or add a contact off that line.
- `beach-volleyball-player`: skyball-follow, pancake-k02, pancake-k12, pancake-k13, pancake-k14, pancake-k15, pancake-k16, pancake-k17, pancake-k18, pancake-k19, pancake-k26, pancake-k27, pancake-k28, pancake-k29, pancake-k30, pancake-k31
- `cafe-chair`: tilted-on-two-legs
- `charcoal-grill`: wheeled-tilted
- `child-on-kick-scooter`: gliding, pushing-off, braking, kick-00, kick-01, kick-02, kick-03, kick-04, kick-05, kick-06, kick-07, kick-08, kick-09, kick-10, kick-11, kick-12, kick-13, kick-14, kick-15, kick-16, kick-17, kick-18, kick-19, kick-20, kick-21, kick-22, kick-23, kick-24, kick-25, kick-26, kick-27, kick-28, kick-29, kick-30, kick-31, kick-32, kick-33, kick-34, kick-35, kick-36, kick-37, kick-38, kick-39, kick-40, kick-41, kick-42, kick-43
- `circulation-pump`: off, low, high
- `construction-worker-with-shovel`: lifting-soil
- `decentralised-hrv-fan`: off, extract, supply
- `duct-fan`: off, low, high
- `elderly-with-cane`: loading-right, passing-right
- `goat`: browsing-upright
- `jogger`: loading-l, absorption-l, loading-r, absorption-r, stretch-quad-r
- `motor-scooter`: parked-on-stand, idling-seat-open, parked-stopped, rock-onto-stand, stand-upright
- `nurse-walking`: passing-left, passing-right
- `office-worker-carrying-laptop`: passing-left, passing-right
- `parent-carrying-toddler`: midstance-l, walk-6
- `parent-with-child-on-shoulders`: midstance-l, walk-6
- `patient-with-iv-pole`: passing-left, passing-right
- `person-carrying-ladder`: carrying, walk-midstance-l, walk-heel-off-l, walk-midstance-r, walk-heel-off-r
- `person-carrying-shopping-bags`: passing-left, passing-right
- `person-in-rain-poncho`: passing-left, passing-right
- `person-in-winter-coat`: stamping-feet, stamping-left, passing-left, passing-right
- `person-on-crutches`: body-swing
- `person-stretching`: quad-stretch
- `person-with-arm-sling`: passing-left, passing-right
- `pigeon`: takeoff-push
- `postal-carrier`: passing-left, passing-right
- `reclaimed-concrete-wall-panel`: lifted
- `reclaimed-glulam-girder`: reinstalled, reinstalled-point-load
- `reclaimed-lattice-girder`: reinstalled
- `roe-deer`: bound-phase-2, bound-phase-6
- `running-child`: crouch, jump-takeoff, jump-touchdown
- `schoolchild-with-backpack`: walking-midstance
- `stepladder`: folded
- `traveller-with-rolling-suitcase`: pulling-suitcase, passing-left, passing-right
- `used-baby-cot`: carried, mid-lift
- `used-backrest-park-bench`: maintenance
- `used-concert-harp`: stored, carried, played, pedal-d-sharp
- `used-district-heating-substation`: lifted
- `used-dry-rotor-inline-pump`: reinstalled, reinstalled-off
- `used-forced-draught-oil-burner`: lifted
- `used-harmonium`: carried
- `used-hinged-wardrobe`: carried
- `used-trench-convector`: reinstalled, reinstalled-off
- `volleyball-player`: approach-spike-k32, approach-spike-k33, approach-spike-k34, approach-spike-k35, topspin-serve-k26, topspin-serve-k27, topspin-serve-k48, topspin-serve-k49, topspin-serve-k50, jump-serve-k42, jump-serve-k45, jump-serve-k46, jump-serve-k47, jump-serve-k48, jump-serve-k86, jump-serve-k87, jump-serve-k88, jump-float-serve-k32, sprawl-k02, sprawl-k11, sprawl-k12, sprawl-k13, sprawl-k14, sprawl-k15, sprawl-k16, sprawl-k17, sprawl-k18, sprawl-k26, sprawl-k27, sprawl-k28, sprawl-k29, sprawl-k30, sprawl-k31, celebrate-k09, celebrate-k19, pancake-k02, pancake-k11, pancake-k12, pancake-k13, pancake-k14, pancake-k15, pancake-k16, pancake-k17, pancake-k18, pancake-k19, pancake-k26, pancake-k27, pancake-k28, pancake-k29, pancake-k30, pancake-k31
- `walking-commuter`: passing-left, passing-right
- `worker-carrying-box`: walk-toe-off-r, walk-midstance-l, walk-toe-off-l, walk-midstance-r

### 3. Single supporting contact (426 poses, 23 assets)
One foot or hoof is the only active support (single-support gait phases), and the centre of mass is not over its footprint; a quasi-static pose cannot be in equilibrium there. Needed: `dynamics: inertial` with the accelerations of the gait cycle (the ground reaction then passes the centre of mass), or a second contact (other foot, hand, pole) in the pose.
- `beach-volleyball-player`: shuffle-close, shuffle-reach, walk-mid-l, walk-mid-r, jog-contact-l, jog-push-l, jog-contact-r, jog-push-r, run-contact-l, run-push-l, run-contact-r, run-push-r, backpedal-mid-l, backpedal-mid-r, shuffle-close-r, shuffle-reach-r, sprawl-contact, dive-push, dive-landing, underhand-serve-k07, underhand-serve-k08, underhand-serve-k09, underhand-serve-k10, underhand-serve-k11, underhand-serve-k12, underhand-serve-k13, pancake-k03, pancake-k04, pancake-k05, pancake-k06, pancake-k07, pancake-k08, pancake-k32, pancake-k33, pancake-k34, pancake-k35, pancake-k36, pancake-k37, pancake-k38, pancake-k39
- `domestic-cat`: walk-phase-3, walk-phase-7
- `hiker-with-trekking-poles`: uphill-stride
- `jogger`: initial-contact-l, weight-acceptance-l, midstance-l, drive-l, propulsion-l, push-off-l, toe-off-l, initial-contact-r, weight-acceptance-r, midstance-r, drive-r, propulsion-r, push-off-r, toe-off-r
- `kneeling-gardener`: reaching-trug
- `mallard-duck`: waddle-1, waddle-2, waddle-3, waddle-5, waddle-6, waddle-7
- `parent-carrying-toddler`: walk-1, walk-3, walk-5, walk-7
- `parent-with-child-on-shoulders`: walk-1, walk-3, walk-5, walk-7
- `person-carrying-ladder`: walk-toe-off-r, walk-late-swing-r, walk-toe-off-l, walk-late-swing-l
- `person-on-crutches`: crutches-forward
- `person-stretching`: heel-step
- `person-with-white-cane`: walking-midstance
- `pigeon`: walk-phase-2, walk-phase-3, walk-phase-4, walk-phase-5, walk-phase-8, walk-phase-9, walk-phase-10, walk-phase-11, takeoff-liftoff
- `red-squirrel`: bound-extension, bound-support, bound-push
- `roe-deer`: bounding-gathered, bounding-pushoff, bound-phase-1, bound-phase-3, bound-phase-5, bound-phase-7
- `runner-with-blade-prosthesis`: left-forefoot-strike, blade-midstance, blade-push-off, run-00, run-01, run-02, run-03, run-04, run-05, run-06, run-07, run-12, run-13, run-14, run-15, run-16, run-17
- `running-child`: mid-stride, landing
- `skateboarder`: pop
- `used-concert-harp`: upright
- `volleyball-player`: walk-k03, walk-k04, walk-k05, walk-k06, walk-k07, walk-k08, walk-k09, walk-k10, walk-k11, walk-k15, walk-k16, walk-k17, walk-k18, walk-k19, walk-k20, walk-k21, walk-k22, walk-k23, jog-k00, jog-k01, jog-k02, jog-k03, jog-k04, jog-k05, jog-k06, jog-k07, jog-k08, jog-k09, jog-k13, jog-k14, jog-k15, jog-k16, jog-k17, jog-k18, jog-k19, jog-k20, jog-k21, jog-k22, run-k00, run-k01, run-k02, run-k03, run-k04, run-k05, run-k10, run-k11, run-k12, run-k13, run-k14, run-k15, backpedal-k01, backpedal-k02, backpedal-k03, backpedal-k04, backpedal-k05, backpedal-k06, backpedal-k07, backpedal-k08, backpedal-k10, backpedal-k11, backpedal-k12, backpedal-k13, backpedal-k14, backpedal-k15, backpedal-k16, backpedal-k17, backpedal-k18, shuffle-left-k01, shuffle-left-k02, shuffle-left-k03, shuffle-left-k04, shuffle-left-k05, shuffle-left-k06, shuffle-left-k07, shuffle-left-k08, shuffle-left-k11, shuffle-left-k12, shuffle-left-k13, shuffle-left-k14, shuffle-left-k15, shuffle-left-k16, shuffle-left-k17, shuffle-left-k18, shuffle-right-k01, shuffle-right-k02, shuffle-right-k03, shuffle-right-k04, shuffle-right-k05, shuffle-right-k06, shuffle-right-k07, shuffle-right-k08, shuffle-right-k11, shuffle-right-k12, shuffle-right-k13, shuffle-right-k14, shuffle-right-k15, shuffle-right-k16, shuffle-right-k17, shuffle-right-k18, crossover-left-k00, crossover-left-k01, crossover-left-k02, crossover-left-k03, crossover-left-k04, crossover-left-k05, crossover-left-k06, crossover-left-k07, crossover-left-k08, crossover-left-k09, crossover-left-k12, crossover-left-k13, crossover-left-k14, crossover-left-k15, crossover-left-k16, crossover-left-k17, crossover-left-k18, crossover-left-k19, crossover-left-k20, crossover-right-k00, crossover-right-k01, crossover-right-k02, crossover-right-k03, crossover-right-k04, crossover-right-k05, crossover-right-k06, crossover-right-k07, crossover-right-k08, crossover-right-k09, crossover-right-k12, crossover-right-k13, crossover-right-k14, crossover-right-k15, crossover-right-k16, crossover-right-k17, crossover-right-k18, crossover-right-k19, crossover-right-k20, transition-to-approach-k02, transition-to-approach-k03, transition-to-approach-k04, transition-to-approach-k05, transition-to-approach-k08, transition-to-approach-k09, transition-to-approach-k10, transition-to-approach-k11, transition-to-approach-k12, transition-to-approach-k13, transition-to-approach-k14, transition-to-approach-k15, transition-to-approach-k16, transition-to-approach-k17, transition-to-approach-k20, transition-to-approach-k21, transition-to-approach-k22, transition-to-approach-k23, transition-to-approach-k24, transition-to-approach-k25, transition-to-approach-k26, transition-to-approach-k27, transition-to-approach-k28, transition-to-approach-k29, transition-to-approach-k32, transition-to-approach-k33, transition-to-approach-k34, transition-to-approach-k35, transition-to-approach-k36, transition-to-approach-k37, transition-to-approach-k38, transition-to-approach-k39, transition-to-approach-k42, transition-to-approach-k43, transition-to-approach-k44, transition-to-approach-k45, transition-to-approach-k46, transition-to-approach-k47, approach-spike-k03, approach-spike-k04, approach-spike-k05, approach-spike-k06, approach-spike-k07, approach-spike-k08, approach-spike-k11, approach-spike-k12, approach-spike-k13, approach-spike-k14, approach-spike-k15, approach-spike-k16, approach-spike-k17, approach-spike-k18, approach-spike-k25, approach-spike-k26, topspin-serve-k36, topspin-serve-k37, topspin-serve-k38, topspin-serve-k39, topspin-serve-k40, topspin-serve-k41, topspin-serve-k42, topspin-serve-k43, topspin-serve-k44, topspin-serve-k45, topspin-serve-k46, topspin-serve-k47, jump-serve-k06, jump-serve-k07, jump-serve-k08, jump-serve-k09, jump-serve-k10, jump-serve-k11, jump-serve-k12, jump-serve-k15, jump-serve-k16, jump-serve-k17, jump-serve-k18, jump-serve-k19, jump-serve-k20, jump-serve-k21, jump-serve-k22, jump-serve-k23, jump-serve-k24, jump-serve-k25, jump-serve-k26, jump-serve-k27, jump-serve-k28, jump-serve-k29, jump-serve-k30, jump-serve-k38, jump-serve-k39, jump-float-serve-k05, jump-float-serve-k06, jump-float-serve-k07, jump-float-serve-k08, jump-float-serve-k09, jump-float-serve-k13, jump-float-serve-k14, jump-float-serve-k15, jump-float-serve-k16, jump-float-serve-k17, jump-float-serve-k18, jump-float-serve-k19, jump-float-serve-k20, jump-float-serve-k21, jump-float-serve-k22, jump-float-serve-k23, jump-float-serve-k24, jump-float-serve-k27, jump-float-serve-k28, jump-float-serve-k29, jump-float-serve-k30, dig-k02, dig-k03, dig-k04, dig-k05, dig-k06, dig-k07, dig-k18, dig-k19, dig-k20, dig-k21, dig-k22, dig-k23, sprawl-k03, sprawl-k04, sprawl-k05, sprawl-k06, sprawl-k07, sprawl-k08, sprawl-k32, sprawl-k33, sprawl-k34, sprawl-k35, sprawl-k36, sprawl-k37, sprawl-k38, sprawl-k39, tip-k02, tip-k03, tip-k04, tip-k05, tip-k06, tip-k09, underhand-serve-k07, underhand-serve-k08, underhand-serve-k09, underhand-serve-k10, underhand-serve-k11, underhand-serve-k12, underhand-serve-k13, pancake-k03, pancake-k04, pancake-k05, pancake-k06, pancake-k07, pancake-k08, pancake-k32, pancake-k33, pancake-k34, pancake-k35, pancake-k36, pancake-k37, pancake-k38, pancake-k39
- `waiter-with-tray`: walking-midstance
- `walking-toddler`: toddling-midstance
- `worker-carrying-box`: walk-heel-off-l, walk-late-swing-r, walk-heel-off-r, walk-late-swing-l

### 4. Objects hung or held on one pin (10 poses)
The single pin carries the weight but no moment, so the pose is in equilibrium only if the pin lies vertically above the centre of mass. The residual moment says by how far it does not: move the pin anchor in world x by `-mz/W` and in world z by `+mx/W` (W the weight), or rotate the root until the centre of mass hangs under the pin, or make the grip a `fixed` support if a hand holds it.

| pose | W (N) | residual mx (N m) | residual mz (N m) | move the pin in x (m) | move the pin in z (m) |
|---|---|---|---|---|---|
| `pendant-lamp/swinging` | 6.08 | 0 | -0.49 | 0.081 | 0.000 |
| `pendant-lamp/swinging-back` | 6.08 | 0 | 0.49 | -0.081 | 0.000 |
| `reclaimed-sandstone-window-surround/lifted` | 7140.02 | 0 | -1.81 | 0.000 | 0.000 |
| `reclaimed-steel-column/lifted` | 2495.57 | 0 | -0.11 | 0.000 | 0.000 |
| `used-insulated-copper-coils/lifted` | 156.93 | 0 | 17.2 | -0.110 | 0.000 |
| `used-accordion/carried` | 152 | -3.45 | 2.47 | -0.016 | -0.023 |
| `used-cello/carry-lift` | 79.15 | 13.41 | -1.18 | 0.015 | 0.169 |
| `used-trumpet/carried` | 46.68 | -1.25 | -0.19 | 0.004 | -0.027 |
| `used-violin/carried` | 33.61 | 0 | 0.35 | -0.010 | 0.000 |
| `used-violin/mid-lift` | 33.61 | 15.66 | 0.35 | -0.010 | 0.466 |

### 5. Pin plus roller on one line (13 poses, 6 assets)
Two supports at one lateral position cannot carry the moment about the line through them that the off-plane centre of mass causes (wall hook and wall rest of a board, thermostat, extractor hood). Needed: a second lateral position for one of the two supports (anchor `z`) or a roller acting along `z` (`tiltDeg`).
- `chalkboard`: leaf-left, leaf-middle, leaf-right
- `kitchen-extractor-hood`: off, low, medium, extracting
- `reclaimed-lattice-girder`: lifted
- `room-thermostat`: idle, calling, set-high
- `used-viola`: carried

### 7. Ruling 13: hillside-badminton-house section misses its cantilever walls (modelling)
The 1:500 validator derives the cantilever members from the volume (body solids on a cantilever bone, structure members of such a bone) and requires the section plane to run through one (`section-cantilever`). 7 of 8 houses pass. `hillside-badminton-house` fails: its only section `section-a` (viewpoint `front`, plane x = 3.5 m) lies 0.6 m west of the three cantilever wall solids (`ground-wall-east`, `upper-wall-east`, `top-wall-east`, x 4.1 to 4.5 m), although its title says it runs through the three cantilevers. Exact fix: change `representations.500.drawings[section-a].section.plane` from 3.5 to 4.3 (the mid-plane of the east walls, x 4.1..4.5 m), and redraw the geometry of `section-a` and the cut-line marker on the 1:500 plans for that plane. The mid-plane is the most informative cut: it runs through the thickness of all three bridge walls at once (ground 3 m, upper 3 m, top 6 m span) and shows their profile as cut poche, while any plane in 4.1..4.5 passes the validator (a plane outside it, such as 3.5, shows the cantilevers only in view). Alternative that keeps x = 3.5: model the west/inner bridge walls (or the cantilever slabs) as members of the cantilever bones at that x, so the plane cuts them. Until then the house is listed in `SECTION_CANTILEVER_DEFERRED` of `S/🔨️modules/🗂️catalog/🏠️house/🟦️.ts`; remove the entry when fixed (the test fails otherwise).

Ruling 13 status 2026-12-12: fixed and published (lane fable-hillside) by the alternative: the plane stays at x = 3.5 m and the storey slabs are members of their cantilever bones at 1:200 and 1:500, so the plane runs through a cantilever member. `SECTION_CANTILEVER_DEFERRED` is removed (module, test, oracle and feature); the rule is enforced for all eight houses and all pass. Report: `../../../🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/📝️fable-hillside.md`.

## Modelling requests from the house gap audit 2026-12-11 (for the Fable modelling pass, evidence in reports/house-gap-audit.md; nothing was changed by the coordinator)

- HG-1 corner-football-house, all drawings showing the nose (sheets `elevation-south`, `elevation-west`, `elevation-east`, `section-a`, `roof-plan` at 1:50, 1:100, 1:200; the solid is absent at 1:500), en and de alike: the aluminium coping `us-coping` (extrude zx, y 3.0 to 3.02, outer ring z -7.6..7.6, x up to 25.4 / 21.33, hole 7.2 wide) lies on the top edge of the glass plate `roof-railing-glass` (x 25.22 to 21.36, y 1.9 to 3.0), so the coping runs over the glass railing. Needed: cut the nose strip out of `us-coping` at those three scales (the coping ends at the plate ends z = +-7.2 and continues only on the other three sides), or lift the plate top 0.03 m above the coping and draw the plate on top, and mirror the change in the elevation, section and roof-plan shapes.
- HG-2 courtyard-pool-house, 3D model and elevations `elevation-south`/front view at all four scales, en/de: glass share of the cantilever front is 58.2 % (13.16 m² of 22.6 m²), ruling 11 asks 60 %. Needed: raise glazing to at least 13.6 m², for example widen the front opening and the loggia glazing from 4.7 to 4.9 m (hole of `wall-cantilever-tip` z 0.3..5.0 to 0.2..5.1, leaves `glass-loggia-fixed`/`-sliding` 2.4 to 2.45 m, `rail-glass-loggia` 4.7 to 4.9 m and the plan and elevation shapes, 60.7 %), keeping the tiny-window rows clear.
- HG-3 courtyard-pool-house, rig and drawings: `glass-loggia-sliding` (bone `east-cantilever`, fixed) never opens. Needed: a bone `loggia-slider` (parent `east-cantilever`, prismatic along the cantilever frame z, limits -2.3..0 m, leaf placed 0.048 m behind `glass-loggia-fixed`, solid moved to that bone at 1:50, 1:100, 1:200, 1:500 with its thermal and structure references), `dz` -2.3 in pose `glazing-open` and in clip `doors-open` (keys 0, 4, 8 s) next to the two existing sliders, pose and clip descriptions (en, de) naming the loggia leaf, and the slide arrow on the ground-floor plan kept.
- HG-4 stacked-box-house, `section-a` at 1:50, 1:100, 1:200, 1:500, en and de: the cut (orthogonal plane z = 1.0) meets the middle box obliquely because that box is rotated about 16 degrees in plan, so the east cantilever and its bridge walls appear sheared. Needed (decision with the framework): either an angled section plane in the schema (`section.angleDeg`) with A-A set to the long axis of the middle box, or an authored section A-A whose plane runs through the cantilever axis once the schema allows it; until then A-A stays marked oblique in the report.
- HG-5 slope-cantilever-house (same finding in stacked-box-house and courtyard-pool-house, whose 1:500 bodies also have no tiny-window solids), 1:500 body and drawings `west-elevation`, `east-elevation`, `section-a`, en and de: the 1:500 model drops the 28 tiny windows (0.40 x 0.40 m, 1.25 m spacing, sill +1.40 m, 14 per bridge wall). Needed: add `tiny-window-west-1..14` / `tiny-window-east-1..14` glass glazing solids to the 1:500 body (as at 1:200) and the squares to both elevations and to section A-A at 1:500 (0.8 mm on paper, above the 0.33 mm print minimum); the same rows for stacked-box-house (10 panes 0.50 m) and courtyard-pool-house (2 x 5 panes 0.32 m glass).
HG-4 status 2026-12-12: applied (lane fable-stacked). Schema `ViewSection.angleDeg` in (-90, 90) for the sections of architectural drawings (standard-view sections stay along the axes: `StandardViewSection`), depiction, marker, agreement rule and house validator (`drawing-section-angle`) follow it; stacked-box-house A-A is turned by 15 degrees along the middle box at all four scales with its markers in the plans. Report: `../../../🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/📝️fable-stacked.md`.
HG-5 status 2026-12-12, stacked-box-house only: applied (ten glass solids in the 1:500 body, squares in the four 1:500 elevations and section A-A). slope-cantilever-house and courtyard-pool-house are not part of this lane.
HG-2 status 2026-12-12: applied (lane fable-courtyard-slope). Front opening and loggia glazing 4.9 m wide at all four scales, glass share 60.7 % (13.72 of 22.61 m², `assets/courtyard-pool-house/glass-share-courtyard-pool-house.py`). Report: `../../../🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/📝️fable-courtyard-slope.md`.
HG-3 status 2026-12-12: applied (lane fable-courtyard-slope). Bone `loggia-slider` (prismatic, -2.3..0 m) on the fixed bone `loggia-track` (child of `east-cantilever`, turned across the cantilever), leaf solid on it at all four scales; pose `glazing-open` and clip `doors-open` drive it by dx -2.3 (the joint axis of the turned track is the frame z asked for), descriptions en/de name the loggia leaf.
HG-5 status 2026-12-12, slope-cantilever-house and courtyard-pool-house: applied (lane fable-courtyard-slope). 1:500 bodies carry the tiny-window glass solids (slope 28 panes, 14 per bridge wall at all four scales, one pane in each of the 14 openings since the second pass, which glazed the two loggia openings per wall; courtyard 24 ids as at 1:200), squares in the 1:500 west and east elevations and section A-A, en and de. Courtyard second pass: the walls with tiny windows hide what stands behind them in the face-on elevations and sections, the panes lie on the wall face (as HG-6 for the hillside house), so no strokes cross the panes. Both houses: proof VALID, check ✓, published (18:24).
- HG-6 hillside-badminton-house, `east-elevation` and `west-elevation` at 1:50, 1:100 and 1:200 (1:500 is clean), en and de: several tiny windows carry a second vertical stroke inside the pane (east elevation upper row windows 7 and 12, lower row 3 and 6, counted from the left; west mirrored). Needed: remove the stray stroke (a mullion or stair line drawn through the pane) from those windows in the elevation geometry.
- HG-7 hillside-badminton-house, `top-floor-plan` (room "Gartenzimmer", de) and `ground-floor-plan` (room "Sauna und Wellness", de) at 1:50 and 1:100 (1:200 uses numbers with a legend, check the legend entries too): both names are outside the ruling 8 vocabulary. Needed: either rename to listed words (for example "Hobbyraum" for the garden room if it serves as one, "Technikraum" no; the sauna room has no listed word) or ask the coordinator to add "Gartenzimmer" and "Sauna und Wellness" to the shared list; minor, no collision.

HG-7 status 2026-12-11: NOT applied, blocked. The hillside author script on disk is the stale side of the fork listed in `reports/stale-revert-reconciliation.md` (it still has "Upper floor / Obergeschoss", "Hall / Diele" and lacks the German audit pass, rulings 6-10); regenerating from it produced a candidate that differs from the published file in storey names, label geometry, 1:500 drawings (5 instead of 10) and `provenance.notes`. The candidate was restored byte-identical to the published catalog file (nothing published, catalog untouched). The only edit left in the script: "Sauna and wellness / Sauna und Wellness" to "Bathroom / Bad" and "Garden room / Gartenzimmer" to "Hobby room / Hobbyraum" (line 250 and 252). Needed: the owner merges the script (conflicting hunks), then regenerate, proof, check, publish, `--catalog-only` and re-open the 1:50 and 1:100 plans.
SCRIPT-DRIFT status 2026-12-12: resolved (lane fable-hillside). The author script is the true fork side again and reproduces the published file apart from the intended changes (20 leaves, all HG-7, before HG-6); the candidate is regenerated from it byte for byte. Report: `../../../🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/📝️fable-hillside.md`.
HG-6 status 2026-12-12: applied and published (windows re-set on a 1.5 m grid clear of partitions, stair and wall splits; a pierced wall hides what stands behind it; no foreign stroke inside a pane at any scale, en and de).
HG-7 status 2026-12-12: applied and published ("Bathroom / Bad", "Hobby room / Hobbyraum" in the 1:50 and 1:100 plans and the 1:200 legends). Supersedes the status of 2026-12-11 above.

### Airborne poses are reported as airborne, not as Unbalanced (solver change)
The 217 flight poses of class 1 above no longer carry "Unbalanced" or "Unsupported": with no active support the solver states "Airborne (no supports)" / "Flugphase (keine Auflager)" once (ballistic motion, residual is weight plus inertia). No asset change is needed for the label; to make the residual vanish the assets still need free-fall accelerations (`dynamics: inertial`). Test: `🏃️inertial-consistency` scenario `flight-note`.

### Not ours: `🧾️artifact-root-source/🟦️.ts:95`
Its newest version is g1-server's own (04:34, `bulkyChildren`) and its fixture lacks `retention.bulky`; it needs an author edit in that lane. It can make `repo test-file` for that file exit FAILED independently of the solver tests.

### Open, not from this round: `🏗️structure-projection` fails 3 scenarios
`member-scalars` (and the dependent `one-load-case-three-views`, `arrow-shape`) fail on `leaning-person:leaning-shoulder-wall forces:axial:chest-wall|axial: -197.41 vs peak 0`. It fails identically with the push-only escalation disabled; the pose solves rigidly with no notes and residual 0. Likely the earlier compatibility tier-1/2 change or the projection lane; to be checked by the projection owner.
HG-1 status 2026-12-12: applied (lane fable-corner-twin). At 1:50 and 1:100 the coping is three strips `us-coping-north`, `-west`, `-east` ending at the plate ends (z = ±7.2 m) and `roof-railing-glass` rises to +7.92; 1:200 and 1:500 never carried a coping solid. Twin loggia sliding-door arrow: both barbs at 1:50, 1:100, 1:200 (ground-floor arrow too). Both houses proof VALID, check CLI ✓, published. Report: `../../../🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/📝️fable-corner-twin.md`.
