# 🧾️ Goofy Modelling Report

Style `goofy`: rubber-hose cartoon. One style document and six handcrafted renditions (1:50, valid 1:20 to 1:75), all on the rigs of the assets.

## Files

| What | Path (S = `🎓️teaching/🏛️architecture/🧍️staffage`) |
|---|---|
| Style document | `S/🗂️catalog/🎭️styles/goofy/🔣️.json` |
| Renditions | `S/🗂️catalog/{👤️humans/standing-adult, 🐕️animals/domestic-cat, 🌳️vegetation/apple-tree, 🛋️furniture/cafe-chair, 🚜️vehicles/city-car, 🪑️objects/street-lamp}/🎭️styles/goofy/🔣️.json` |
| Drawing board (every coordinate placed by hand) | `🧰️goofy-author.py` |
| Evaluator dump (rest frames, evaluated rings) | `🧰️goofy-rings.ts` |
| Quick preview (own SVG painter) and build | `🧰️goofy-preview.py`, `🧰️goofy-build.sh <asset> [pose] [light\|dark] [solid\|line]` |
| Shared approval render and its goofy contact sheet | `repo ./🧰️render-approval.ts --style goofy`, then `sh ./🧰️goofy-contact.sh [""\|-line] [cell height]` (headless browser, no rsvg-convert on this host) |
| Dark views and posed sheets through the real depiction | `🧰️goofy-approval.ts [human pose] [cat pose]`, `🧰️goofy-shot.sh` |
| Validation | `🧰️goofy-validate.ts` |

Regenerate: `sh ./🧰️goofy-build.sh standing-adult` (creates `🗑️generated/goofy/frames.json` when missing), `repo ./🧰️goofy-validate.ts`, `repo ./🧰️goofy-approval.ts`.

## Style Document

- **Contour**: pens 1:50 all roles 0.2 mm, `outline.factor` 2.5, so one 0.5 mm round brush line (2 to 2.5 times the thinnest realistic body pens), round cap and join, texture `brush`. No inner hierarchy: body and detail weigh the same. The one sanctioned exception is the small asset: every shape of the cat states `penMm` 0.12 (0.3 mm contour), so a 15 mm drawing is not all contour.
- **Fill**: `flat`. No hatches.
- **Palette** (closed, light / dark): cherry `#e5002d` / `#d61f47`, sunflower `#ffc81e` / `#e0a500`, sky `#2fa8f0` / `#1f8fd6`, grass `#3fbf4a` / `#2fa23c`, cream `#fff6e0` / `#c7b48c`, ink `#1b1622` / `#fff6e0`, and the single shadow tone shade (cocoa) `#8c6a55` / `#7d5f4c`.
- **Ink / paper**: `#1b1622` on `#fffdf5`; dark mode is the exact inversion: a chalk contour `#fff6e0` on `#17131f`, the swatch `ink` becomes the same chalk (hoses, tyres, eyes and smiles stay one with their contour, as in light mode), and every other swatch is a deeper mid tone so the chalk contour stands out on it (cream forms become sand and keep their outline).
- **Envelope tolerance** 0.25 (the bobble head of the person needs 21.6 % of the depth).
- **Light** azimuth 135 (unused by the flat fill, stated for consistency).

## Rules Every Asset Follows

1. Every form is a round blob: closed Catmull-Rom outlines through hand-placed points, ellipses, capsules. No corner anywhere.
2. Limbs are uniform ink hoses (lofts along their bone with rounded ends), extremities are cream bumps (gloves, paws).
3. Tops are big: the person's head is 0.52 m of 1.72 m, the cat's head 0.17 m on a 0.37 m body, the tree is all crown, the lamp ends in a bell with a fat bulb.
4. Every mark is a filled blob (eyes, smile, grin, wheel nuts), never a bare stroke, and is sized to survive the 0.5 mm contour in light and dark mode.
5. Windows are sky with the role `glazing` (painted opaque by the style paint, not filled in the line views).
6. Paint order is authored far to near per view (`z` = position).

## Assets

| Asset | Shapes e / f / p | Notes |
|---|---|---|
| standing-adult | 30 / 33 / 28 | Cream bobble head with pie eyes, cherry ball nose, smile crescent, sunflower bobble cap with cherry pompom, sky pear jumper with two buttons, cherry baggy shorts (pelvis), ink hose arms and legs, cream gloves (cuff, palm, thumb, three finger bumps as lofts on the hand bone), sunflower bump shoes (foot bones). The shoulders of the rig lie behind the cheeks: upper arms are painted under the head, forearms and gloves over it, so `pointing` shows the glove in front of the face in the side view. |
| domestic-cat | 28 / 29 / 27 | Sunflower bean (thorax-a), big head with two ear bumps (ear bones), pie eyes, cherry ball nose, ink hose legs and tail (one loft per bone), cream paws lifted to stand on the ground line, sunflower tail knob, neck loft that covers the gap in `sitting-tail-wrapped`. Legs hang out from under the bean. |
| apple-tree | 23 / 23 / 24 | Nine lumpy grass lobes, each one ellipsoid (centre and three radii) read in the three views and bound to a foliage bone, fat cocoa trunk with knot hole, twenty-four 0.4 m cherry apples placed once in space on the lobes (lobe and offset in radii); a view draws the ones on its side that no later lobe covers (12 / 12 / 14), with the same id in every view. |
| cafe-chair | 6 / 9 / 3 | Sunflower sausage legs that swell upwards, cherry pillow seat, cherry balloon back with a tuft button, cocoa stretcher. |
| city-car | 20 / 15 / 9 | Cherry jelly bean with dome cabin, sky bubble windows, squashed ink tyres on the axle bones, sunflower hubcaps with three nuts on the wheel bones (they turn), bonnet and hatch lids on their bones (they open), cream bumpers, headlight eyes with pupils and a grin in the front view. |
| street-lamp | 6 / 6 / 4 | Cherry gumdrop foot, tapered sky pole with sunflower collar, hose-bent neck (arm bone), cherry bell and sunflower bulb (head bone). |

## Validation

`repo ./🧰️goofy-validate.ts` (ajv against `S/🧬️schema/🎭️style/🔣️.json`, `validateStyle`, `validateRendition`): style and all six renditions schema ok, no issues.

| Asset | Envelope deviation elevation / front / plan |
|---|---|
| standing-adult | 21.6 % / 4.9 % / 21.6 % |
| apple-tree | 0.1 % / 0.9 % / 1.0 % |
| domestic-cat | 13.7 % / 18.7 % / 18.3 % |
| cafe-chair | 4.3 % / 0.2 % / 2.3 % |
| city-car | 0.3 % / 1.0 % / 0.4 % |
| street-lamp | 1.7 % / 10.0 % / 10.0 % |

Views agree: widths, depths and heights of the three views of each asset are equal to within the lumps of the outlines (tree front 6.365 m against 6.39 m, all others within 1 cm).

Looked at (rasterised with a headless browser): all six assets in the default pose in light-solid and light-line from the shared `🧰️render-approval.ts --style goofy` (no error file), dark-solid through `🧰️goofy-approval.ts` (same `depict`); person in `pointing`, `arms-crossed`, `hands-warming`; cat in `sitting-tail-wrapped`, `walk-phase-2`, `stretch-deep`. Shapes follow their bones in every pose.

## Round 2 (after the paint follow-ups)

- Glazing is opaque now, so the car windows are `glazing` again.
- Dark mode redone as a true inversion (see Ink / paper): no cream contour on cream forms, no joint lines on the hoses, faces keep eyes and smile.
- Cat on `penMm` 0.12; eyes and nose redrawn smaller for the thinner line.
- Apples are one set in space, consistent across the views.
- Swatch-coloured strokes for unfilled shapes are available but not used: every mark stays a filled blob, which is the rule of the style and holds in both modes.

## Remaining Issues

- The manifest rows of the six assets still list only `realistic`; `manifest-styles-mismatch` stays until the manifest is synchronised (`🧰️manifest-styles.py` of the schema work). Not edited here: the manifest is shared.
- Tree, car and lamp carry the 0.5 mm line of the style; on a contact sheet that scales every asset to the same height it looks light next to the person and the chair. A thicker `penMm` for large assets is not sanctioned (small assets only), left as is.
- The person's body is a flat blob per view on torso and pelvis: fine for the four poses of the asset (trunk moves under 2 degrees), a strongly bent trunk would need lofts.
- The cat's spine is one bean on `thorax-a`: in `sitting-tail-wrapped` hips and shoulders sit up to 4 cm off inside it, hidden by the bean.
- 3D volumes are not part of the rendition (contract: follow-up after approval).
