# 🥪️ Fourth Pass: Result (2026-12-28)

All eight single-family houses are EPS shells with thin load-bearing concrete skins, one facade kind each, windows chosen per room and one clean pipe line. Brief: `brief.md`. Reports: `<slug>.md` (the slope house is the reference, described in the brief). Sources: `../assets/<slug>/`, shared kit `../assets/shell/`.

| house | outer skin | pipes | mass before (t) | after (t) |
|---|---|---|---|---|
| corner-football-house | Outer skin: 60 mm reinforced concrete pigmented pale terracotta, roundels pressed 30 mm into it by the form | turquoise blue court-fence | 1309 | 780 |
| courtyard-pool-house | Outer skin: 60 mm reinforced concrete pigmented ivory, tall hexagons pressed 30 mm into the form | telemagenta railing | 1156 | 738 |
| garden-veranda-house | Outer skin: 60 mm reinforced concrete pigmented reed green, rhombus ornament pressed in by the form | traffic yellow column-and-railing | 710 | 551 |
| hillside-badminton-house | Outer skin: 60 mm reinforced concrete C30/37 pigmented basalt, lying ribs cast between irregular planks | emerald green court-fence | 929 | 507 |
| slope-cantilever-house | Outer skin: 60 mm reinforced concrete pigmented sand ochre, upright ribs cast between irregular planks | signal red column | 630 | 339 |
| stacked-box-house | Outer skin: 60 mm smooth reinforced concrete C30/37, pigmented ochre yellow | signal violet railing | 966 | 651 |
| street-court-house | Outer skin: 60 mm reinforced concrete C30/37 with light grey pigment, irregular larch timbers cast into it, one light mesh, over the support of the bridge walls 6 bars of 12 mm per wall in the upper chord, half in each skin | sky blue court-fence | 922 | 540 |
| twin-cantilever-house | Outer skin: 60 mm reinforced concrete C30/37, smooth, pigmented grey petrol | pure orange railing | 660 | 367 |

Masses are those of the documents and include pool and site parts where the house counts them.

## Proof

Per house on the final file: `r3-validate --volumes` VALID (schema 0, validateAsset 0, checkVolumes 0), silhouette gate PASS at all four scales, looked at in 3D from three sides and cut by the coordinator. All 465 staffage assets pass `validateAsset` with the recovered framework, as with the live one.

Slope house: 8 bars of 20 mm per wall; the change after its full proof was text only (geometry hash equal).

## 3D view

Lines inside one continuous surface and the material colours were lost with the overwriting: `seamsOf` and `finishesOf` are linked again in `🧊️volume`, `📤️export/🗿️model`, `🧊️spatial/🏭️prepare` and `📏️edges` (twin house at 1:50: 5980 lines, 8043 without the rule).

## Landed (2026-12-28)

- `release.py … --go`: 138 files, none refused; the houses validate with the live tools.  The house documents are written by `author-<slug>.py` next to the script and equal the live ones; the copies here were removed. Sources are in `../assets/<slug>/` and `../assets/shell/`.
- Looked at on the site (preview, port 6072), which showed four faults no validator sees, all fixed:
  1. slope house: ribs and linings of the far wall cancelled lines of the near wall in the standard side view (`drawings.py`);
  2. round shapes had no contour in the 3D line views, so pipes were invisible: contour in the WebGL2 shader (`🖥️viewer/🔶️webgl2`), test added;
  3. polyhedra were always shaded smoothly: optional `creaseDeg` in schema, tessellation, validation and staffage, test against three.js; used by slope and corner house;
  4. the framework viewer had lost sun shadows and tight framing to the overwriting as well: ten files merged back.
- Viewer and model tests: 637 of 637 pass (5 failed before). Types: no new error, 118 before, 28 now.

## Styles

All five styles of all eight houses are redrawn after the new designs and live: `check-styles-all.ts` on the live files gives 40 renditions, 160 scales, 0 problems. Reports: `styles/<style>.md`.

**Real openings (`styles/openings.md`).** The first redraw still had panes lying 30 to 40 mm in front of closed walls, in every style; no validator sees that. All 40 renditions were rebuilt: walls with cut openings, glass set back behind the wall face, an empty space behind it that ends on an inner surface. Proof per style: `openings-check.py` (rays through every pane), blocked 0 at all four scales. Looked at: a sheet of all houses and one open leaf per house in every style.

## Pipes

Measured on the finished houses, not on their construction (`../assets/shell/pipes.py`, tested): no kink and one constant diameter in every pipe; bends of one constant radius (courtyard 0.80 m, garden 1.60 m, stacked 1.2 m, twin 0.73 m), elliptical or basket arches over the courts (corner, hillside, street) and the quarter ellipse of the slope house; the tightest bend is 4.9 diameters (guard of the roof stair of the corner house; the frames of the small gates 3.3). Every end meets its plate, saddle or coping. All ends and bends were also looked at enlarged in the 1:50 model (`../perfection/joints.ts`, 66 pictures). One detail was missing and is added: the foot plates under the frame of the court gate of the street house. The thin handrails of the stairs are held by wall brackets and not counted.

## Structure

`stability.md`: with EPS alone between them the thin skins would buckle in most cantilevers. Glass-fibre pins in the walls and lattice girders with glass-fibre diagonals in the slabs tie them; buckling load at least 3.3 times the design force everywhere. Kit: `../assets/shell/stability.py` with tests, closed forms checked against SciPy. Every house carries the result in its structural assumptions. The girders of all floors and roofs are modelled at 1:50 and cut in the sections (`../assets/shell/ties.py`, tested; an independent check finds each inside its core). Under the overhangs of the corner house, where the floor has a second EPS layer, they run through both down to the lower skin.

A second check (`../assets/shell/shear.py`, `deck.py`, tested) carries the shear of the cantilevers through the walls with every window in place and looks at cracking and vibration of the decks. It found two faults, both corrected: the bridge walls of the corner house needed a heavier mesh (Q335A), and the sports roof of the street house was too thin (0.45 m, now 0.55 m; top storey 2.60 m clear; the loggia opening 0.10 m lower, in the five styles too). Every house carries the result among its structural assumptions. Proof after it: 8 of 8 VALID (street house with volumes, the geometry of the others is unchanged), 4 of 4 silhouettes of the street house, 25 of 25 scenarios, 40 renditions with 0 problems.

## Drawings

Looked at for all eight houses: the three standard views at all four scales, and the complete German drawing set at 1:50, 1:100, 1:200 and 1:500 (1:50 as sheets, suspicious places enlarged). Faults found and fixed:

1. courtyard house: pieces of a glass edge showed through the joint of the bridge wall and its cheek (`LAP`); level marks collided at 1:200 and 1:500 (`spaced`); north arrow on a section line;
2. slope house: buried wall faces hid the edges of stair, pool trough and pipe footing, the foot of the terrace wall was missing (`above_lawn`), hidden window linings interrupted ribs in three elevations; north arrow and house name on lines;
3. all houses but slope and street: the heavy ground line lay on a layer below all faces and was half or wholly covered; it is a body line now;
4. garden and hillside house: height figures stood on their lines in the mirrored elevations;
5. corner house: level marks over the pool deck, height chain on the wall edge at 1:500, room legend across the terrace edge at 1:200;
6. stacked house: terrace label on a dimension line;
7. all houses: surfaces wholly covered by nearer ones still drew the parts of their edges that ran along an edge in front, so outlines were half thick and half thin, and covered parts of the same metal erased pieces of roof edges. `../assets/shell/visible.py` (tested) takes covered surfaces out of the drawings, up to two thirds of the shapes of a house;
8. garden, courtyard and street house: the outside stairs had no treads in the roof plan.

## Corners

Every corner of the cut layers in all floor plans and sections at 1:50 was enlarged and looked at (`../perfection/corners.ts`, about 200 pictures). Above ground the layers were right: insulation without a gap, skins joined, cantilever edges closed. Below ground and at the stairs EPS lay open in six houses, 44 places in all, found with `../assets/shell/closed.py` (tested in `test_closed.py`; it prints every stretch of a cut core that no concrete covers):

- **Wall foot** (courtyard, hillside, slope, stacked house): the EPS of wall and inner skin stood on the soil. The lower skin of the raft now runs under the wall to the outer skin; EPS and inner skin stand on it.
- **Slab edge at the stairwell** (slope, street, twin house): closed with 60 mm concrete all round. The 30 mm lining of the courtyard house has the same 60 mm now.
- **Core walls of the street house**: closed with concrete at both ends.
- **Lift overrun of the hillside house**: stands on the upper skin of the roof instead of the pavers.

Now `closed.py` finds 0 open places in all eight houses, and all corners of the changed houses were looked at again. The girders follow the smaller cores, because they are clipped to them.

## Final proof

On the final files: `r3-validate --volumes` VALID for all eight houses, silhouette gate 32 of 32 PASS, official house tests (run directly) 25 of 25 scenarios agree. All of this was repeated after the slab girders and the drawing corrections; the style check gives again 40 renditions, 160 scales, 0 problems. After the corner corrections the six changed houses were proved again: 6 VALID, 24 of 24 silhouettes, 25 of 25 scenarios, 30 renditions with 0 problems. The roof area of the hillside house is measured anew (387.1 m²).

## Remains

- `repo test-file` does not run on this machine (exit 75, blocker g1-m03-542; its own remedy ends the same way). The five house test files were run directly instead, subject against oracle with the exact comparison (`house-tests/`).
- Seen on the final release site: all eight houses, realistic and in all five styles, as 1:50 model from the front and from behind (96 views, no fault). One fault was found on the first release and fixed: in the watercolour slope house the north wall of the low wing had no outer skin (`skin-bar-north`; style check 0 problems, openings blocked 0). The coarser scales were seen as rendered sheets.
- Release build of the site: made on 2026-12-29 at 00:49 with all houses, girders and the watercolour correction (exit 0, 5280 files), kept in `.cache/scratch/staffage-site-release-2026-12-29`. The regular `repo run …:build` could not install its packages again (dependencies image full, blocker g1-m03-553), so the same bundling step ran as `repo tools exec bun -- x vite build --mode release --minify esbuild --config ../../🏗️builder/🌐️vite/🟦️.ts --configLoader native --outDir <folder>` in the site package. The files equal those of the first regular release (2026-12-28 16:46) by name, without the record file of the build tool. The newest build (2026-12-29 18:17, 5280 files, with the corner, structural and gate corrections and the catalogue as it stood then) lies in the Pages checkout `/Users/ueli/Documents/staffage.semio-tech.com`, compared byte for byte and checked with `../release/check-release-artifact.mjs --require-current`; the street house in all styles and the corner house were opened on it. Its owner commits and pushes it.
- Structural figures are a preliminary check, not a code verification: see the list in `stability.md`. An engineer has to verify them before anything is built.
- The wall pins are named in the texts, not modelled (thousands of 12 mm parts inside the core per house). The weight of the slab girders, about 0.1 %, is not in the mass figures.
- Styles: the spaces behind the glass are plain surfaces, not furnished rooms; coarse scales leave some small windows out. The aquarell palette has no violet, turquoise or orange; those pipes take the nearest pigment.
- The author scripts of the houses (`visible.py`) and the retro kit need the Python package `shapely`; the site and the catalogue do not.
- Reported by the retro lane, not checked: three renditions of other assets are invalid (kneeling-gardener/manga, used-roof-exhaust-fan/aquarell, used-saxophone/futuristic).
- Site fault found on the way and fixed: after opening a house by link no other house could be opened in the development site, and its overview tile failed. Volumes that are not loaded yet threw at anyone who merely listed them (React does in development), and the tiles did not wait for them. `📚️catalog/🧩️parts/🧱️asset.ts`, `🖼️previews`; two tests in `🧪️tests/🚀️direct-detail`, 218 tests around it pass.
- Software fallback of the 3D view has no contour of round shapes.
- Other staffage assets and the React client have overwritten versions too (`reverted-files.md`).
- The house documents are not kept here: run `author-<slug>.py`; the hillside house first needs `measure-… | areas-…` when its solids changed.
