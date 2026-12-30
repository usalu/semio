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

## Structure

`stability.md`: with EPS alone between them the thin skins would buckle in most cantilevers. Glass-fibre pins in the walls and lattice girders with glass-fibre diagonals in the slabs tie them; buckling load at least 3.3 times the design force everywhere. Kit: `../assets/shell/stability.py` with tests, closed forms checked against SciPy. Every house carries the result in its structural assumptions. The girders of all floors and roofs are modelled at 1:50 and cut in the sections (`../assets/shell/ties.py`, tested; an independent check finds each inside its core). Under the overhangs of the corner house, where the floor has a second EPS layer, they run through both down to the lower skin.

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

## Final proof

On the final files: `r3-validate --volumes` VALID for all eight houses, silhouette gate 32 of 32 PASS, official house tests (run directly) 25 of 25 scenarios agree. All of this was repeated after the slab girders and the drawing corrections; the style check gives again 40 renditions, 160 scales, 0 problems.

## Remains

- `repo test-file` does not run on this machine (exit 75, blocker g1-m03-542; its own remedy ends the same way). The five house test files were run directly instead, subject against oracle with the exact comparison (`house-tests/`).
- Seen on the release site: all eight houses, realistic and in all five styles, as 1:50 model from the front and from behind (96 views). One fault found and fixed: in the watercolour slope house the north wall of the low wing had no outer skin, so one saw the inner finish (`skin-bar-north`; style check 0 problems, openings blocked 0, seen on the development site). Finer than 1:50 there is nothing, the coarser scales were seen as rendered sheets.
- Release build of the site: made on 2026-12-28 at 16:46 with `repo --tool=semio run @teaching/staffage-site:build --configuration=release --exclude-dependencies` (5281 files; all eight houses with their girders are in it). The site itself was built, the command then ended with exit 1 in its cache bookkeeping ("The original cache store was replaced"). The output lies in `.cache/b/p/m/vite/release/78d02bc9e3db077a/out`. It does not contain the later watercolour correction: since 17:53 the tool refuses every build, because `bun.lock` lists the element PointPlot of another worker whose `package.json` has not arrived (blocker g1-m03-553). Build once more when it has. Nothing is committed or deployed.
- Structural figures are a preliminary check, not a code verification: see the list in `stability.md`. An engineer has to verify them before anything is built.
- The wall pins are named in the texts, not modelled (thousands of 12 mm parts inside the core per house). The weight of the slab girders, about 0.1 %, is not in the mass figures.
- Styles: the spaces behind the glass are plain surfaces, not furnished rooms; coarse scales leave some small windows out. The aquarell palette has no violet, turquoise or orange; those pipes take the nearest pigment.
- The author scripts of the houses (`visible.py`) and the retro kit need the Python package `shapely`; the site and the catalogue do not.
- Reported by the retro lane, not checked: three renditions of other assets are invalid (kneeling-gardener/manga, used-roof-exhaust-fan/aquarell, used-saxophone/futuristic).
- Site fault found on the way and fixed: after opening a house by link no other house could be opened in the development site, and its overview tile failed. Volumes that are not loaded yet threw at anyone who merely listed them (React does in development), and the tiles did not wait for them. `📚️catalog/🧩️parts/🧱️asset.ts`, `🖼️previews`; two tests in `🧪️tests/🚀️direct-detail`, 218 tests around it pass.
- Software fallback of the 3D view has no contour of round shapes.
- Other staffage assets and the React client have overwritten versions too (`reverted-files.md`).
- The house documents are not kept here: run `author-<slug>.py`; the hillside house first needs `measure-… | areas-…` when its solids changed.
