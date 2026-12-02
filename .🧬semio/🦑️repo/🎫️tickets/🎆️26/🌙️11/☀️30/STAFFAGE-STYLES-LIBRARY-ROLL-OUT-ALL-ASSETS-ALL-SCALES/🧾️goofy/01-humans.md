# 🧾️ Goofy · Chunk 01-humans

Worker `goofy-b`. Five people, each handcrafted at 1:50, 1:100, 1:200 and 1:500 (2D `representations` and 3D `volumes`), on the rig of the asset.
`S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `T2` = this ticket.

## Files

| What | Path |
|---|---|
| Renditions | `S/🗂️catalog/👤️humans/{barista, basketball-player, child-on-kick-scooter, construction-worker-with-shovel, courier-with-hand-truck}/🎭️styles/goofy/🔣️.json` |
| Per-asset scripts (every number literal, four scales each) | `T2/🧰️goofy/{barista, basketball-player, child-on-kick-scooter, construction-worker-with-shovel, courier-with-hand-truck}.py` |
| Bench extras on top of `board.py` | `T2/🧰️goofy/b_more.py` (`Fig` with `lift` for rigs that rest with the hips at the origin; `lump`, `own_lump`, `worb`, `own_orb`, `wpill`, `own_pill`, `rope`: a part typed once that is one solid of the body and the same loft in the three views; `order`: one paint list for the four scales) |
| Report table from a check run | `T2/🧰️goofy/b-report.py` |
| Own preview tool (realistic reference sheet, frames) | `T2/🧰️goofy/b-look.ts` (the checks and pictures of this chunk were made with the shared `look.ts`) |

Rebuild: `python3 T2/🧰️goofy/<slug>.py [scale…]`, check and picture: `repo capacity run --memory=1500 --cpu=1 -- $BUN T2/🧰️goofy/look.ts --asset 👤️humans/<slug> --scale 50,100,200,500 [--pose … | --clip … --t …] [--check true]`.

## How the figures are built

- **One figure by construction.** Every part of every scale is typed once as a round body (stack of round sections, ball, hose) in rest-pose metres or in the
  frame of its bone; the 3D solid and the 2D shape are that same body (the drawing uses the `loft` shape with the sections of the solid). The default poses of
  these five turn the head, the trunk, the arms and the props far out of their rest planes (37° head tilt of the barista, crouch of the player, dig of the
  worker), where a flat front or plan blob would foreshorten; a loft is the projection of the body in every pose. Silhouette deviation is therefore 0.0 to 2.7 %.
- **Flat marks only where they are exact:** the side eye and the side smile are flat shapes in the elevation of the head bone (a head only nods in its own
  plane); the front eyes, nose, smile, cheeks, moustache are bodies.
- **Proportion rule of the approved adult:** head 0.47 to 0.48 m (child 0.40 m of 1.34 m), ink hoses of one radius per limb, cream mittens (cuff, palm, thumb,
  three fingers), bump shoes, pear torso and pelvis blob. Each person has its own head stack, headgear, clothes blobs and props.
- **Scales** after `🎚️goofy-scale-rules.md`: 1:100 mittens with thumb, blobs of five to eight sections, small parts swollen to 0.08 m; 1:200 ellipsoids and
  capsules, hoses × 1.2, eye dots and nose swollen; 1:500 hoses × 1.5, hands and shoes 0.2 m, nose 0.14 m, no eyes.

## Assets

| Asset | What was built (1:50) | Coarser scales |
|---|---|---|
| barista | Cream bobble head, cocoa hair cap (dome that overhangs like a mushroom) with nape ball and a bun on the bun bone, pie eyes, cherry nose, smile; cherry pear jumper, sky jeans, grass apron as bib (torso) and skirt (pelvis) 0.05 m proud of the body, cream pocket; ink hoses, cream gloves, sunflower shoes; cherry cup with cocoa coffee and ball handle on the cup bone; sky jug with spout ball, sausage handle and cream milk on the jug bone. | 1:100 no pocket, handles, milk; 1:200 balls, cup and jug 0.15 m balls; 1:500 cup merged into the left hand, apron = skirt ball, bun swollen to 0.18 m. |
| basketball-player | Cream head, sunflower sweatband roll, cocoa flat-top, wide grin; cherry barrel jersey (chest bone) with cream number patch, sky baggy shorts to 0.68 m, long ink hoses, cream gloves, grass high-tops; sunflower ball 0.26 m on the ball bone with two closed ink seam rings (level and cross). Rig rests with the hips at the origin: typed in standing metres with `lift` 1.0466 m. | 1:100 one seam 0.04 m thick, no number; 1:200 no seams, band swollen to 0.12 m; 1:500 band dropped under the hair cap, ball 0.28 m. |
| child-on-kick-scooter | Cream head 0.40 m with blush cheeks under a cherry helmet dome, sunflower ponytail, grass pear jacket with two sunflower buttons, sky backpack ball, cherry shorts, ink hoses, cream gloves, sunflower shoes; scooter on the frame bone: sky sausage deck with a neck, ink hose stem and handlebar, cherry grips; squashed ink tyres with sunflower hubs on the wheel bones (they turn). | 1:100 neck merged into the deck, no buttons and cheeks; 1:200 deck ellipsoid 0.12 m thick, grips swollen, no hubs; 1:500 grips merged into the hands, deck 0.15 × 0.2 m. |
| construction-worker-with-shovel | Cream head with cocoa moustache sausage under a sunflower hard hat (dome, flat ellipsoid brim, ridge), sunflower pear vest with two cream reflective rolls, sky trousers, ink hoses, cream work gloves, cocoa bump boots 0.2 m high; shovel on its bone: ink hose shaft 0.93 m, cherry cross grip, sky spoon blade (stack of eight flat-oval sections). `lift` 0.9293 m. | 1:100 no smile, grip an ellipsoid; 1:200 brim and ridge merged into the hat ball, one band, no grip (inside the hand ball); 1:500 no band. |
| courier-with-hand-truck | Cream head under a sunflower peaked cap (dome and visor), grass pear jacket with a cream roll, sky trousers, ink hoses, cream gloves, sunflower boots; truck on its tilting bone: two ink rails, two struts, brace, handle, cherry toe plate; axle, ink doughnut tyres and sunflower hubs on the floating bone; three cocoa pillow parcels (super-ellipse exponent 3) with cream tape sausages on the parcel bone. | 1:100 no brace, tapes and plate swollen; 1:200 visor merged into the cap, no tapes; 1:500 one tapering pillow, no plate, hubs 0.2 m dots. |

## Numbers (default pose; `look.ts --check true` after the last change)

| Asset | Scale | Shapes e / f / p | Solids | 3D envelope at rest x / y / z (%) | 2D envelope e / f / p (%) | Silhouette 3D vs 2D e / f / p (%) | Validators |
|---|---|---|---|---|---|---|---|
| barista | 1:50 | 40 / 42 / 38 | 42 | 19.4 / 2.7 / 6.6 | 16.0 / 4.5 / 16.0 | 0.1 / 0.1 / 0.1 | ok |
| barista | 1:100 | 29 / 30 / 27 | 30 | 19.0 / 2.8 / 5.2 | 15.8 / 4.8 / 15.8 | 0.0 / 0.8 / 0.8 | ok |
| barista | 1:200 | 23 / 24 / 22 | 24 | 17.9 / 3.3 / 4.7 | 7.6 / 5.3 / 10.7 | 0.2 / 2.7 / 2.7 | ok |
| barista | 1:500 | 20 / 20 / 20 | 20 | 15.7 / 4.9 / 9.8 | 7.9 / 6.0 / 8.7 | 0.8 / 0.1 / 0.8 | ok |
| basketball-player | 1:50 | 33 / 35 / 31 | 35 | 14.1 / 0.1 / 2.7 | 8.9 / 4.0 / 9.0 | 0.1 / 0.1 / 0.0 | ok |
| basketball-player | 1:100 | 24 / 25 / 22 | 25 | 14.4 / 0.1 / 3.4 | 9.7 / 4.2 / 9.7 | 0.0 / 0.0 / 0.0 | ok |
| basketball-player | 1:200 | 20 / 21 / 19 | 21 | 13.3 / 0.1 / 2.0 | 11.3 / 3.6 / 11.4 | 0.1 / 0.2 / 0.2 | ok |
| basketball-player | 1:500 | 18 / 18 / 18 | 18 | 15.3 / 0.1 / 5.4 | 12.5 / 6.4 / 12.6 | 0.2 / 0.2 / 0.2 | ok |
| child-on-kick-scooter | 1:50 | 41 / 46 / 39 | 46 | 5.0 / 2.3 / 17.4 | 2.4 / 17.4 / 17.4 | 0.5 / 0.1 / 0.5 | ok |
| child-on-kick-scooter | 1:100 | 32 / 33 / 30 | 33 | 5.3 / 2.4 / 17.2 | 2.4 / 17.4 / 17.4 | 0.4 / 0.2 / 0.4 | ok |
| child-on-kick-scooter | 1:200 | 27 / 28 / 26 | 28 | 5.9 / 2.7 / 15.3 | 2.7 / 15.3 / 15.3 | 0.2 / 0.1 / 0.2 | ok |
| child-on-kick-scooter | 1:500 | 24 / 24 / 24 | 24 | 11.9 / 2.7 / 16.9 | 2.5 / 16.8 / 16.8 | 0.2 / 0.1 / 0.2 | ok |
| construction-worker-with-shovel | 1:50 | 37 / 38 / 35 | 38 | 20.8 / 0.8 / 0.5 | 5.9 / 2.7 / 6.0 | 0.3 / 0.3 / 0.3 | ok |
| construction-worker-with-shovel | 1:100 | 28 / 29 / 27 | 29 | 18.9 / 1.0 / 0.5 | 6.0 / 5.2 / 6.1 | 0.5 / 0.7 / 0.7 | ok |
| construction-worker-with-shovel | 1:200 | 21 / 22 / 20 | 22 | 17.2 / 0.1 / 0.4 | 1.2 / 2.6 / 2.6 | 0.2 / 1.1 / 1.1 | ok |
| construction-worker-with-shovel | 1:500 | 19 / 19 / 19 | 19 | 17.6 / 0.1 / 1.9 | 1.8 / 3.3 / 3.3 | 0.2 / 0.2 / 0.2 | ok |
| courier-with-hand-truck | 1:50 | 48 / 50 / 47 | 50 | 3.9 / 1.3 / 3.3 | 1.9 / 3.3 / 3.3 | 0.1 / 0.0 / 0.1 | ok |
| courier-with-hand-truck | 1:100 | 39 / 41 / 38 | 41 | 4.0 / 1.3 / 3.6 | 1.9 / 3.6 / 3.6 | 0.1 / 0.0 / 0.1 | ok |
| courier-with-hand-truck | 1:200 | 32 / 34 / 32 | 34 | 3.9 / 1.4 / 6.2 | 2.1 / 6.2 / 6.2 | 0.4 / 0.1 / 0.4 | ok |
| courier-with-hand-truck | 1:500 | 27 / 28 / 28 | 28 | 4.6 / 1.3 / 8.0 | 2.6 / 8.8 / 8.8 | 0.1 / 0.1 / 0.0 | ok |

Envelope tolerance of the style: 25 %. The largest values are the bobble head against a slim realistic body: barista 19.4 % ahead at rest,
worker 20.8 % ahead at rest, child 17.4 % sideways (0.43 m head and helmet on a 0.34 m wide child).

`T2/🧰️check-styles-all.ts --style goofy --asset <the five>`: renditions 5, scales 20, no rendition problem; the only problems listed are
`manifest-styles-mismatch` rows (the manifest is synchronised by the coordinator).

## Rig: poses and clips looked at

| Asset | Pose (all four scales, validators and envelopes) | Clip (picture) | Worst envelope in these states |
|---|---|---|---|
| barista | `serving-cup` (1:100 picture), `steaming-milk` (1:200, 1:500) | `serve-to-guest` at 1.0 s (1:50) | 17.7 % ahead (`steaming-milk`, 1:200) |
| basketball-player | `jump-shot-release` | `dribble` at 0.3 s (1:100) | 8.0 % (plan, 1:100) |
| child-on-kick-scooter | `pushing-off` | `kick-and-glide` at 0.4 s (1:100) | 19.8 % sideways (1:500) |
| construction-worker-with-shovel | `lifting-soil` | `dig-cycle` at 1.0 s (1:50) | 6.5 % |
| courier-with-hand-truck | `tilted-back` | `push-walk` at 0.4 s (1:200) | 8.8 % |

Seen in the pictures: nothing detaches or explodes; gloves stay on the hoses, cup and jug in the mittens, the ball under the hand, hands on the handlebar,
on the shovel shaft and on the truck handle; wheels stand on the ground; the paint order follows the pose (the engine flips the pairs whose depth reverses).

## Open issues

- **Counts at 1:200 and 1:500** are 50 to 60 % of 1:50 instead of the 40 % and 20 to 30 % the rules name: a person needs eight hoses, two hands and two
  shoes at every scale (one capsule per limb bone), which alone is twelve of the 18 to 28 solids.
- **1:500 reads mostly as ink**: the 0.2 mm contour is 0.1 m, hoses are 0.09 m thick, so the colours are dots (head, torso, pelvis, hands, shoes, props). This
  is what the rule produces; a thinner 1:500 pen in the registry would let more colour through.
- **Fingers do not curl**: barista and courier have finger bones; the gloves sit on the hand bone as mittens (the style has three finger bumps, not five fingers).
- **Barista bib and skirt** are two blobs on torso and pelvis; in a deep bend they would part at the waist (poses of the asset bend less than 12°).
- **Worker**: the blade is driven 16 mm into the ground in `driving-blade` (the realistic one 6 mm).
- **Courier, front view**: the toe plate is painted over the lowest parcel (it lies ahead of it), which reads as a red band at its foot.
- No registry change needed. Manifest rows of the five assets still list only `realistic` (coordinator).

## After the report (made in chunk 03)

- basketball-player: the seam rings are drawn edge-on only (level seam in elevation and front, cross seam in elevation and plan); a closed loft ring seen
  face-on is drawn as its filled outline and covered the ball. 3D unchanged. Shapes now 33 / 34 / 30 at 1:50 and 24 / 25 / 21 at 1:100, validators ok.
