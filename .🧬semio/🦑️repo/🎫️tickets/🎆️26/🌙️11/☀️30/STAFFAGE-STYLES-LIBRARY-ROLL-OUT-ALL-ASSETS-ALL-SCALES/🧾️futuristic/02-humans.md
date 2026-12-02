# 🧾️ Futuristic · Chunk 02-humans (worker futuristic-c)

Five renditions, each with `representations` and `volumes` at 1:50, 1:100, 1:200 and 1:500, written new:
`S/🗂️catalog/👤️humans/{cyclist, dancer, doctor-with-clipboard, e-scooter-rider, elderly-person-knitting}/🎭️styles/futuristic/🔣️.json`.

## Method

- One hand-written script of literal numbers per asset, one function per scale: `T2/🧰️futuristic/{cyclist, dancer, doctor-with-clipboard, e-scooter-rider, elderly-person-knitting}.py` (`python3 <slug>.py` rewrites the four scales of that asset).
- Bench `T2/🧰️futuristic/bench_c.py`: every part is written once in the rest frame of its bone and stands as the same solid in the 3D body and in the three drawings: a plate cut in the bone plane (`extrude` xy ↔ shape with `solid` `extruded` sweep `w`), a slab cut across the bone (sweep `v`), a bar along the bone (sweep `u`), a faceted limb (octagonal tapered `extrude` segments ↔ `revolved` shape, also about a parallel axis for the companion shard) and a light ring (`revolve` ↔ annulus path in the elevation, extruded disc in front and plan). So the 2D and the 3D of a scale are one figure in every pose and clip, and every view turns rightly with its bone (arabesque, pedalling, standing up).
- Paint order per view is the nearest point of the part at rest; far limbs are one navy step darker in the side elevation (not at 1:500).
- Scale rules `T2/🎚️futuristic-scale-rules.md` followed: plate / panel / module / glyph level, smallest features, figure pens (0.13/0.09, 0.11/0.08, 0.09/0.07, 0.08/0.06), human signature (visor helmet, chevron → node → none, companion shard down to 1:200), bones of the realistic representation of the scale only.
- Tools: `🔎️inspect-c.ts` + `brief.sh` (frames, realistic extents per bone and scale), `🔭️look-c.ts` + `look.sh` (contact sheet through the real depiction, two axonometric views, silhouettes, validators, envelopes; any scale, pose or clip).

## Result (`🧰️futuristic/🧰️check.ts --poses`: schema ok, `validateRendition` no issue for all five)

Counts are 2D shapes per view (the same in elevation, front and plan) / 3D solids. Envelope = 3D at rest against the realistic body of the same scale (ahead / up / left); 2D = worst view in the default pose. Silhouette 3D against 2D is 0.0 % in every view at every scale (one definition), except cyclist 1:200 0.4 %.

| Asset | 1:50 | 1:100 | 1:200 | 1:500 | 3D envelope worst axis (50 / 100 / 200 / 500) | 2D envelope worst view | Worst pose (2D) |
|---|---|---|---|---|---|---|---|
| cyclist | 102 / 118 | 57 / 71 | 36 / 39 | 27 / 27 | 0.5 / 0.8 / 2.3 / 1.3 % | 0.5 / 0.8 / 1.9 / 1.2 % | 1.9 % |
| dancer | 73 / 91 | 37 / 51 | 23 / 28 | 16 / 16 | 1.5 / 1.1 / 1.3 / 0.4 % | 1.1 / 1.5 / 1.9 / 3.1 % | 8.2 % (`releve-first`, plan) |
| doctor-with-clipboard | 82 / 96 | 36 / 46 | 23 / 26 | 14 / 14 | 1.7 / 2.6 / 1.0 / 1.5 % | 1.0 / 0.7 / 1.4 / 1.5 % | 1.5 % |
| e-scooter-rider | 89 / 105 | 47 / 61 | 31 / 34 | 24 / 24 | 0.5 / 1.0 / 0.5 / 0.5 % | 2.4 / 1.1 / 0.7 / 0.1 % | 2.4 % |
| elderly-person-knitting | 78 / 94 | 44 / 60 | 27 / 31 | 18 / 18 | 0.2 / 0.1 / 0.0 / 0.0 % | 0.3 / 0.4 / 0.5 / 1.2 % | 4.0 % (`standing`, plan) |

Poses and clips looked at or measured beyond the default pose: doctor `talking-to-patient`, `look-up-and-talk` 1.2 s; dancer `passe-releve`, `pirouette` 1.3 s, `plies-and-rises` 2 s; scooter `kicking-off`, `waiting-foot-down`, `kick-start` 1.5 s; elder `reaching-for-yarn`, `standing`, `stand-up` 3 s; cyclist `dismounted-astride`, `pedal-cycle` 1.3 s, `dismount` 1.2 s. Nothing detaches; validators clean in each.

## What was built

- **doctor-with-clipboard**: a medic in a plated long coat: skirt panels on the thigh bones with a cyan hem light, waist ring over a belt seam, chest shell with breast plate, magenta chevron, cyan scanner yoke and white scanner node (the stethoscope), high collar, three-tier visor helmet, pauldrons, gauntlets, hands of palm, thumb, index and finger block on the finger bones, a holographic data slate with pane, light bar and light lines on the clipboard bone, a light stylus, companion shard. 1:100 one shell per part; 1:200 modules with belt band, chest node, hologram slate; 1:500 helmet octagon with visor band, V trunk, coat plates, limbs, slate.
- **dancer**: slim kinetic suit: hip shells, raised thigh plates on a dark under-suit, greaves with shin light, shoes and toe caps on magenta soles, shorts under a glowing belt, hem, waist and chest shells, chevron and chest seams, bracers, hands with index and finger block on the `fingers` bone, three-tier helmet with visor under a cyan halo band (the headband), arm display (the armband pouch), companion shard. The toe cap stays its own module down to 1:500 so the relevé bends.
- **e-scooter-rider**: scooter of chamfered plates (deck with cyan edge light, fender with magenta tail light, neck plate, fork crown and blades, stem of three shaft plates on a dark core with a cyan light line, white head light, display, bar-end lights, light-ring wheels with rotor and magenta hub) and a rider in a plated jacket with a cyan reflector seam, a domed helmet with crest over a visor, fist gloves, cyan trouser clips, companion shard.
- **elderly-person-knitting**: seated elder in a plated cardigan suit with a top-knot helmet and a visor for the glasses, flat hands, two light needles, a scan-lined hologram pane as the knitting and a hologram orb as the yarn ball; bench of two strut frames with hovering cyan light bars (the stretchers), chamfered seat slab with cyan edge light, split back shield with a lit slot.
- **cyclist**: step-through bicycle of strut plates (down, seat, head tube, stem, fork, stays, chain guard with cyan line, faceted fenders of five and six segments, carrier deck with magenta tail lamp, stepped saddle, bar with bar-end lights, cranks, pedals, light-ring wheels with rotor and magenta hub) and a rider with a cyan reflector band across the jacket, a domed helmet with three cyan vent lights, fist gloves, companion shard.

## Open issues

- **Stepped, not sloped**: a part is a prism in one bone plane, so it is chamfered in the view of its profile and a rectangle in the other two; helmets and chests get their chamfer in the other views from tiers (three at 1:50, two at 1:100). Plans of trunks and skirts are therefore boxier than the approval adult, and revolved limbs are circles in plan (as the approval arms are).
- **Dancer, non-default poses**: 2D envelope up to 8.2 % against the realistic drawing in the plan of `releve-first` (arms overhead, a plan extent of about 0.4 m; the realistic drawing there is flat shapes, the rendition true solids). Default pose and 3D rest envelope are inside 3.1 %.
- **Finger bones at 1:50 (doctor)**: the rendition uses thumb, index and middle finger bones that the realistic 1:50 volume uses but the realistic 1:50 drawing does not; they evaluate and pose correctly.
- **Shape counts at 1:500** (14–27) are above the 8–18 % guide for the assets that carry a vehicle or a bench, close to the realistic counts of that scale (17–48).
- **Widening at 1:500**: scooter stem 0.08 m and bicycle struts 0.07 m instead of the 0.125 m limit, to keep the vehicles readable; wheel rings are 0.125 m wide.
- **Magenta beyond the accent at 1:50/1:100**: tail light of the scooter (1:50) and tail lamp of the bicycle (1:50, 1:100) besides chevron, soles, hubs and comm nodes.
- **Preview**: no emissive and no style outline width in the axonometric preview; the 2D sheets are the real depiction.
- **Manifest**: the rows of the five assets must list `futuristic` (coordinator). No registry change needed.
