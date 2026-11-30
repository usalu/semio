# 🧾️ Goofy Volumes Report

Style `goofy`: `rendition.volumes["50"]` handcrafted for the six approval assets. Every solid is an ellipsoid, a capsule, a turned
body or a stack of round sections: no box, no extrude, no sharp edge anywhere.

## Files

| What | Path (T = ticket folder, S = `🎓️teaching/🏛️architecture/🧍️staffage`) |
|---|---|
| Renditions (`volumes["50"]` added) | `S/🗂️catalog/{👤️humans/standing-adult, 🐕️animals/domestic-cat, 🌳️vegetation/apple-tree, 🛋️furniture/cafe-chair, 🚜️vehicles/city-car, 🪑️objects/street-lamp}/🎭️styles/goofy/🔣️.json` |
| Modelling bench (every solid placed by hand, literal numbers) | `T/🧰️goofy-volumes-author.py` |
| Build and preview | `sh T/🧰️goofy-volumes-shot.sh <asset\|all> [--pose <id> \| --clip <id> --t <s>]` (bench, then `🧰️styled-model-preview.ts`, retried when Chrome is busy) |
| 2D drawing board (changed, see below) | `T/🧰️goofy-author.py` (keeps the `volumes` block of a file it rewrites) |
| Pictures | `T/🗑️generated/styled-3d/goofy/default/<asset>-contact.png` (default pose), `…/poses/<asset>-<pose>.png`, single views `…/<asset>-axo-*.png`, `…/<asset>-silhouette-*.png` |

The bench only carries a hand-placed solid into the rest frame of its bone (world metres ahead, up, left, or directly bone-local);
nothing is derived from the 2D shapes or from the realistic solids.

## Assets

Envelope: 3D box of the styled body against the realistic body at rest, per axis (tolerance 25 %). Silhouette: edge deviation of the
projected 3D body against the goofy 2D drawing (elevation / front / plan, default pose).

| Asset | Solids | Envelope x / y / z | Silhouette e / f / p | What was built |
|---|---|---|---|---|
| standing-adult | 38 | 17.5 % / 3.0 % / 10.2 % | 1.0 % / 0.8 % / 0.9 % | Cream bobble head (stack of 12 round sections, 0.48 m of 1.72 m), sunflower cap ball with a rolled brim and cherry pompom, pie-eye buttons turned onto the face, ball nose, smile sausage along the cheek; sky pear jumper and cherry baggy shorts as stacks, two sunflower buttons; one ink capsule per limb bone; cream gloves on the hand bones (cuff roll, palm ball, thumb, three finger capsules); shoes of three balls on the foot bones that stand on the ground. |
| domestic-cat | 29 | 8.0 % / 12.8 % / 17.7 % | 1.3 % / 1.4 % / 1.1 % | Sunflower bean (stack of 12 upright sections with a waist) blended over pelvis, lumbar and both thorax bones by `weights`, ball head, two round-cone ears on the ear bones, eye buttons, cherry nose ball, neck capsule; one ink capsule per leg and tail bone, cream paw ellipsoids that touch the ground, sunflower tail knob. |
| apple-tree | 50 | 0.2 % / 2.2 % / 0.6 % | 2.3 % / 2.7 % / 1.1 % | Nine grass ellipsoid lobes on the seven foliage bones, twelve smaller balls that make them lumpy, twenty-four 0.4 m cherry apples half sunk into the skin of their lobe (they sway with it), cocoa stump in three overlapping turned pieces (root plate, trunk, leader), a knot hole facing the side and one facing the front. |
| cafe-chair | 12 | 3.9 % / 0.0 % / 0.1 % | 0.4 % / 0.2 % / 2.5 % | Four sunflower capsules that swell towards the seat, two back posts, cherry pillow (stack of rounded squares, exponent 3) with a tuft button, cherry balloon back with a tuft button, a cocoa capsule from rear to front leg on each side. |
| city-car | 38 | 0.4 % / 0.0 % / 3.3 % | 0.3 % / 2.2 % / 2.2 % | Cherry jelly bean (stack of 13 upright sections) with a dome cabin (stack of 8 level sections); bubble glazing: five sky ellipsoids inside the dome that swell out of it (windscreen, four side windows), the pillars are what stays red; bonnet pad and hatch pad with its own window on their bones (they open), hinge knob at the roof; headlight balls with pupils, taillights, grin sausage, cream bumper sausages round nose and tail, handles, mirrors on stalks; four squashed ink doughnut tyres on the axle bones, sunflower hubcaps and three nuts each (`repeat`) on the wheel bones (they turn). |
| street-lamp | 6 | 2.4 % / 0.1 % / 7.9 % | 0.7 % / 1.7 % / 1.7 % | Turned cherry gumdrop foot, tapered sky capsule pole, sunflower bead collar, hose neck that bends over on the arm bone (loft with untwisted sections), turned cherry bell and sunflower bulb on the head bone. |

Validation: kernel `volume validators: ok` and `style validators (volumes): ok` for all six in the preview; `🧰️goofy-validate.ts`
(schema, `validateStyle`, `validateRendition`) reports no issue for the style and the six renditions.

## Rig

Looked at in the preview, nothing detaches or explodes:

- standing-adult: `relaxed`, `arms-crossed`, `pointing`, clip `fanning` at 1.0 s.
- domestic-cat: `standing-alert`, `sitting-tail-wrapped`, `stretch-deep`, clip `walk-cycle` at 0.3 s.
- city-car: `parked`, `hatch-open`, `bonnet-open`.
- apple-tree `gale-windfall`, cafe-chair `tilted-on-two-legs`, street-lamp `lit-in-wind`.

In `pointing` the pose envelope of the adult read 25.0 % ahead (the leaning head, flagged by the preview); head and cap were made
0.01 m shallower afterwards (rest 20.7 % → 17.5 %). Every pose and clip was measured again and the pose pictures were re-rendered in round 2 (below).

## 2D drawings changed so that both are the same figure

A body in space cannot be painted over another, so where the 2D relied on paint order the figure was changed in both:

- standing-adult: the arm hoses bow outwards (0.036 m at the elbow, 0.062 m at the wrist, gloves with them) so that arms and gloves
  hang beside jumper and shorts instead of inside them; jumper 0.37 → 0.336 m and shorts 0.40 → 0.352 m wide (front and plan).
- apple-tree: the apples sit on the skin of their lobe (direction from the lobe centre, 0.97 of the radius) instead of inside it.
- city-car: tyres 0.06 m further out (centre 0.84 m) so that they stand proud of the body, tyres added to the plan; the roof runs
  further back before it drops (the hatch hinge of the rig lies there), a hinge knob was added and the hatch lid starts at it.

`🧰️goofy-validate.ts` after these changes: 2D envelope adult 21.6 / 17.3 / 21.6 %, tree 0.1 / 0.9 / 1.0 %, car 0.2 / 1.1 / 1.1 %,
others unchanged.

## Open issues

- The pictures in `🗑️generated/styled-3d/goofy` are kept for the review; they are tool output and go with the ticket clean-up.
- Front view of the car in `hatch-open`: the 2D front drawing has no hatch shape (closed, it is hidden behind the body), so the open
  lid shows only in 3D and in the 2D elevation. A front hatch ellipse was tried and withdrawn: the depiction orders it over the body.
- The preview paints flat swatch colours with light bands; the thick goofy contour and the `look` of the style arrive with the engine.
- The glass bubbles are drawn translucent by the preview, so a far bubble shows through as a pale rim above the roof.
- Lobes of the tree are smooth ellipsoids where the 2D outline is lumpy by 10 %: the silhouette differs by up to 2.7 %.
- The cat's bean is one solid blended over four spine bones (one averaged frame, not a bending skin): right for the poses and clips
  of the asset, a strongly arched spine would need one solid per spine bone.
- The manifest rows still have to be synchronised by the schema work (unchanged from the 2D report).

## Round 2: envelope sweep and fresh pose pictures

### Envelope in every pose and clip

`🧰️goofy-volumes-envelope.ts` (new, same measurement as the preview: posed body soup, box per axis, deviation relative to the
realistic extent of the same pose) over every named pose and every clip at four instants (0, 1/4, 1/2, 3/4 of its duration):
109 states, none above the 25 % tolerance, worst 21.3 %.

| Asset | Poses | Clip instants | Largest deviation x / y / z | Worst state |
|---|---|---|---|---|
| standing-adult | 4 | 12 | 21.3 % / 3.3 % / 17.7 % | `pointing` 21.3 % |
| domestic-cat | 21 | 12 | 17.9 % / 17.3 % / 17.7 % | `sitting-tail-wrapped` 17.9 % |
| apple-tree | 4 | 12 | 0.3 % / 2.2 % / 0.6 % | `summer-fruit-set` 2.2 % |
| cafe-chair | 5 | 8 | 3.9 % / 0.4 % / 0.1 % | `upright-empty` 3.9 % |
| city-car | 9 | 8 | 2.9 % / 2.6 % / 3.3 % | `parked` 3.3 % |
| street-lamp | 5 | 8 | 2.7 % / 0.3 % / 7.9 % | `dusk-off` 7.9 % |

Fix made on the way: the first sweep showed the adult at 23.7 % ahead in `idle-breathing` (1.25 s and 3.75 s) and 21.5 % in
`pointing`, inside the tolerance but with little margin. The nose ball was made 0.008 m shorter (it reaches 0.218 m ahead instead of
0.226 m), in the 3D body and in the 2D elevation and plan. After that: `relaxed` 19.9 %, `idle-breathing` at most 20.5 %,
`pointing` 21.3 %, rest 17.5 % unchanged. `🧰️goofy-validate.ts` still reports no issue.

### Pose pictures re-rendered and looked at (after the last change)

`🗑️generated/styled-3d/goofy/poses/`: standing-adult `arms-crossed`, `pointing`, `hands-warming`, clip `fanning` at 1.0 s;
domestic-cat `sitting-tail-wrapped`, `stretch-deep`, `play-bow`, clip `walk-cycle` at 0.3 s; city-car `hatch-open`, `bonnet-open`,
`braking-nose-down`; apple-tree `gale-windfall`; cafe-chair `tilted-on-two-legs`; street-lamp `lit-in-wind`. The default pictures in
`…/default/` were re-rendered too. Validators ok in every run, no envelope flag.

Seen: nothing detaches or explodes. Gloves, cuffs and hoses stay joined in every arm pose; the cat's bean follows the spine in sit,
stretch and bow and the neck covers the gap to the head; the hatch lid opens on its hinge knob and the bonnet on its rear edge;
lobes and apples sway together; the lamp neck is smooth (no twist) in the wind pose.

Two differences against the 2D drawings remain in single poses, both because the 2D view has no shape for the part:
the open hatch in the car's front view (already listed) and the chair legs in the plan of `tilted-on-two-legs` (the 2D plan draws
only cushion, back and tuft, so the tilted legs show only in 3D; 15.6 % in that one view).
