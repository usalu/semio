# 📻️ Retro Style Notes: Used and Reclaimed

For every retro modeller of this ticket. Canon stays binding: `T1/🎨️style-guide.md`, `T2/🎚️retro-scale-rules.md`, registry `S/🗂️catalog/🎭️styles/retro/🔣️.json`. Paths as in `K/styles-brief.md`.
**Finding:** all 125 published used/reclaimed siblings are drawn with `T2/🧰️retro/retro_c_kit.py` (`Fig`: one hand-set part = 2D shape in three views + 3D solid), not with `board.py` (`Atelier`/`Bench`, used by the approval set, people, trees). Use the kit for boxy/technical parts so the hand matches; `board.py` only where 2D and 3D must differ.
Looked at (preview + print proof): best are `used-park-lantern` (turned profiles, three inks, one odd pane), `used-buffer-storage-tank` (big masses, mustard seams), `used-bicycle-shelter`, `used-trumpet`; plain but correct: `used-folding-bookcase-ladder`, `reclaimed-cast-iron-column`, `used-bathtub`.

## 1. Palette by material (swatch id, tone)

Tones are fixed per swatch (kit sets them): `cream` 0.92 · `mustard`/`mustard-flat` 0.68 · `burnt-orange`/`burnt-orange-flat` 0.5 · `teal`/`teal-flat` 0.4 · `brown-black` 0.1. Nothing else exists (`style-swatch-unknown`).
`-flat` is the default: siblings use only `-flat`, `cream`, `brown-black` (0 treated shapes). The treated twin (`teal`, `mustard`, `burnt-orange`: halftone 0.4 mm + 0.22 mm misregister) is allowed for at most the one biggest mass whose smallest extent in all three views is ≥ 3 mm on paper (≥ 0.15 m at 1:50, 0.3 m at 1:100, 0.6 m at 1:200, 1.5 m at 1:500): a tank shell, a cabinet, a boiler jacket. One variant per part in all views and in 3D.

| Material | Swatch | Sibling example |
|---|---|---|
| Old timber | alternate `mustard-flat` / `burnt-orange-flat` board by board; bearers `burnt-orange-flat` with `mustard-flat` chocks/feet; fresh break or new plank `cream` | ladder shelves `"mustard-flat" if i%2 else "burnt-orange-flat"`; pallet runners/decks |
| Rusty steel, cast iron | `burnt-orange-flat`; heavy rust, shoes, studs `brown-black` | `post-plate` `steel-rusted`; bench `shoe-*` `cast-iron-rusted` |
| Painted steel, primed, cast painted | `teal-flat` mass; second colour `mustard-flat` (rails, mouldings), fittings `burnt-orange-flat`; white lacquer `cream` | column shaft teal, base/capital mustard; `handrail-yellow` mustard; radiator panels cream |
| Zinc, galvanised, stainless, chrome | `teal-flat` for the carrier, `mustard-flat` for small fittings and highlights (never grey: there is none) | `post-column` `galv-weathered` teal; towel rails teal with rails `[2,8,14]` mustard as the chrome glint |
| Aluminium | `mustard-flat` (bare, oxidised) or `teal-flat` (painted, cast); spun/polished `cream` | `roof-purlin` mustard, `roof-bar` teal, `straight-mute` cream |
| Glass, polycarbonate, mirror | `cream` pane (role `detail` so it keeps a key line); the one replaced pane `mustard-flat`; mirror, dark glass `teal-flat` | lantern `glazed-pane-*`: `"cream" if i!=2 else "mustard-flat"`; wardrobe mirror teal |
| Stone, concrete, mortar | `cream`; granite, brick, clay tile `burnt-orange-flat` with every 4th `mustard-flat` | `precast-foot`; tiles `"burnt-orange-flat" if k%4 else "mustard-flat"` |
| Ceramic, enamel | `cream` face, `teal-flat` outer shell or underside | bath: rim/ends cream, `sloping-side-*` teal |
| Brass, lacquer, bronze | `mustard-flat`; worn-through `burnt-orange-flat`; nickel, silver, pearl `cream` | trumpet tubing mustard, `casing-*` `brass-worn` burnt orange, mouthpiece cream |
| Sheet metal, casings | `teal-flat` or `cream` box, `mustard-flat` grille/flutes, `burnt-orange-flat` feet | radiator `grille-*`, `pressed-flute-*` mustard |
| Plastics, rubber | rubber, PVC, cable, black ABS `brown-black`; coloured cases alternate `teal-flat` / `burnt-orange-flat` with `mustard-flat` lid; bottles `cream` | `rubber-pad-*`, drum `*-road-shell` |
| Fabric, straps | blanket `burnt-orange-flat` or `teal-flat` with `mustard-flat` seams; plush `teal-flat`; lashing `burnt-orange-flat` or `teal-flat`; fleece, paper `cream` | `quilted-moving-blanket`, tile `…-band-*` (`pet-strap`, teal), `rolled-insulation` |
| Plants, moss | `teal-flat` (crowns of the canon: `teal`/`mustard` treated discs) | `panel-*-moss` |
| People | never part of an asset (loads at anchors). Canon figure for reference only: `cream` skin, `burnt-orange` wedge torso, `teal` legs, `brown-black` hair/shoes | `standing-adult.py` |

Colour jobs: brown-black = structure and rubber, teal + burnt orange = the two big masses, mustard = accent, cream = highlight/pale material. Touching parts must differ in swatch (unlit 3D has no shading); 3–4 inks at 1:50/1:100, 3 at 1:200, 2–3 at 1:500.

## 2. Traces of use (a motif, never noise; each is a real part with its own id, bone and material of the asset)

| Trace | How | Literal sibling line | 50 / 100 / 200 / 500 |
|---|---|---|---|
| Rust | thin burnt-orange strokes or a plate 1–3 mm proud of the surface; big bloom may carry `hatch="shade"` | `f.path("shaft-patina-"+str(i),"column",[(x,y,-.074,.003),(x+.062,y+.005,-.075,.003),(x+.141,y+.003,-.074,.003)],"burnt-orange-flat","cast-iron-rusted",1.19)` | 3 / 2 / 0 / 0; `shade` only ≥ 3 mm on paper, 1:50 and 1:100 |
| Chip, flaking enamel or paint | small bead or wedge in the colour below (rust under enamel, cream under paint) | `f.orb("rust-chip-"+str(i),"tub",world(a,-.020,z),(.004,.012,.007),"burnt-orange-flat","rust-chip",1.69)` | 3 / 2 / 1 enlarged / 0 |
| Broken edge, missing piece | cut the part short and show the raw material | shelf 2: `far=-.243 if i==2 else -.268` + `f.slab("exposed-wood",…,-.267,-.243,"cream","pine-raw",2.20)` | yes / yes / yes / no |
| Patch, replaced part | the one part in the other ink | pane 2 `mustard-flat`; `replacement-knob` burnt orange; fresh plank cream | keep to 1:200; at 1:500 only if ≥ 100 mm |
| Dent, sag | bend the hand-set stations | goal mesh `dent=.05*(1-min(1,abs(z-.65)/1.5))`, midpoint `(-1.17-dent,.96,z,.007)` | all scales if ≥ smallest feature |
| Moss | flat teal lobe on the weather side | `f.board(b+"-moss",b,[(-.026,-.32),(.10,-.29),(.072,-.20),(.014,-.15),(-.026,-.11)],.015,.022,"teal-flat","moss-litter",1.25)` on panels 0, 1, 3 | yes / yes / no / no |
| Scratch, tag, sticker | open-looking thin bar, `slender=True`; sticker as a cream plate | `f.path("paint-tag-"+str(j),"back-upper",[…],"teal-flat","spray-paint",2.55,slender=True)`; `peeling-sticker` only `if s<=100` | 1:50, 1:100 only |

Smallest drawn feature 10 / 30 / 50 / 100 mm real: enlarge a kept trace to that size, halve the count per rung, name both in `decisions`.

## 3. Shape language inside the envelope

Tolerance is 0.1 per view and axis against the realistic drawing and body of the same scale (`style-envelope`); siblings stay within 0.0–0.5 %, so keep the outer box and work inside it:
- **Taper everything that carries** (thick at the joint, about one third thinner at the tip): legs, posts, masts as `turned` profiles (`tapered-shaft`: `(1.044,.057),(3.48,.044)`), ladder stiles as raked wedges, never parallel sausages. Thicken inwards only.
- **Boxes get cut corners and wedges**: chamfer 4–8 mm in the outline (`foil-front`: `(l,.078),(l+.004,.074)…`), boxy lofts with exponent 5–14 (`stack(...,14)` reads square, 2 round), lids and hoods as trapezoids, feet splayed.
- **Round things are lathe work**: stations with a bead, a waist and a flare (lantern `cast-base`, `bell-capital`); dished ends by 4–10 knuckle stations.
- **Colour blocking is the character**: alternate inks over repeated parts (boards, cases, tiles, panes), one mustard accent kept down to 1:200, cream highlight on the lit part. Hidden parts are drawn in all three views (a pose reveals them).
- 3D: unlit spot colours, no outline; `revolve` tapers, `extrude` plates, boxy `loft`, `ellipsoid` beads; capsule only with two radii.

## 4. Library and paths (tested 2026-12-23 on `used-park-lantern`, catalog untouched)

Study sheet and script (one line each; rebuild the study through the slot whenever the realistic file changed, otherwise `engine.cached` starts `repo tools exec` itself, outside the slot):

```
mkdir -p "$K/🗑️generated/retro/study"; python3 "$K/slot.py" $BUN "$T2/🧰️retro/retro-c-study.ts" "<folder>/<slug>" "$K/🗑️generated/retro/study/study-<slug>.json"
python3 "$K/🧰️retro/<slug>.py"      # writes S/🗂️catalog/<folder>/<slug>/🎭️styles/retro/🔣️.json; dry run: STAFFAGE_STYLE_OUT="$K/🗑️generated/retro/try" python3 … then preview with --rendition <that file>
```

Head of `K/🧰️retro/<slug>.py` (globs avoid retyping emoji):

```python
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc, bez, blob, taper, fair, turn
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-23"
```

`Fig(slug, folder, scale, pen=None)` with `folder` = `"<category>/<slug>"`, `scale` an int. Coordinates are rest-pose world metres: x ahead, y up, z left. `z` (after material) is the paint order at rest, one number or a tuple `(elevation, front, plan)`. Common keywords: `role="body"`, `views=VIEWS`, `d3=True`, `hatch=`, `pen=`, `tone=`, `slender=True` (lofts).
- `turned(id, bone, profile, swatch, material, z, flat=None)`: half profile `(along, radius)` in the bone frame, lathe about the bone.
- `stack(id, bone, sections, swatch, material, z, zc=0.0, fine=1)`: level sections `(height, centre ahead, half depth, half width, squareness)`: posts, boxes, cylinders standing.
- `run(id, bone, sections, swatch, material, z, zc=0.0, fine=1)`: upright sections `(ahead, centre height, half height, half width, squareness)`: lying tanks, beams.
- `limb(id, bone, sections, …, fine=1)`: `(along, normal, half depth, half width, squareness[, lateral])` in the bone frame.
- `path(id, bone, stations, swatch, material, z, n=2)`: bar through `(x, y, z, radius)`: tubes, straps, wires (`n` 4–5 squares it).
- `slab(id, bone, profile, z0, z1, swatch, material, z, world=True)`: side outline `(ahead, up)` swept between two lateral positions.
- `board(id, bone, profile, v0, v1, swatch, material, z)`: outline `(along, lateral)` of the bone swept along its normal: lids, panels, doors on hinges.
- `wheel(id, bone, r_out, r_in, z0, z1, swatch, material, z, n=28)`; `orb(id, bone, centre, radii, swatch, material, z, rotation=None, steps=7)`. 2D only: `flat(views, id, bone, points, swatch, z, role="detail", closed=True, world=True)`. 3D only: `ball(id, bone, centre, radii, swatch, material, role="detail", rotation=None)`, `rod(id, bone, p0, p1, r0, r1, swatch, material, role="detail")`, `plate(id, bone, plane, profile, a, b, swatch, material, role="body", rotation=None, pivot=(0,0,0))`.
- Low level: `section(bone, centre, rx, ry, n, xa, ya)` + `_loft(id, bone, sections, swatch, material, z, role, views, d3, kw)` for sections in any direction (lantern panes, bath sides).
- `write(drawn, modelled, notes=None)`: both are `decisions((en,de) essence, proportions, simplified, omitted)`; `notes={"en","de"}` at the first scale written. Sets only this scale, `validRange` from the asset. Never pass `drawn=None` here: every scale has a drawing.

`board.py` (same folder; `import board`): rest sheet by `python3 "$K/slot.py" $BUN "$T2/🧰️retro/rest.ts" "<folder>/<slug>"`, which writes `T2/🗑️generated/retro/rest/<slug>.json` (where `board.STUDY` looks); move it to `K/🗑️generated/retro/rest/` and set `board.STUDY = next(K.glob("*generated")) / "retro" / "rest"`, `board.CREATED = "2026-12-23"`. It has no dry-run switch (`write()` goes to the catalog).
- `Atelier(asset, folder, scale, pen=None)`: `poly(views, id, bone, points, swatch, z, world=True, closed=True)`, `turned(views, id, bone, profile, swatch, z, flat=1.0)`, `slab(views, id, bone, points, z0, z1, swatch, z, world=True)`, `loft(views, id, bone, sections, swatch, z, world=True)`, `write(decisions, notes=None)`; `views` is a string like `"elevation front plan"`. `Bench(asset, folder, scale)`: `ball(id, bone, centre, radii, swatch, material, role="body", rotation=None)`, `block(id, bone, centre, size, radius, …)`, `rod(id, bone, p0, p1, r0, r1, …)`, `lathe(id, bone, p0, p1, profile, …)`, `lathe_local(…)`, `turned(id, bone, profile, swatch, material, role="body", flat=None)`, `plate(id, bone, plane, profile, a, b, swatch, material, role="body", taper=None, holes=None, rotation=None, pivot=(0,0,0), at=None)`, `plate_local(…)`, `along(id, bone, sections, swatch, material, role="body", z=0.0, fine=1)`, `upright(…)`, `soft(id, bone, sections, …)`, `write(decisions, notes=None)`.
- Shared curves: `arc(cx, cy, rx, ry, a0=0, a1=360, n=28)`, `bez(p0, c1, c2, p3, n=10, last=False)`, `blob(ctrl, n=7, tension=0.5)`, `taper(length, r0, r1, head=True, tail=False, start=0.0)`, `fair(stations, fine)`, `turn(axis, deg)`, `facing(normal, along)` (board), `mirror`, `flip`.

**Helpers in `K/🧰️retro/`:** `look.sh` (dry run and preview), `proof.sh` (writes to the catalog, 2D print proof), `finish.sh` (six final sheets, publish, checks). Run `proof.sh <slug>` once more after `finish.sh`, so the 2D proof PNG stays in `K/🗑️generated/retro/<slug>/proof/` for the coordinator's review.
**Side elevation is seen from −z:** a part's elevation order is its smallest z (the nearest to −z wins); front: largest x; plan: largest y.

## 5. Scale ladder (targets from good siblings, shapes per view = solids)

| | 1:50 | 1:100 | 1:200 | 1:500 |
|---|---|---|---|---|
| Smallest feature / thinnest carrier (real) | 10 mm / as drawn | 30 / 20 mm | 50 / 36 mm | 100 / 80 mm |
| Profile stations (lathe) / curve points | 10–18 / 28 | 8–10 / 20–24 | 6–8 / 12–16 | 4–6 / 8–10 |
| `used-park-lantern` · `reclaimed-cast-iron-column` | 37 · 24 | 34 · 23 | 29 · 20 | 24 · 19 |
| `used-buffer-storage-tank` · `used-bathtub` | 36 · 35 | 36 · 32 | 33 · 29 | 32 · 26 |
| `used-folding-bookcase-ladder` · `used-backrest-park-bench` | 38 · 43 | 34 · 38 | 26 · 23 | 15 · 21 |
| `used-bicycle-shelter` · `reclaimed-steel-stair` | 89 · 59 | 75 · 53 | 64 · 43 | 52 · 41 |
| `used-drum-kit` · `used-panel-radiator-pallet` | 163 · 198 | 153 · 150 | 135 · 113 | 125 · (3D only) |

The siblings thin out too little and pass one parametrised function over four scales. Here every scale is its own function with its own numbers: aim for 60–75 % / 30–45 % / 10–25 % of the 1:50 count as the scale rules ask, merge rigid neighbours of one ink, thicken carriers to the minimum (same number in 2D and 3D), and a small object at 1:500 is 3–8 filled, slightly widened shapes with a matching body.

## 6. Validator pitfalls

| Symptom | Cause and fix |
|---|---|
| `style-swatch-unknown`, kit exits "unknown bone, material or swatch" | only the eight registry ids; `material` must be an id of the asset's `materials` (read `K/reports/<slug>.md`); a bone the realistic scale no longer draws: hang the part on its parent |
| `style-envelope` (> 10 %) | measured per view and per axis against the same scale; widen 1:500 only inside the widening the realistic 1:500 already states; never thicken outwards |
| Silhouette deviation > 5 % | a part missing in one view or drawn 2D-only (`d3=False`) or 3D-only; kit parts are both at once (siblings 0.0–0.5 %); also check one pose and one clip: hidden parts must exist in every view |
| Wrong paint order in a pose | `z` is the authored order at rest; shapes of different bones swap only when their real depth reverses. Give every part its own bone and a `z` that is true per view: tuple `(elevation, front, plan)` or fix one view afterwards (`for sh in f.views["plan"]: if sh["id"].startswith("panel-"): sh["z"]+=1`). Plan: higher part = higher z |
| Body below ground / floating | preview line "3D envelope rest y" must start at 0.000 (the tank at 1:200 sits at −0.004 because a foot disc grew): lengthen or shift thickened feet to y = 0 |
| Cream part vanishes on cream paper | role `body` has no key line in solid views: give cream parts that border paper `role="detail"`; `texture` = colour only, gone in line views |
| Line views empty or clogged | `penMm` is paper mm. Sibling values (`pen=.004`…`.026`) print as hairlines: do not copy them. Leave `pen=None` (registry 0.28/0.26/0.23/0.2) for assets ≥ 20 mm on paper; smaller: 0.13 at 1:50, 0.1 under 10 mm, 0.07 under 4 mm, same value for the whole asset |
| Freckles, torn small parts | treated swatch on a part under 3 mm: use the `-flat` twin |
| `volume-profile-*`, `volume-loft-fold`, `volume-size` | lathe profile must not cross itself or the axis (kit closes hollow rings itself); loft sections in order without folding back; no solid thinner than the scale's feature unless `slender=True` or role `detail` |
| `style-range-invalid`, `style-volumes-mismatch`, `manifest-styles-mismatch` | kit copies `validRange`; write all four scales in 2D and 3D; the manifest row comes from `publish.ts <slug>` |
| Decisions rejected or empty of meaning | four texts, en + de, per scale and per list; state what was merged, dropped, counted down and every thickening or widening with its real size (siblings reuse one text for all scales: not here) |
| Same-ink neighbours melt in 3D | change one swatch or add a brown-black shadow plate |

| Cream or detail parts missing in the 3D sheets at 1:200/1:500 while validators are clean | the engine hides solids whose role has no pen in the realistic drawing of the scale. `import own` (`K/🧰️retro/own.py`, after the `sys.path` lines) writes every solid as `body`; 2D keeps `role="detail"` for the key line. Compare the axonometric views with the 2D proof part by part |
| Furniture or frame reads as a closed box at 1:200 | keep the legs the realistic body of that scale still has, thickened to the minimum, instead of merging them into one block: the gaps carry the character |
| Bars, a vent or a panel vanish from one side in 3D | glass or infill is as thick as, or coplanar with, the bars: keep every infill at least 4 mm behind the bars on BOTH faces, and look at the back view of every scale |
| `styled-model-preview.ts` and `BodyShapeError` | fixed in the shared tool: use `finish.sh` (or `finish-serial.sh`) for every asset |
| A slab or bar prints as a stroke, or a hidden key line stays visible | `slender=True` only for bars at least 20 times as long as thick; keep a covered `detail` edge a few millimetres inside the shape that covers it |
| Thin cream legs, tubes or frames vanish in 3D | there is no outline in 3D: structure is brown-black (or teal), never cream, also when the real part is painted white; cream is for faces that border another ink |

## 7. Scripts to open (`T2/🧰️retro/<slug>.py`)

| For | Open |
|---|---|
| reclaimed-components | `reclaimed-cast-iron-column`, `reclaimed-steel-stair` (stacks: `reclaimed-roof-tile-pallet`) |
| used-household-objects | `used-folding-bookcase-ladder`, `used-bathtub` (cabinets: `used-hinged-wardrobe`) |
| used-park-objects | `used-park-lantern`, `used-bicycle-shelter` (timber: `used-backrest-park-bench`) |
| used-instruments | `used-trumpet`, `used-drum-kit` (strings in a case: `used-violin`) |
| used-hvac-components | `used-buffer-storage-tank`, `used-towel-radiator` (boxed unit: `used-wall-hung-gas-boiler`) |
| Cylinder, vessel | `used-buffer-storage-tank` (`run` with knuckles), `used-expansion-vessels` |
| Crate or pallet stack | `reclaimed-roof-tile-pallet`, `used-panel-radiator-pallet` (crate: `reclaimed-parquet-crate`) |
| Frame with glass | `used-park-lantern` (`section` + `_loft` panes), `used-park-noticeboard` |
| Fence, grid, railing | `used-football-goal` (wire `path`s), `reclaimed-steel-stair` (handrail) |
| Tubes | `used-towel-radiator`, `used-steel-pipe-rack` |
| Brass instrument | `used-trumpet` (`uturn` bows, `bell-flare`), `used-timpani-pair` |
| Folding frame | `used-folding-bookcase-ladder`, `used-beer-garden-set` |
| Machine box | `used-air-water-heat-pump-monobloc`, `used-wall-hung-gas-boiler` |

## 8. Coarse 3D check (from the coordinator's corrections)

At 1:200 and 1:500 look at the oblique 3D views, not only at front and plan: dark parts side by side merge into one black mass (give them a mustard or teal flank), closed blocks hide legs and slits, cream parts on paper vanish.
