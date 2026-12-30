# 🖋️ Manga style notes: used and reclaimed completion

Read this instead of the canon. `K`, `S`, `T1`, `T2` as in `K/styles-brief.md`; run everything from `R`. Verified on 2026-12-23 by running it unless a line says **unverified** (then only read in the code).

## 1. Binding rules (condensed from roll-out brief, style guide, contracts, manga scale rules)

- **Handcrafted**: every shape and solid typed for this asset as literal numbers; never converted, projected or filtered from the realistic geometry, another style or a finer scale. Each scale is drawn for itself.
- **One figure**: at each scale the 3D body is the 2D drawing as a solid; side/front/top silhouettes within 5 % of elevation/front/plan (aim ≤ 3 %).
- **All four scales** (50, 100, 200, 500) carry `representations` and `volumes` with the same keys; `validRange` equals the asset's (the serialiser copies it); decisions `{en,de}` for `essence, simplified, proportions, omitted` at every scale.
- **Envelope**: 2D per view and 3D per axis within 5 % of the realistic asset *of the same scale* at rest (`style-envelope`). Ground contacts on y = 0.
- **Rig**: every shape and solid is bound to a bone of the asset; a solid over a joint gets `weights`. A moving part keeps its own bone at every scale. Check one pose and one clip at 1:50.
- **Palette**: only the four inks; `material` is an id of the asset's `materials`. No thermal, no structure (those stay realistic).
- **Never touch** realistic files, registries, the manifest, other styles, anything in `T2`/`T1`. No git writes, no subagents, no background jobs.
- **The hand**: light from the upper left in every view. Elevation and front shade the right and under sides; plan shades +x and −y; in 3D the shadow faces are **+x (ahead) and +z (left)**. A shadow is a hard plane, never a gradient. Objects: white light plane, black shadow plane, black glass with one white diagonal glint. Crisp corners; curves only where the thing is round. Contour = `body` pen on closed shapes; everything drawn inside a form is a filled shape of role `texture` (no key line); a pen stroke is a tapered filled sliver, never an open polyline. Look in 3D is `unlit` with an ink hull, so **shading is geometry**: a shadow or tone plane is its own solid, proud of the lit one by 1–6 / 3–8 / 6–15 / 15–30 mm at 1:50 / 100 / 200 / 500.

| | 1:50 | 1:100 | 1:200 | 1:500 |
|---|---|---|---|---|
| Smallest drawn feature (life) | 10 mm | 20 mm | 40 mm | 100 mm |
| Shapes and solids vs. 1:50 | 100 % | 45–60 % | 20–30 % | 8–20 % (3–12 shapes per view, 4–20 solids) |
| Inks | all four | all four | `tone-dark` only as a local colour | black, white, one tone per asset |
| White or toned member narrower than (else a solid black stroke at true width) | 30 mm | 55 mm | 90 mm | 180 mm |
| Tone plane at least (else black or white) | 35 mm | 70 mm | 240 mm, one per asset | 600 mm, one per asset |
| Tapered stroke peak at least | 8 mm | 20 mm, 1–2 per mass | 40 mm, 1–3 per asset | none |
| Glint only on blacks wider than | 25 mm | 50 mm, one per pane | 100 mm, one per asset | none |
| Hatch `kake`, `kakeami` | yes | planes ≥ 300 mm | none | none |
| 3D feature floor / frustum sides / loft sections | – / 6–8 / 5 | 15 mm / 6–8 / 4 | 30 mm / 4–6 / 3 | 75 mm / 4–6 / 2–3 |

Slender members (tubes, legs, struts, cables) keep their true section at every scale and are never thickened; below the floor they are merged or dropped, the same ones in 2D and 3D. 1:200: slabs white with a black edge face, glass one black band, wheels a black disc, handles and lamps dropped. 1:500 is a sign: white light plane + black shadow plane per body, black glass band, members as black strokes; the ink hull is 125 mm thick in life, so on bodies under 1 m drop proud shadow plates and keep only local blacks. Counts are a guide: an asset under 20 shapes at 1:50 may keep 75 %; articulated assets keep one shape and solid per bone the realistic scale draws.

## 2. Palette by material (inks: `W` white 1.0, `L` tone-light 20 % 0.8, `D` tone-dark 50 % 0.5, `K` black 0.04; shares measured over the 125 published used siblings)

| Material | 1:50 and 1:100 | 1:200 | 1:500 |
|---|---|---|---|
| Old timber | `W` boards, `L` on bearers, end grain and the weathered or turned-away piece; a fresh replacement is the other ink of the pair | `W`, slats under 90 mm `K` | `W` mass, `K` bearers |
| Rusty steel, cast iron | `K` member, rust as `L`/`D` patch on white, `K` on tone | `K` | `K` |
| Galvanised, zinc | thin (wire, strap, bracket, gutter edge) `K`; sheet `W` with `D` edge or seam | `K` strokes, `W` sheets | `K` |
| Glass | `K` pane with one `W` glint; yellowed or frosted `L`; a broken pane `W` with `K` shards | one `K` band | `K` band |
| Stone, slate, concrete | `W`, `L` on the shaded or cut face; roof slate and tile ranks `K` on top, `L` sides | `W`, black edge face | `W` + one `K` plane |
| Ceramic, enamel | `W`, `L` inside of bowls, chip `K` | `W` | `W` |
| Brass, copper | tube `W` (round loft, exponent 2), bell inside and valves `K`, patina `D` | `W` or `K` stroke | `K` |
| Painted or powder-coated sheet | case `W`, service panel or far side `L`/`D`, grille, louvres, fan guard `K` | `W` + `K` grille band | `W` + `K` |
| Plastics | dark housings, caps, knobs `K`; light housings `W`; knob `D` | `K` or `W` | merged |
| Cable, rubber, tyres | `K` at true width, chained segments | `K` | `K` or dropped |
| Textile, leather, cardboard | `W` cloth, `L` cardboard or blanket, `K` straps and leather | `W`/`L` | merged |

Touching parts of one ink do not separate in unlit 3D: alternate inks or set a black plane between them.

## 3. Traces of use

Each trace is its own shape and solid on the bone of the part that carries it, with the material of the trace where the asset has one (`rust`, `spray-paint`, `pvc-tape`). Minimum sizes are life millimetres at 1:50 / 100 / 200 / 500; below them drop it or let a local black carry it.

- **Dent**: a `K` wedge or `L` plane on the side away from the light, two sections of unequal width; 40 / 80 / drop / drop.
- **Scratch**: two or three parallel tapered `K` strokes at 55° (`stroke`, peak ≥ 8 / 20); only the one that is the asset at 1:200 (peak ≥ 40); none at 1:500.
- **Chipped enamel**: `K` spot with sharp corners on the rim, ≥ 25 / 50; none coarser.
- **Rust bloom**: `L` (on white) or `K` (foot, socket) patch as a thin loft proud by 1–3 mm, or a 2D `S([...], 0.12)` scallop of role `texture`; ≥ 35 / 70 / 240 as a whole black foot / none.
- **Patina**: `D` local colour on brass or copper, same minimums as tone; at 1:500 black or white.
- **Patched slat, replaced part**: the same section in the other ink (`W` new on `L` old) with its own material; kept down to 1:200, at 1:500 only if wider than 180 mm.
- **Tape, sticker**: `W` band on a black cable, `K` slab on a white panel; ≥ 10 / 20 (1:50 and 1:100 only).
- **Missing part**: leave the gap and show what is behind (open socket black, bare fixing as a `K` stub); keep it while the gap is ≥ 10 / 20 / 40 / 100.

## 4. Library and commands

The sheet `K/🧰️manga/<slug>.py` loads `T2/🧰️manga/ink-sections.py` (which loads `b-kit.py`); the serialiser `T2/🧰️manga/author.py` supplies `P G S R L E K KL mx my text math`. Coordinates: grounded rest-pose metres, **x ahead, y up, z left**; views: elevation (ahead, up), front (left, up), plan (ahead, left). `draw(a, s)` gets the 2D sheet, `model(m, s)` the body, `s` is `"50"|"100"|"200"|"500"`; both call one `figure(k, s)` so 2D and 3D are the same parts.

- `plates(k, s, materials, table)`: one row per part, `limits id bone ink axis[/exponent] slot sections…`; `limits` = `all` or the exact scales `50/100`; `ink` = `W|K|L|D`; `slot` = index into `M`; each section `x,y,z,r,t` in **mm** (centre, two half widths: axis `y` → r = half x, t = half z; axis `x` → r = half y, t = half z; axis `z` → r = half x, t = half y); exponent 2 = round, 12 = box (default 3). A bone written `name-*` makes an `-l` and an `-r` copy mirrored in z. Paint order is set by the helper.
- `profile(k, id, bone, ink, axis, material, sections, side=1, exp=3, role="body")`: one such part, `sections` as the string above.
- **Corrected 2026-12-23**: `plates`, `profile` and `stroke` of the library order the side elevation by the largest z, which paints the far (+z) side on top. That only goes unnoticed on assets symmetric in z. On any other asset (pickets before rails, a trap behind a pedestal) redefine `profile` and `stroke` in your sheet after the `exec` line with the elevation depth `−smallest z`, as `K/🧰️manga/reclaimed-washbasin.py` does (`plates` then uses them); marks for the elevation go on the −z face.
- `stroke(k, id, bone, ink, material, ends, side=1, role="texture")`: tapered pen stroke, `ends` = `"x,y,z,r x,y,z,r"` in mm (radius 0 at the tip).
- `Kit(slug, a, m)`; `k.loft(id, bone, swatch, along, sections, e=3, z=None, role="body", region=None, d3=True, material=None)`: sections `(x, y, z, r1, r2[, exponent])` in metres, swatch by full name, `z` = paint order `(elevation, front, plan)`, higher on top = the part's (−smallest z, largest x, largest y), because the side elevation is seen from the right (−z); `None` leaves a view out, `d3=False` draws it in 2D only. `k.cone(id, bone, swatch, p0, p1, r0, r1=0.0, z=None, role="texture", local=False, d3=True, material=None)`.
- 3D only (no drawing; add the 2D yourself): `k.box(id, bone, swatch, centre, size, r=0.0, rot=(), **kw)` verified; `k.ball(id, bone, swatch, centre, radii, rot=())` verified (lobed plant masses of `K/🧰️manga/used-raised-garden-bed.py`, whose `mass` draws every lobe twice in 2D without a key line for one common outline; a 2D shape of kind `body` is no way to get that outline, it resolves its `of` against the realistic body), `k.cap(id, bone, swatch, p0, p1, r0, r1, lateral=None)` verified through `k.cone`; **unverified**: `k.rev(id, bone, swatch, origin, axis, profile, lateral=None, sweep=None)`, `k.ext(id, bone, swatch, plane, profile, start, end, taper=None, holes=None)` with plane `side|front|top` (`ext` verified through `k.m.ext` with `top` in `K/🧰️manga/used-park-pavilion.py`: profile points are `(z, x)`, `start` and `end` heights; it draws nothing in 2D; `side` with profile `(x, y)` between two z, `front` with profile `(y, z)` between two x and `holes=[ring]` verified in `K/🧰️manga/used-raised-garden-bed.py`). `**kw`: `role`, `material`, `weights=[(bone, weight), …]`, `flags=("texture",)`, `repeat=(count, axis, radians)`. `k.loft` and `k.cone` take no weights: for a part over a joint use `k.m.loft(id, bone, swatch, along, sections, exponent=…, weights=[…])` when `k.m` is set (**unverified**).
- 2D only: `k.el | k.fr | k.pl (id, bone, geometry, swatch, role="body", z=0, filled=None, hatch=None, pen=None, region=None)` in view metres; geometry `P(points)` polygon and `S(joints, bulge)` scallop (clockwise) verified; `G` (smooth vertices `(x, y, "s")`), `E(cx, cy, rx, ry, rot)`, `K(points, width, peak=0.35)`, `hatch="kake"|"kakeami"` and `region=<asset region id>` **unverified** (no used sibling uses them: the siblings are built from lofts only, so prefer `plates`, `k.loft`, `stroke`).
- **Poses, bones**: nothing is passed; a part moves with the bone it names. Facts: `python3 "$K/slot.py" python3 "$K/🧰️manga/run.py" --facts <slug>` prints bones with parent and rest origin, poses, clips, materials, and per scale the lift, the realistic view boxes and body box you must stay within.

Skeleton (runs as written on the sibling `reclaimed-oak-beam` with `--draft`; replace every name and number):

```python
"""🖋️ A hewn oak beam rests on two softwood bearers, strapped once, with one rust-stained check."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-oak-beam"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["oak-weathered","oak-fresh","softwood"]
NOTES=text("A hewn oak beam rests on two softwood bearers.","Ein behauener Eichenbalken liegt auf zwei Weichholzlagern.")
DECISIONS=bilingual_decisions([["Check, strap and fresh saw cut.","Riss, Band und frischer Sägeschnitt."],["Strap and saw cut.","Band und Sägeschnitt."],["Beam with a toned cut end.","Balken mit getöntem Schnittende."],["White beam on black bearers.","Weißer Balken auf schwarzen Lagern."]],["True length, depth and width.","Wahre Länge, Höhe und Breite."],["Adze marks and peg holes.","Beilspuren und Holznagellöcher."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all body beam W y/12 0 2565,100,0,2565,100 2565,340,0,2565,100
all sawn beam L y/12 1 5165,100,0,35,100 5165,340,0,35,100
50/100/200 seat-left bearer-left L y/12 2 1050,0,0,82,300 1050,100,0,82,300
500 seat-left bearer-left K y/12 2 1050,0,0,82,300 1050,100,0,82,300
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    if s in ("50","100"):
        k.box("strap","beam","black",(2.6,.22,0),(.04,.244,.204),material=M[2],weights=[("beam",.5),("bearer-left",.5)])
        k.el("strap","beam",P([(2.58,.098),(2.62,.098),(2.62,.342),(2.58,.342)]),"black",z=.102)
        k.fr("strap","beam",P([(-.102,.098),(.102,.098),(.102,.342),(-.102,.342)]),"black",z=2.62)
        k.pl("strap","beam",P([(2.58,-.102),(2.62,-.102),(2.62,.102),(2.58,.102)]),"black",z=.342)
    if s=="50":
        stroke(k,"check","beam","K",M[0],"900,250,101,5 1500,262,101,0")
        k.el("stain","beam",S([(1.9,.27),(2.2,.28),(2.3,.19),(2.0,.15)],.12),"tone-light",role="texture",z=.101)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
```

Commands (`BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)`, `D="$K/🗑️generated/manga"`, `F` = the `folder` of the row in `K/assign.json`):

```
python3 "$K/slot.py" python3 "$K/🧰️manga/run.py" --draft "$D" <slug>       # author a draft: $D/<slug>.json
python3 "$K/slot.py" $BUN "$T2/🧰️styled-model-preview.ts" --asset <slug> --style manga --scale <N> --out "$D" --rendition "$D/<slug>.json" [--pose ID | --clip ID --t S]
python3 "$K/slot.py" $BUN "$T2/🧰️manga/look.ts" --asset "$F/<slug>" --scales 50,100,200,500 --rendition "$D/<slug>.json"
python3 "$K/slot.py" python3 "$K/🧰️manga/run.py" <slug>                    # final: writes S/🗂️catalog/$F/<slug>/🎭️styles/manga/🔣️.json
python3 "$K/slot.py" $BUN "$T2/🧰️check-styles-all.ts" --style manga --asset <slug>
python3 "$K/slot.py" $BUN "$T2/🧰️check-volumes.ts" --style manga --asset <slug>
python3 "$K/slot.py" $BUN "$K/publish.ts" <slug>                             # registers the style (verified: `manifest row replaced`, then check-styles-all reports problems 0)
sh "$K/🧰️manga/review.sh" <F> <slug> checks | poses <pose> <clip> <t> | sheets "50 100 200 500" | inked   # final sheets of the published file into $D/review/<slug>/ (each step stays under three minutes)
```

Proof of the runner: the unchanged sibling sheets `used-floor-lamp`, `reclaimed-oak-beam` and `used-backrest-park-bench`, run from `K/🧰️manga` with `--draft`, gave files byte-identical to their published renditions, and the runner's output equals that of `T2/🧰️manga/author.py --draft` for `used-trumpet` and `used-towel-radiator`. The rig facts are cached by the tool in `T2/🗑️generated/manga/eval/<slug>.json`.

The preview prints validators, envelopes and silhouette deviations and writes `$D/manga/<slug>-s<N>-contact.png` (3D from four cameras and the silhouette overlays). `look.ts` prints schema, issues and envelopes and writes the real inked drawing of the three views plus two axonometrics to `T2/🗑️generated/manga/look/<slug>-<N>[-pose].png`: use it to judge the 2D. Both checks read only the catalog, so iterate on drafts and write the catalog once. Delete `$D/<slug>.json`, `$D/manga/<slug>-*` and `T2/🗑️generated/manga/look/<slug>-*` when the asset is done. `run.py` refuses a catalog write for a slug that is not in `assign.json`.

## 5. Siblings to learn from (sheets in `T2/🧰️manga/<slug>.py`, chosen from their 1:50 contact sheets)

- **reclaimed-components**: `reclaimed-roof-tile-pallet` (ranks of thin pieces standing on edge on a pallet: black tops, toned ends, 230 parts falling to 74 at 1:200; for slates, panels, cladding slabs); `reclaimed-parquet-crate` (slatted crate on a pallet between black rack posts; for crates, glazing rack); `reclaimed-sandstone-window-surround` (heavy white pieces on packers with chips as short black strokes and a separate handling frame; for radiator, bathtub, stove, doors and windows on rests).
- **used-household-objects**: `used-high-chair` (raked slender timber at true section, one black stretcher, mat underneath; for ironing board, rocking horse); `used-bentwood-dining-chairs` (bent tubes as chains of straight round segments, black seat discs; for clothes airer, kids bicycle, balcony chairs); `used-floor-lamp` (the smallest clean `PLATES` sheet: scale limits per row, chained cable with a white tape band).
- **used-park-objects**: `used-bicycle-shelter` (posts, braces, roof sheets with black seams, hoops and a bicycle from thin strokes; for pergola, pavilion, fences, barrier); `used-recycling-bin-cluster` (tapered toned bodies between black posts, scratch as three strokes, one stray bottle; for compost bins, raised bed, charging pillar, cart); `used-backrest-park-bench` (replacement plank as another material, rust foot, sticker, buried footings; `figure()` mixing a table with hand loops).
- **used-instruments**: `used-trumpet` (white round tubing with black bell inside, every slide and piston on its own bone, black case with white lid; for all brass and woodwind); `used-electric-guitar-and-combo` (flat body on a black tripod, cabinet with black grille and control strip, cable on the floor; for PA, mixer, turntables, flight cases, stands).
- **used-hvac-components**: `used-air-water-heat-pump-monobloc` (white cabinet on a pallet, toned service panel, fan guard as a ring of chained black segments, toned blades on the fan bone; for outdoor unit, dry cooler, chiller, roof fan, AHU); `used-panel-radiator-pallet` (strapped stack of sheet panels with black slots on one face; for duct stack, collector and module pallets, silencer); `used-steel-pipe-rack` (long round stock on a white cantilever rack, black pipe ends; for spiral ducts, flue sections, gutter bundle).

## 6. Pitfalls

- A `limits` token is an exact list: a row marked `100` is drawn only at 1:100 (the heat pump's coil fins are missing at 1:50 for that reason). Write `50/100`.
- `S` bulges by `bulge × chord` outwards: a 0.3 m chord with bulge 0.3 left the envelope by 9.6 %. Keep scallops well inside and read the envelope line after every build.
- Typed `y` is above the ground; `plates` adds the lift. Bone origins printed by `--facts` are rest positions, not offsets you add.
- An exponent-12 loft rounds the corners of its section (about 5 % of each half width, clearly visible on a 480 by 1000 mm plate lofted through its thickness), never its end caps: loft a board or plate along its long axis and the face stays sharp (`z/12` for pallet boards), or use `k.box` plus one `P` rectangle per view (`slab` in `used-gasketed-plate-exchanger.py`, verified in poses). A loft with more than two sections or a shifting centre line overshoots or tilts its caps in 3D only: keep two sections on a straight axis.
- A part drawn only in 2D or only in 3D breaks the silhouette match unless it lies inside the outline; add both, with the same id.
- Paint order in poses comes from rest depth: give `z` the part's true nearest coordinate per view, never a manual top value; a stroke on a surface sits 1 mm proud of it. On a leaning body the largest x or y of a whole part is not its order (a glint high on a leaning pane falls under the pane): type such parts in the frame of their bone with `k.limb(id, bone, swatch, sections (u, v, w, half v, half w), e=, z=, material=)` and `k.cone(..., local=True)` (both verified) and order front and plan by depth in that frame, as `leans`, `mark` and `depth` in `reclaimed-roof-window.py` do.
- The 3D shadow faces +x and +z are not seen in the side elevation (it looks at −z): a shadow plate on the +x/+z corner shows in the front view and in 3D only; for a black in the elevation use an under side or a plate that wraps the +x edge on both z sides (the rim shadow of `reclaimed-washbasin`).
- A pose or clip preview overwrites the default contact sheet of that scale: look at it before the next run. Chrome sometimes writes no PNG under load: rerun that one command.
- The slot limiter may wait minutes; never start a second copy of a waiting command.
- The published file of a sibling can differ from what its sheet produces (`used-trumpet`, `used-towel-radiator` were edited later): learn from sheets and previews, do not diff against them.
- `VOLUME_ONLY=SCALES` in the siblings is harmless but not needed here: every new asset draws all four scales.
- A realistic file that changes later invalidates the envelope: `run.py` rebuilds the facts on its own, then rerun the checks.
- A long row of equal parts (pickets, slats): type the centres as a tuple and call `profile` in a loop, one part per member with a numbered id (`K/🧰️manga/used-picket-playground-fence.py`); the count then exceeds the guide at 1:100 and 1:200, say so in the report. Parts on a revolute bone (a gate) typed in rest-pose world millimetres swing correctly in poses and clips (verified with `in-use` and `gate-swing`).
- At 1:500 many siblings kept too many parts (12–74); the rule is 3–12 shapes per view and 4–20 solids: merge.
- **No view may be one black blob** (review finding on `used-french-horn` and `reclaimed-facade-element`): when dark parts overlap in a view or an axonometric, part them with a white rim, trim or light plane at the minimum white width of the scale (30 / 55 / 90 mm), in 2D and 3D alike. Look at front, plan and the back axonometric at every scale, not only at the elevation.
- **Never build one surface from crossing solids with coplanar faces** (an octagonal plinth as four turned boxes): their edges print across each other in the axonometrics and flicker in 3D. Use one extrusion (`k.m.ext(…, "top", OUTLINE, …)`), as `used-park-pavilion` does.
- The shared preview works on assets with plants again (fixed 2026-12-24); no private copy is needed. Under load the renderer can die with exit 241 and leave no PNG: rerun that one command.
- **Foliage recipe** (accepted look on `used-pergola`, helpers `lobe`, `mass`, `bloom`, `leaf`, `group` in `K/🧰️manga/used-pergola.py`): a mass is 3 to 7 hand-placed ellipsoids `k.ball(id, bone, swatch, centre, radii, material=, role=)` (verified) whose height is at least 0.7 of their width, drawn in each view as `E(cx, cy, rx, ry)` (verified with `k.el | k.fr | k.pl`) of role `texture` at one paint depth (the nearest lobe of the mass); under them a black copy of every lobe grown by the body pen (10, 18, 30, 60 mm at 1:50 to 1:500), 2D only, draws the one scalloped outline with cusps, and a black copy moved ahead, down and left, in 2D and 3D, is the underside; black cones under the mass are its jagged edge; leaves are pointed five-section lofts in groups of three, the last one black.
- Since 2026-12-23 23:30 the 3D contact sheet is drawn through the product path with the manga pens; texture solids (glints, rust runs) that older sheets lacked at 1:100 and coarser are visible now.
