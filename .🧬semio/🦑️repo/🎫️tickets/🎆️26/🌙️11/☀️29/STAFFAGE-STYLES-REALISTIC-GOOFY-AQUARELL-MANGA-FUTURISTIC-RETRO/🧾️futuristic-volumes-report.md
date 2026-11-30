# 🧾️ Futuristic Volumes Report

`rendition.volumes["50"]` is handcrafted for all six futuristic renditions. Every solid is written by hand in rest-pose metres on a bone of the asset, coloured by a swatch of the futuristic registry.

Root `S` = `🎓️teaching/🏛️architecture/🧍️staffage`, ticket folder `T`.

## Result

| Asset | Solids | Envelope at rest (ahead / up / left) | Silhouette 3D vs 2D (elevation / front / plan) | Worst pose or clip checked |
|---|---|---|---|---|
| street-lamp | 35 | 0.3 % / 0.0 % / 0.8 % | 0.3 % / 0.8 % / 0.8 % | 0.8 % (`lit-in-wind`, `pole-sway-in-gust` at 0.5 s) |
| cafe-chair | 18 | 1.2 % / 0.4 % / 0.1 % | 1.2 % / 0.5 % / 1.2 % | 0.3 % (`tilted-on-two-legs`, `tip-back` at 0.6 s) |
| city-car | 87 | 0.3 % / 0.0 % / 0.0 % | 0.3 % / 0.0 % / 0.3 % | 4.6 % (`hatch-open`); `bonnet-open` 1.4 %, `drive-by` at 3 s 0.3 % |
| standing-adult | 78 | 1.6 % / 0.2 % / 0.9 % | 1.9 % / 0.2 % / 1.9 % | 4.2 % (`arms-crossed`); `pointing` 1.8 %, `hands-warming` 0.7 %, `fanning` at 0.5 s 2.6 % |
| domestic-cat | 55 | 0.4 % / 0.1 % / 0.4 % | 0.4 % / 0.8 % / 0.8 % | 2.7 % (`sitting-tail-wrapped`, after the ground fix below); `walk-cycle` at 0.3 s 1.4 %, `stretch` at 1 s 0.4 % |
| apple-tree | 122 | 0.9 % / 0.4 % / 0.7 % | 0.6 % / 0.7 % / 0.7 % | 3.1 % (`gale-windfall`); `gust` at 1 s 1.2 % |

Tolerance of the style is 6 %. Kernel volume validators and the style volume validators report no issue for all six, in every pose and clip frame checked. `T/🧰️check-styles-all.ts`: 6 styles, 30 renditions, 0 problems. `T/🧰️futuristic-validate.ts`: schema and validators clean for the registry and all six renditions.

## What was built

- **street-lamp**: octagonal plinth with a cyan service band, navy sleeve split by a lit seam and a magenta band, three tapered octagonal shaft plates floating on a dark core with cyan light lines on four faces, faceted cap with a magenta beacon, 45° gusset, chamfered beam with a cyan seam, and a light blade that hovers clear of the beam (white emitter below, magenta fin above).
- **cafe-chair**: four strut legs (the front ones splayed in both directions), a faceted seat pan under a magenta edge light and a chamfered seat slab with an inset pad framed by a cyan seam, dark back posts with a split shield whose seam and slot glow cyan, and two cyan light bars hovering where the stretchers were.
- **city-car**: navy tub, flank and raised panels in three steps (quarter, door, wing) with cyan door seams, belt light and sill glow, magenta flank line, nose and tail cut at 45° in plan with wrap-around white head-light and magenta tail-light bars, intake with magenta light, one visor canopy with pillars under a two-step plated roof with a cyan roof light, mirrors. Bonnet and hatch are plates on their own bones and open. Wheels are cyan light rings on a dark tyre core, with a floating rotor, cyan spokes and a magenta hub, on the wheel bones so they roll.
- **standing-adult**: exo-suit of rigid shells with open joints: octagonal pauldrons, arm plates, gauntlets with a cyan band, hinge pins at elbow and knee, V-shaped chest shell with breast plate, cyan seams and magenta chevron, back pack with spine light, two abdomen rings around a dark core with a glowing waist seam, pelvis with magenta buckle, tapered thigh shells, shin plates with light strips, boots on magenta soles, a helmet chamfered in all three views with a wrap-around cyan visor, crest and comm nodes, hands of palm, thumb, index and finger block, and the companion shard with a magenta belt hovering at the left shoulder.
- **domestic-cat**: four trunk shells on a dark core under a cyan spine light, haunch and shoulder shields, faceted strut legs on cyan joint pins, wedge head with tapered cheeks and a cyan visor, plate ears, magenta nose, chest chevron and flank lights, five octagonal tail segments on a thin core with a hovering magenta tip.
- **apple-tree**: chamfered pad with a cyan band, octagonal trunk pylon in two plates on a dark core with light lines and a lit fork collar, eight octagonal branch struts, a crown of 18 chamfered crystals (keel, body, crown tier each; dark teal inside, hologram teal outside with a cyan belt), 14 magenta fruit gems on the crystal faces, 10 loose shards hovering at the rim, and a cyan light ring over a white core node at the top.

Emissive accents use the swatches `cyan`, `magenta` and `glow` (marked `emissive` in the registry). Panel seams are real gaps between plates over a dark or lit core.

## Changes to the 2D renditions

The 2D trunk of the standing adult was redrawn in front and plan so it agrees with the 3D body: chest, abdomen rings and pelvis are narrower, because the old chest (±0.20 m) swallowed the shoulders and the arms in 3D. Eight shapes changed (`front`: pelvis, abdomen-0, abdomen-1, chest, chest-seam-l, chest-seam-r; `plan`: pelvis, chest); the 2D atelier source was changed to match. Nothing else of the 2D drawings was touched.

## Files

| What | Where |
|---|---|
| Rendition files (`volumes["50"]` added) | `S/🗂️catalog/{👤️humans/standing-adult, 🌳️vegetation/apple-tree, 🐕️animals/domestic-cat, 🛋️furniture/cafe-chair, 🚜️vehicles/city-car, 🪑️objects/street-lamp}/🎭️styles/futuristic/🔣️.json` |
| Modelling bench (plates in side, front and plan, bone-local plates, blocks, faceted struts, turned rings) | `T/🧰️futuristic-volumes-atelier/🧰️board.ts` |
| The six hand models (literal numbers) | `T/🧰️futuristic-volumes-atelier/{🧍️standing-adult, 🌳️apple-tree, 🐈️domestic-cat, 🪑️cafe-chair, 🚗️city-car, 💡️street-lamp}.ts` |
| Writes the volumes into the rendition files (splices `volumes`, leaves the rest of the file as it is) | `bun T/🧰️futuristic-volumes-atelier.ts [asset…]` |
| Write and preview one asset | `sh T/🧰️futuristic-volumes-preview.sh <asset> [--pose id \| --clip id --t s] [--px-per-mm n]` |
| Enlarge a window of a preview | `sh T/🧰️futuristic-volumes-zoom.sh <name> <left%> <top%> <width%> <height%> <out.png>` |
| 2D redraw of the adult's trunk | `T/🧰️futuristic-volumes-redraw.py`, `T/🧰️futuristic-atelier/🧍️standing-adult.ts` |
| Rest frames and data inspection | `T/🧰️futuristic-volumes-frames.ts`, `T/🧰️futuristic-volumes-inspect.py` |
| Previews (default pose, last run) | `T/🗑️generated/styled-3d/futuristic/<asset>-contact.png` and `<asset>-{axo-front-left, axo-front-right, axo-back-left, axo-top, silhouette-elevation, silhouette-front, silhouette-plan}.png` |

## Open issues

- **Preview tool and pens**: `🧰️styled-model-preview.ts` puts the style pens on the clone; with the thin futuristic pens the print profile refuses the 1:50 drawing of the café chair (`RepresentationError: no suitable representation at 1:50`). My wrapper runs a generated copy of the tool without that line (`T/🗑️generated/futuristic-volumes-styled-preview.ts`). The shared tool itself is unchanged; the engine will meet the same refusal if it draws the styled axonometric view with the style pens.
- **Cat, `sitting-tail-wrapped`**: fixed, see "Ground fix of the cat" below.
- **Hovering parts**: the lamp blade, the chair's light bars, the cat's tail tip, the companion shard, the tree's loose shards and its light ring float free by design (the style's hover rule), against the brief's "parts overlap rather than float".
- **Tree solid count**: 122, above the typical 20–60; each crystal is three tiers so it is chamfered in height as well as in plan.
- **Stepped instead of sloped**: the car's tumblehome and lower body chamfer, and the lamp blade's crest, are steps of plates; an extrude chamfers in one plane only.
- **Not modelled**: the wire-outline ghost shards and facet lines of the tree drawing and the canopy scan lines have no volume.
- **Glazing**: the car canopy and hatch glass keep role `glazing` (drawn translucent by the preview); the tree crystals and the companion shard are role `body`, because many overlapping translucent crystals were unreadable.
- **Preview limits**: no emissive, no lighting and the asset's own pens (heavy on the chair and the cat); the final look arrives with the engine.

## Ground fix of the cat

The cat no longer reaches below the ground in any pose or clip.

**Cause.** In `sitting-tail-wrapped` the pelvis shell did it: `rump` (25.4 mm below) and its rear cap `rump-tail` (27.3 mm). The 3D rump was a front profile pushed along the pelvis at its full depth, so its rear lower corner, which the pose turns towards the ground, was not cut back. Smaller dips came from the tail segments lying on the ground (up to 3.8 mm), the fore paws (0.6 mm, 0.7 mm in `stalk-cycle`) and, in `stretch-deep` and the `stretch` clip, the forearm and metacarpus shells (up to 5.1 mm).

**Fix** (`T/🧰️futuristic-volumes-atelier/🐈️domestic-cat.ts`):

- `rump` is now the side profile of the pelvis with the rear lower corner cut away under the tail, with two tapered cheek shells (`rump-cheek-f`, `rump-cheek-n`) in place of `rump-tail`.
- The tail segments are slimmer (14.5 → 12, 11, 10.5, 10.5 mm half width, tip 10 → 7 mm).
- Forearm and metacarpus shells are shaved by 6 mm and 5 mm on the palmar side only.
- The fore paws have chamfered sole corners and a sole 0.8 mm higher.

**Check** (`bun T/🧰️futuristic-volumes-ground.ts`): lowest point of every solid in all 21 poses and at 4 instants of each of the 3 clips (`walk-cycle` at 0.10 / 0.30 / 0.50 / 0.70 s, `stalk-cycle` at 0.30 / 0.90 / 1.50 / 2.10 s, `stretch` at 1 / 3 / 5 / 7 s).

| | Before | After | Realistic body |
|---|---|---|---|
| Lowest point over all 33 states | −27.3 mm | 0.0 mm (no solid more than 0.5 mm below ground in any state) | −6.8 mm (`stretch` at 5 s) |
| `sitting-tail-wrapped` | −27.3 mm | 0.0 mm | −4.2 mm |
| `stretch-deep` | −4.7 mm | 0.0 mm | −6.4 mm |
| `standing-alert` | +0.1 mm | +0.1 mm | 0.0 mm |

The fore paws now stand 0.9 mm clear of the ground in `standing-alert` (the hind paws touch). Envelope in `sitting-tail-wrapped` is now 2.7 % (was 6.0 %, flagged); at rest it is unchanged at 0.4 %. Volume and style validators are clean, `🧰️check-styles-all.ts` still reports 0 problems.

**2D drawing changed to match** (`T/🧰️futuristic-volumes-redraw-cat.py`, 22 shapes patched in place): elevation `rump`, `forearm-ff/fn`, `metacarpus-ff/fn`, `paw-ff/fn`, and the five tail segments in all three views. The 2D atelier source (`T/🧰️futuristic-atelier/🐈️domestic-cat.ts`) carries the same shapes. Silhouette 3D vs 2D at the default pose stays at 0.4 % / 0.8 % / 0.8 %.

Preview of the sitting pose: `T/🗑️generated/styled-3d/futuristic/domestic-cat-contact-sitting.png`.
