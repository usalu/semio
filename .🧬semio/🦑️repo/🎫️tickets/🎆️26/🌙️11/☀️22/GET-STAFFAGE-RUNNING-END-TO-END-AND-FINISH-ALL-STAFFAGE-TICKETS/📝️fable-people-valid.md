# Lane fable-people-valid: validity of the human assets

Scope: the validity issues the human assets in `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/` already had before lane fable-people-poses converted their pose drawings: open load paths and floating parts, parts and gaps that do not print at the ends of their scale range, skeleton parts outside the body, views that disagree, thermal regions off their declared area. No rule, tolerance or test assertion was changed; every fix is in the asset document.

## How the work was done

1. Every human asset was validated as it stood (`r3-validate.ts --file <asset> --volumes`, two workers, one capacity grant of 1000 MB each). All issues are listed at the end of this report. `classify.py` compared them with the files before lane fable-people-poses: none was introduced by that lane.
2. Each invalid asset got a candidate beside the catalog (scratch), built in this order:
   - a hand-authored edit of the geometry where geometry was wrong (`🧰️fable-people-valid/assets/<id>.py`, one file per asset, idempotent, text-span preserving through `edit.py`, so nothing else in the document moves). The docstring of each file says what was wrong and what the part is now;
   - `pens.ts` of lane fable-people-poses for filled parts below 0.2 mm on paper at an end of their range (the outline takes the pen that is missing);
   - `joins.ts` for pairs of outlines closer than 0.15 mm (both outlines take half the gap, the ink joins), written into the decision `thinElements` by `note_pens.py`.
3. Each candidate was proven inside a capacity grant (`fix.sh`): whole-asset validation with every measured volume rule, the check CLI on the file, and the silhouette guard of the default pose against the catalog file (`silhouette.ts`: every row SAME or BETTER, none WORSE).
4. A proven candidate was landed by `land.sh`: `repo claim add` on the file, digest of the catalog file compared with the digest the candidate was built from (a file another lane changed meanwhile is not overwritten, the candidate is rebuilt), write, `repo claim release --fixed`.

Tools kept in `🧰️fable-people-valid/`: `validate.sh`, `fix.sh`, `land.sh`, `apply.py`, `edit.py`, `parts.py`, `joins.ts`, `apply_pens.py`, `note_pens.py`, `silhouette.ts`, `probe.ts`, `outside.ts`, `profile.ts`, `connected.ts`, `gaps.ts`, `extents.ts`, `triangles.ts`, `thermal.ts`, `shapes.py`, `classify.py`, `issues.py`, `report.py`, the hand edits in `assets/` and the landing log `landed.txt`.

## Evidence commands

```sh
source .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️fable-people-valid/env.sh
# whole-asset validation of one person as it stands in the catalog (VALID on the last line)
repo capacity run --memory=1000 --language=en -- zsh -c "cd '$R3' && '$B' r3-validate.ts --asset <id> --volumes"
# check CLI (✓ is clean)
repo capacity run --memory=1500 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset <id>
# candidate, proof and landing of a list of people (two workers, one grant each)
zsh "$K/fix.sh" <id>… && zsh "$K/land.sh" <id>…
```

## Validation of every human asset before the lane

`zsh 🧰️fable-people-valid/validate.sh v0 <77 ids>` (two workers, one grant of 1000 MB each, `r3-validate.ts --file <asset> --volumes`): 35 VALID, 42 INVALID, 230 issues. Valid before the lane and not touched: basketball-player, child-on-kick-scooter, courier-with-hand-truck, cyclist, dancer, doctor-with-clipboard, elderly-with-cane, jogger, kneeling-gardener, nurse-walking, office-worker-carrying-laptop, parent-carrying-toddler, patient-with-iv-pole, person-checking-watch, person-cooking, person-eating-standing, person-in-rain-poncho, person-in-winter-coat, person-signing, person-with-white-cane, postal-carrier, pregnant-person, seated-guitarist, seated-office-worker, seated-reader, skateboarder, sleeping-person, standing-phone-user, standing-violinist, teenager-with-headphones, walking-commuter, waving-person, wheelchair-user, worker-carrying-box, worker-with-pallet-jack.

## Per asset

Issues before: count and kinds of the first run. Proof: whole-asset validation of the landed file (`VALID`, issues), check CLI (`✓`/`✗`), silhouette guard of the default pose (rows same / better / worse against the file before, and rows still failing). Digest: first 16 hex of the SHA-256 of the catalog file before and after landing.

| Asset | Issues before | What changed | Pens and joins | Validation | Check | Silhouette rows | Landed |
|---|---|---|---|---|---|---|---|
| `barista` | 5: 4 volumes-connected, 1 print range-end-feature | Barista: the cup and the jug are held. 1:200 body: the two mitten hands close round cup and jug handle (as the 1:500 hands already do). Structure 1:50, 1:100 and 1:200: one joint per vessel for the fingers that carry it, from the hand bones to the wall of the vessel. Drawing 1:500: the cup, 0.065 mm wide at 1:1000, takes the 0.18 mm pen. | 3 pen(s) | not proven | - | - | not landed |
| `beach-volleyball-player` | 2: 1 print range-end-feature, 1 print range-end-gap | geometry edit: pens only. | 3 pen(s), 2 joined | not proven | - | - | not landed |
| `construction-worker-with-shovel` | 5: 3 print range-end-feature, 2 print range-end-gap | geometry edit: pens only. | 9 pen(s), 4 joined | not proven | - | - | not landed |
| `e-scooter-rider` | 5: 4 print range-end-feature, 1 volumes-views-disagree | E-scooter rider. 1:50: the plan drew the right sleeve as a body of revolution about the arm, 10 mm narrower than the sleeve the front elevation and the body show (the left sleeve is traced), so front and plan disagreed on the width of the rider (453 against 444 mm). The plan now takes the right sleeve from the body solid itself. | 15 pen(s) | not proven | - | - | not landed |
| `elderly-person-knitting` | 1: 1 print range-end-feature | geometry edit: pens only. | 3 pen(s) | not proven | - | - | not landed |
| `hiker-with-trekking-poles` | 9: 5 print range-end-feature, 4 volumes-connected | Hiker with trekking poles. Structure 1:50: the two clamps of each pole are the joints between its three tubes. Structure 1:50, 1:100, 1:200: the daypack bears on the shoulder blades through one joint per side (the back panel under the strap). Structure 1:200: each clavicle meets the sternum in its sternoclavicular joint, 22 mm off the midline. Drawing 1:200: the pole tubes take the body pen of 0.18 mm; drawing 1:500: the right shank, a sliver beside the pole at 1:350, takes the 0.18 mm pen. | 0 pen(s) | not proven | - | - | not landed |
| `leaning-person` | 1: 1 print range-end-feature | geometry edit: pens only. | 3 pen(s) | not proven | - | - | not landed |
| `mobility-scooter-user` | 47: 18 print range-end-gap, 17 print range-end-feature, 6 print nominal-feature, 5 print nominal-gap, 1 print unsuitable | Mobility scooter user. The wire basket kept three wires in each 209 mm end face at 1:100 and one at 1:200: 52 mm apart they stand 0.35 mm apart on paper at 1:150, and 104 mm apart 0.30 mm at 1:350, closer than two inked lines can stay apart. 1:100 keeps the middle wire of each end face, 1:200 only the corner posts there; the long faces keep their wires. Body, thermal list and all three views drop the same wires. | 18 pen(s), 15 joined | not proven | - | - | not landed |
| `painter-at-easel` | 2: 2 print range-end-feature | geometry edit: pens only. | 6 pen(s) | not proven | - | - | not landed |
| `parent-with-child-on-shoulders` | 5: 4 print range-end-feature, 1 volumes-monotonic | Parent with child on shoulders. The structure of 1:100 was heavier than that of 1:50 (84 round bars against 65). At 1:100 the smallest feature is 15 mm and the bars of the lesser toes and of the finger ends, 16 mm thick and 12 to 21 mm apart, already run into one another: each foot carries its toes two to five as one plate that steps back from the second toe to the fifth, and each hand its four finger ends as one plate; great toe, thumb, metatarsals, metacarpals and the first finger bones stay single rays. | 12 pen(s) | not proven | - | - | not landed |
| `parent-with-stroller` | 10: 7 volumes-connected, 2 print range-end-gap, 1 print range-end-feature | Parent with stroller: the skeletons of parent and child and the frame of the stroller meet at their joints. Structure 1:50, parent: occipital condyles on the cranium, temporomandibular joints, zygomatic arches on the facial bones, scapular spine on the neck of the scapula, patellae on the femoral condyles. sacroiliac joints. Child: first ribs on the clavicles, sacroiliac joints, pubis on the ilia. Every scale: the fingers of the parent close round the push bar; the arms of the child hang on a shoulder girdle where clavicle and scapula are not drawn. Stroller 1:100: the seat mounts and canopy hinges of 1:50 carry the seat rails and the hood bow; 1:200: one hinge per side carries the hood bow on the push bar, and the basket fills the width between the legs it is strapped to. Body 1:100: the sleeves of the child reach its mittens. | 2 pen(s), 4 joined | not proven | - | - | not landed |
| `person-carrying-ladder` | 5: 4 print range-end-gap, 1 print range-end-feature | geometry edit: pens only. | 3 pen(s), 8 joined | not proven | - | - | not landed |
| `person-carrying-shopping-bags` | 3: 2 print range-end-feature, 1 print range-end-gap | geometry edit: pens only. | 6 pen(s), 2 joined | not proven | - | - | not landed |
| `person-drinking-coffee` | 1: 1 print range-end-feature | geometry edit: pens only. | 1 pen(s) | not proven | - | - | not landed |
| `person-hanging-laundry` | 3: 3 print range-end-feature | geometry edit: pens only. | 15 pen(s) | not proven | - | - | not landed |
| `person-on-crutches` | 4: 2 print range-end-feature, 2 print range-end-gap | geometry edit: pens only. | 6 pen(s), 4 joined | not proven | - | - | not landed |
| `person-pushing-bicycle` | 34: 20 print range-end-feature, 12 volumes-connected, 2 print range-end-gap | Person pushing bicycle: the parts of the bicycle and of the skeleton meet where they are fastened. Body 1:50: the stand bracket clamps under both chainstays, the saddle clamp grips the rails, the front hub reaches the fork end. 1:100: the rear fender is as wide as the seatstays it is bolted between, the fork crown carries the front fender, each pedal includes its spindle. 1:200 and 1:500: the stand bracket of 1:100 stays, because the stand hangs on it; 1:200: fork crown as at 1:100; 1:500: the crank axle of 1:200 stays, because it carries the far crank. Structure: occipital condyles, jaw joints, zygomatic arches and patellae are closed by joint solids; the stand passes its load on through bracket, chainstays, rear axle, hub, spokes and rim to the rear tyre. | - | not proven | - | - | not landed |
| `person-queuing` | 2: 2 print range-end-feature | geometry edit: pens only. | 6 pen(s) | not proven | - | - | not landed |
| `person-stretching` | 1: 1 print range-end-feature | geometry edit: pens only. | 3 pen(s) | not proven | - | - | not landed |
| `person-sweeping` | 4: 3 print range-end-feature, 1 volumes-connected | Person sweeping. Body 1:50: the two drawstrings of the hoodie lie on its chest (they hung 2.1 mm in front of it). | 9 pen(s) | not proven | - | - | not landed |
| `person-taking-selfie` | 1: 1 print range-end-feature | geometry edit: pens only. | 3 pen(s) | not proven | - | - | not landed |
| `person-with-arm-sling` | 2: 2 volumes-structure-coverage | Person with arm sling. 1:50 and 1:100: the rig closes the right hand to a fist (the finger bones turn 86° at the knuckles and lie back over the palm, the thumb across them), but the body drew a round stub of 24 mm about the axis of the hand, so the finger bones stood up to 27.6 mm outside it. The fingers are now the fist they are: 70 mm deep from the back of the knuckles to the finger pads on the palm side and 80 mm across, with the thumb on its own three bones as on the left hand; the drawing takes both from the body (`kind: body`). | - | not proven | - | - | not landed |
| `person-with-guide-dog` | 1: 1 volumes-connected | Person with guide dog. Body 1:50: the pad of the left middle finger on the harness handle lies on its finger (it floated 3.6 mm off it). | - | not proven | - | - | not landed |
| `person-with-rollator` | 2: 2 print range-end-feature | geometry edit: pens only. | - | not proven | - | - | not landed |
| `person-with-umbrella` | 3: 3 print range-end-feature | geometry edit: pens only. | - | not proven | - | - | not landed |
| `photographer-with-camera` | 1: 1 print range-end-gap | geometry edit: pens only. | - | not proven | - | - | not landed |
| `picnicker-sitting-on-ground` | 2: 2 print range-end-feature | geometry edit: pens only. | - | not proven | - | - | not landed |
| `presenter-at-flipchart` | 10: 7 volumes-structure-coverage, 3 volumes-connected | Presenter at flipchart. Body 1:50: the left index finger starts at its knuckle inside the palm (it began 3.8 mm past the rounded end of the palm). Structure 1:100: each metacarpus starts at the wrist on the radius; each fibula reaches the tibial plateau above and the ankle below. Structure, every scale: the easel stands on its three feet and nothing else. The floor plate between the feet (660 by 782 mm, 330 mm outside everything the body shows) and the bar along the floor datum were members of no real part; they are gone, and the floor datum of the easel is the short datum it is on the painter's easel (50 mm, no member of its own). 1:50 and 1:100: the right shoulder blade is tilted 9° about its centre, because the retracted and lifted clavicle of the presenting pose swung its upper border 14 mm out of the shoulder of the jacket; at 1:50 the spine of the blade runs into the acromion as a joint solid. 1:500: the bones of the right hand run on to the end of the fist, so that they hold the marker they name. | - | not proven | - | - | not landed |
| `runner-with-blade-prosthesis` | 1: 1 volumes-connected | Runner with blade prosthesis. Body 1:50: the pad on the left forearm lies on the forearm (it floated 2.7 mm off it). | - | not proven | - | - | not landed |
| `running-child` | 2: 1 print range-end-feature, 1 volumes-views-disagree | Running child. 1:50: the plan drew the left shoe 10 mm shorter at the heel than the side elevation and the body (the traced outline left the sole out), so elevation and plan disagreed on the length of the child (670 against 656 mm). The plan now takes the left shoe from its body solids, upper and sole. | - | not proven | - | - | not landed |
| `schoolchild-with-backpack` | 4: 4 volumes-structure-coverage | Schoolchild with backpack. Structure 1:50, 1:100 and 1:200: each shoulder strap of the load path ran on from the top of the pack over the shoulder and 38 mm further into the air in front of the chest (up to 47 mm outside the body). It now runs from the top of the pack to the point where the strap of the body ends, on the front of the shoulder over the clavicle that carries it. | - | not proven | - | - | not landed |
| `standing-adult` | 1: 1 print range-end-feature | geometry edit: pens only. | - | not proven | - | - | not landed |
| `standing-desk-worker` | 9: 4 volumes-connected, 3 volumes-structure-coverage, 1 print range-end-feature, 1 volumes-thermal-coverage | Standing desk worker. The typing fingers rest on the keys: the laptop base is 20.5 mm high with its keys (it was 18 mm and the fingertips hovered 3.2 mm above it). Body 1:200: the mitten hands are typing hands, their bent fingers reaching down to the keys. Structure 1:500: each forearm bears on the laptop through one joint for the hand, which has no bones at this scale. Structure, every scale: the mass of the desk (37.5 kg) hung as one ball in the air between the columns, at the centre of gravity of the frame, up to 24 mm outside everything the body shows; it is now two lumps, one inside each lifting column at the same height, whose common centre is that centre of gravity. Thermal 1:50: the handset is a keypad of the desktop edge, not a drive; it counts with the desktop, so the drives and their control box have the surface their region declares (0.123 m² against 0.097 m² before). | - | not proven | - | - | not landed |
| `sunbather-on-towel` | 14: 10 volumes-structure-coverage, 4 print range-end-feature | Sunbather on towel. The skeleton of the bare feet and of the hands lay up to 85 mm outside the flesh. Feet: the bare foot is a flat wedge whose sole passes 38 mm under the ankle, yet its bones were those of a shod foot, 20 to 29 mm lower, and the forefoot bone of the rig ran 57 mm beyond the ball where the toes end after 26 mm. The forefoot bone is 26 mm long, the mass of the foot lies 12 mm above the bone axis, heel bone, tarsus, metatarsals and toe bones lie on the middle line of the wedge at 1:50 and 1:100, and the coarse members end with the foot. Legs and back: the bare leg ended 29 mm above the ankle joint, so the end of the shin bone and the inner ankle bone stood bare between leg and foot: 1:50 and 1:100 have the ankle (body solid `ankle`, drawn from the body in all three views). At 1:50 eleven spinous processes ended up to 17 mm outside the back and are as long as the back is deep, and the upper angle of each shoulder blade follows the rib cage forward by 14 mm. Hands: the finger bones were one board of 171 by 96 mm over fingers and thumb, whose corner beside the thumb held no finger. At 1:100 each finger and the thumb is one straight ray on its own bones (the fingers lie straight in every pose), at 1:200 a plate in the mitten hand and a thumb ray that ends where the mitten ends. | - | not proven | - | - | not landed |
| `surveyor-with-total-station` | 5: 3 print range-end-feature, 2 volumes-connected | Surveyor with total station. 1:50: the carrying handle spans from one standard to the other (it floated between them), and the telescope turns on its trunnion axle, which runs through both standards (the telescope hung 15 mm clear of each). | - | not proven | - | - | not landed |
| `tennis-player` | 5: 5 print range-end-feature | geometry edit: pens only. | - | not proven | - | - | not landed |
| `tour-guide` | 3: 3 print range-end-gap | geometry edit: pens only. | - | not proven | - | - | not landed |
| `traveller-with-rolling-suitcase` | 2: 2 print range-end-feature | geometry edit: pens only. | - | not proven | - | - | not landed |
| `volleyball-player` | 2: 2 print range-end-feature | geometry edit: pens only. | - | not proven | - | - | not landed |
| `waiter-with-tray` | 2: 2 print range-end-feature | geometry edit: pens only. | - | not proven | - | - | not landed |
| `walking-toddler` | 3: 3 print range-end-feature | geometry edit: pens only. | - | not proven | - | - | not landed |
| `worker-with-jackhammer` | 6: 4 print range-end-feature, 2 volumes-thermal-coverage | Worker with jackhammer. The region of the T-handle declares 0.07 m², the surface of a round handle tube of 34 mm over its 660 mm. 1:50: the two rubber grips, the only solids of the region, are 165 mm long instead of 135 mm (0.052 m² was 25 % short), as long as the hands and their cuffs that hold them. 1:100: the handle, one solid there, is the round tube it is (36 mm) instead of a square bar, whose surface was 39 % over. | - | not proven | - | - | not landed |

## Left

In progress: candidates are being proven and landed; this section is rewritten when the lane ends.

## Every issue of the first run

One line per issue as the validation printed it (shortened to 330 characters).

### barista (5)

- PRINT range-end-feature representations.500.validRange: The feature of cup is 0.195 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.structure: The structure of 1:50 has an open load path: 1 group of members and joints reaches neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without su
- VOLUMES volumes-connected 1:100 volumes-connected volumes.100.structure: The structure of 1:100 has an open load path: 2 groups of members and joints reach neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without 
- VOLUMES volumes-connected 1:200 volumes-connected volumes.200.body: The body of 1:200 is not one connected object: 1 group of solids touches neither the rest of the body nor the ground nor a contact or support anchor (contact tolerance 6.0 mm); worst: "milk-jug" (+1) 10.4 mm from "hand-l". Join every part to what carries it.
- VOLUMES volumes-connected 1:200 volumes-connected volumes.200.structure: The structure of 1:200 has an open load path: 1 group of members and joints reaches neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without

### beach-volleyball-player (2)

- PRINT range-end-feature representations.500.validRange: The feature of shorts is 0.182 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.100.validRange: The gap of upper-arm-l+upper-arm-l-part-2 is 0.117 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### construction-worker-with-shovel (5)

- PRINT range-end-feature representations.500.validRange: The feature of shoe-r is 0.180 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of thigh-r is 0.184 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of shank-l is 0.198 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.50.validRange: The gap of chin+lips is 0.120 mm at 1:20, the end of the declared range of 1:50, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.50.validRange: The gap of thumb-l-1+finger-l-0b is 0.006 mm at 1:75, the end of the declared range of 1:50, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### e-scooter-rider (5)

- PRINT range-end-feature representations.500.validRange: The feature of glove-l is 0.172 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of bars is 0.170 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of stem is 0.184 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of shoe-toe-r is 0.198 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- VOLUMES volumes-views-disagree 1:50 volumes-views-disagree representations.50: The front and the plan of 1:50 disagree on the width of the asset: 453 mm against 444 mm (more than 9.1 mm); repair the 2D drawing, no 3D model can agree with both.

### elderly-person-knitting (1)

- PRINT range-end-feature representations.500.validRange: The feature of work is 0.194 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### hiker-with-trekking-poles (9)

- PRINT range-end-feature representations.500.validRange: The feature of shank-r is 0.198 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.200.validRange: The feature of pole-l-tube is 0.198 mm at 1:150, the end of the declared range of 1:200, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.200.validRange: The feature of pole-r-tube is 0.198 mm at 1:150, the end of the declared range of 1:200, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.200.validRange: The feature of pole-l-tube is 0.169 mm at 1:350, the end of the declared range of 1:200, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.200.validRange: The feature of pole-r-tube is 0.169 mm at 1:350, the end of the declared range of 1:200, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.structure: The structure of 1:50 has an open load path: 3 groups of members and joints reach neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without sup
- VOLUMES volumes-connected 1:100 volumes-connected volumes.100.structure: The structure of 1:100 has an open load path: 1 group of members and joints reaches neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without
- VOLUMES volumes-connected 1:200 volumes-connected volumes.200.structure: The structure of 1:200 has an open load path: 1 group of members and joints reaches neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without
- VOLUMES volumes-connected 1:200 volumes-connected volumes.200.structure: 2 groups of members and joints of the structure of 1:200 have their own load path to a support solid, the ground or an anchor but pass within 30.0 mm (one smallest feature) of the members, joints or supports of the rest of the structure without touching the

### leaning-person (1)

- PRINT range-end-feature representations.500.validRange: The feature of phone is 0.196 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### mobility-scooter-user (47)

- PRINT nominal-gap representations.500.validRange: The gap of basket-rim-0-1+basket-wire-0-1 is 0.066 mm at 1:500, the nominal scale of this band, below the office-laser minimum 0.15 mm: redraw the band.
- PRINT nominal-gap representations.500.validRange: The gap of basket-rim-1-1+basket-wire-0-1 is 0.095 mm at 1:500, the nominal scale of this band, below the office-laser minimum 0.15 mm: redraw the band.
- PRINT nominal-gap representations.500.validRange: The gap of basket-wire-0-1+basket-post-1 is 0.065 mm at 1:500, the nominal scale of this band, below the office-laser minimum 0.15 mm: redraw the band.
- PRINT nominal-gap representations.500.validRange: The gap of basket-wire-0-1+basket-wire-1-1 is 0.077 mm at 1:500, the nominal scale of this band, below the office-laser minimum 0.15 mm: redraw the band.
- PRINT nominal-gap representations.500.validRange: The gap of basket-post-2+basket-wire-2-1 is 0.065 mm at 1:500, the nominal scale of this band, below the office-laser minimum 0.15 mm: redraw the band.
- PRINT nominal-feature representations.500.validRange: The feature of basket-wire-2-1 is 0.135 mm at 1:500, the nominal scale of this band, below the office-laser minimum 0.2 mm: redraw the band.
- PRINT nominal-feature representations.500.validRange: The feature of basket-post-2 is 0.163 mm at 1:500, the nominal scale of this band, below the office-laser minimum 0.2 mm: redraw the band.
- PRINT nominal-feature representations.500.validRange: The feature of basket-post-3 is 0.163 mm at 1:500, the nominal scale of this band, below the office-laser minimum 0.2 mm: redraw the band.
- PRINT nominal-feature representations.500.validRange: The feature of basket-wire-0-1 is 0.136 mm at 1:500, the nominal scale of this band, below the office-laser minimum 0.2 mm: redraw the band.
- PRINT nominal-feature representations.500.validRange: The feature of basket-post-1 is 0.166 mm at 1:500, the nominal scale of this band, below the office-laser minimum 0.2 mm: redraw the band.
- PRINT nominal-feature representations.500.validRange: The feature of basket-post-0 is 0.166 mm at 1:500, the nominal scale of this band, below the office-laser minimum 0.2 mm: redraw the band.
- PRINT range-end-gap representations.500.validRange: The gap of basket-wire-0-1+basket-post-1 is 0.148 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.500.validRange: The gap of basket-post-2+basket-wire-2-1 is 0.148 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of basket-wire-2-1 is 0.144 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of basket-post-2 is 0.177 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of basket-post-3 is 0.177 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of basket is 0.156 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of basket-rim-1-1 is 0.152 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of bumper is 0.170 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.500.validRange: The gap of basket-rim-0-0+basket-rim-1-1 is 0.114 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.500.validRange: The gap of basket-rim-0-1+basket-rim-1-0 is 0.116 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.500.validRange: The gap of basket-rim-0-1+basket-rim-1-1 is 0.115 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.500.validRange: The gap of basket-rim-1-1+basket-rim-1-3 is 0.094 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.500.validRange: The gap of basket-rim-1-3+basket-post-1 is 0.098 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.500.validRange: The gap of basket-rim-1-3+basket-wire-1-1 is 0.097 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of basket-wire-2-1 is 0.133 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of basket-post-2 is 0.140 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of basket-post-3 is 0.147 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of basket-wire-1-1 is 0.130 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of basket-wire-0-1 is 0.133 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of basket-post-1 is 0.148 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of basket-post-0 is 0.148 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of backrest is 0.184 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.200.validRange: The gap of basket-wire-0-1+basket-post-1 is 0.100 mm at 1:350, the end of the declared range of 1:200, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.200.validRange: The gap of basket-wire-0-1+basket-wire-1-1 is 0.117 mm at 1:350, the end of the declared range of 1:200, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.200.validRange: The gap of basket-post-2+basket-wire-2-1 is 0.100 mm at 1:350, the end of the declared range of 1:200, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.200.validRange: The gap of basket-rim-1-1+basket-wire-0-1 is 0.146 mm at 1:350, the end of the declared range of 1:200, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.200.validRange: The feature of basket-wire-2-1 is 0.194 mm at 1:350, the end of the declared range of 1:200, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.200.validRange: The feature of seat-base is 0.192 mm at 1:350, the end of the declared range of 1:200, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.100.validRange: The gap of basket-wire-0-1+basket-wire-0-2 is 0.126 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.100.validRange: The gap of basket-wire-0-2+basket-wire-0-3 is 0.114 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.100.validRange: The gap of basket-wire-0-3+basket-post-1 is 0.105 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.100.validRange: The gap of basket-post-2+basket-wire-2-1 is 0.105 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.100.validRange: The gap of basket-wire-2-1+basket-wire-2-2 is 0.114 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.100.validRange: The gap of basket-wire-2-2+basket-wire-2-3 is 0.126 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.50.validRange: The feature of cap-cuff is 0.190 mm at 1:75, the end of the declared range of 1:50, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT unsuitable $.representations.500: the product refuses to draw 1:500 (min feature 0.135 mm, min gap 0.06486303820119191 mm, min stroke 0.13 mm against the default print profile)

### painter-at-easel (2)

- PRINT range-end-feature representations.500.validRange: The feature of easel-leg-back is 0.165 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.200.validRange: The feature of palette is 0.198 mm at 1:350, the end of the declared range of 1:200, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### parent-with-child-on-shoulders (5)

- PRINT range-end-feature representations.500.validRange: The feature of jeans-thigh-l is 0.182 mm at 1:300, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of toddler-boot-shaft-r is 0.186 mm at 1:300, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of toddler-suit is 0.185 mm at 1:300, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of toddler-pompom is 0.186 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- VOLUMES volumes-monotonic 1:100 volumes-monotonic volumes.100.structure: The structure of 1:100 (280 solids, 127152 triangles) is not simpler than 1:50 (346, 118872); a coarser scale never grows and one count must drop unless a decision starts with "Minimal:".

### parent-with-stroller (10)

- PRINT range-end-feature representations.500.validRange: The feature of canopy is 0.196 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.100.validRange: The gap of finger-l-4+finger-l-1 is 0.035 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.100.validRange: The gap of finger-r-4+finger-r-1 is 0.040 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.structure: The structure of 1:50 has an open load path: 15 groups of members and joints reach neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without su
- VOLUMES volumes-connected 1:100 volumes-connected volumes.100.body: The body of 1:100 is not one connected object: 2 groups of solids touch neither the rest of the body nor the ground nor a contact or support anchor (contact tolerance 3.0 mm); worst: "child-hand-l" (+2) 6.2 mm from "child-arm-l-distal", "child-trunk" (+23) 6.2 m
- VOLUMES volumes-connected 1:100 volumes-connected volumes.100.structure: The structure of 1:100 has an open load path: 10 groups of members and joints reach neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without
- VOLUMES volumes-connected 1:100 volumes-connected volumes.100.structure: 2 groups of members and joints of the structure of 1:100 have their own load path to a support solid, the ground or an anchor but pass within 15.0 mm (one smallest feature) of the members, joints or supports of the rest of the structure without touching the
- VOLUMES volumes-connected 1:200 volumes-connected volumes.200.body: The body of 1:200 is not one connected object: 1 group of solids touches neither the rest of the body nor the ground nor a contact or support anchor (contact tolerance 6.0 mm); worst: "child-trunk" (+20) 11.7 mm from "front-leg-r". Join every part to what carrie
- VOLUMES volumes-connected 1:200 volumes-connected volumes.200.structure: The structure of 1:200 has an open load path: 4 groups of members and joints reach neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without 
- VOLUMES volumes-connected 1:500 volumes-connected volumes.500.structure: The structure of 1:500 has an open load path: 2 groups of members and joints reach neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without 

### person-carrying-ladder (5)

- PRINT range-end-feature representations.500.validRange: The feature of upper-arm-r is 0.198 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.500.validRange: The gap of feet+ladder-aluminium-rail is 0.090 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.100.validRange: The gap of foot-upper+foot-lower is 0.003 mm at 1:75, the end of the declared range of 1:100, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.50.validRange: The gap of finger-l-0b+thumb-l-1 is 0.010 mm at 1:75, the end of the declared range of 1:50, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.50.validRange: The gap of foot-upper+foot-lower is 0.012 mm at 1:75, the end of the declared range of 1:50, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### person-carrying-shopping-bags (3)

- PRINT range-end-feature representations.500.validRange: The feature of bag-handle-front-r is 0.190 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.100.validRange: The gap of bag-handle-outer-l+bag-handle-inner-l is 0.133 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.50.validRange: The feature of baguette-tip-l is 0.192 mm at 1:75, the end of the declared range of 1:50, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### person-drinking-coffee (1)

- PRINT range-end-feature representations.500.validRange: The feature of hand-r is 0.178 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### person-hanging-laundry (3)

- PRINT range-end-feature representations.500.validRange: The feature of laundry-mound is 0.188 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of shirt is 0.176 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of clothesline is 0.175 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### person-on-crutches (4)

- PRINT range-end-feature representations.500.validRange: The feature of crutch-tip-r is 0.161 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of crutch-tip-l is 0.163 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.50.validRange: The gap of crutch-clip-l+crutch-detent-l is 0.121 mm at 1:75, the end of the declared range of 1:50, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.50.validRange: The gap of crutch-clip-r+crutch-detent-r is 0.121 mm at 1:75, the end of the declared range of 1:50, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### person-pushing-bicycle (34)

- PRINT range-end-feature representations.500.validRange: The feature of fork-crown is 0.184 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of pedal-n is 0.180 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of handlebar-r-5 is 0.185 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of crank-axle is 0.190 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of saddle is 0.195 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of fork-l is 0.182 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of fork-r is 0.182 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of handlebar-r-2 is 0.173 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of handlebar-l-2 is 0.177 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of wheel-f-1 is 0.166 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of wheel-f-2 is 0.167 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of fender-r is 0.198 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.100.validRange: The feature of crank-axle is 0.194 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.50.validRange: The gap of finger-r-1+finger-r-2 is 0.040 mm at 1:20, the end of the declared range of 1:50, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.50.validRange: The gap of finger-r-2+finger-r-3 is 0.061 mm at 1:20, the end of the declared range of 1:50, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.50.validRange: The feature of dropout-r is 0.138 mm at 1:20, the end of the declared range of 1:50, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.50.validRange: The feature of lamp-bracket is 0.167 mm at 1:20, the end of the declared range of 1:50, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.50.validRange: The feature of dropout-l is 0.164 mm at 1:20, the end of the declared range of 1:50, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.50.validRange: The feature of stand-bracket is 0.140 mm at 1:20, the end of the declared range of 1:50, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.50.validRange: The feature of pedal-plate-n-2 is 0.172 mm at 1:75, the end of the declared range of 1:50, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.50.validRange: The feature of brake-r is 0.166 mm at 1:75, the end of the declared range of 1:50, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.50.validRange: The feature of stand-pivot is 0.170 mm at 1:75, the end of the declared range of 1:50, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.body: The body of 1:50 is not one connected object: 1 group of solids touches neither the rest of the body nor the ground nor a contact or support anchor (contact tolerance 1.5 mm); worst: "saddle" (+5) 2.2 mm from "saddle-clamp". Join every part to what carries it.
- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.body: 2 groups of body solids of 1:50 stand on their own (on the ground or at an anchor) but within 7.5 mm (one smallest feature) of the rest without touching it (contact tolerance 1.5 mm), a gap no drawing of this scale shows: "stand-bracket" (+5) 2.5 mm from "chainsta
- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.structure: The structure of 1:50 has an open load path: 6 groups of members and joints reach neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without sup
- VOLUMES volumes-connected 1:100 volumes-connected volumes.100.body: The body of 1:100 is not one connected object: 4 groups of solids touch neither the rest of the body nor the ground nor a contact or support anchor (contact tolerance 3.0 mm); worst: "fender-f" 8.0 mm from "fork-crown", "pedal-f" 6.5 mm from "crank-arm-f", "peda
- VOLUMES volumes-connected 1:100 volumes-connected volumes.100.structure: The structure of 1:100 has an open load path: 3 groups of members and joints reach neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without 
- VOLUMES volumes-connected 1:100 volumes-connected volumes.100.structure: 2 groups of members and joints of the structure of 1:100 have their own load path to a support solid, the ground or an anchor but pass within 15.0 mm (one smallest feature) of the members, joints or supports of the rest of the structure without touching the
- VOLUMES volumes-connected 1:200 volumes-connected volumes.200.body: The body of 1:200 is not one connected object: 1 group of solids touches neither the rest of the body nor the ground nor a contact or support anchor (contact tolerance 6.0 mm); worst: "fender-f" 8.0 mm from "fork-crown". Join every part to what carries it.
- VOLUMES volumes-connected 1:200 volumes-connected volumes.200.body: 2 groups of body solids of 1:200 stand on the ground or at an anchor but do not touch the solids of the bone that a movable joint of the rig ties them to (contact tolerance 6.0 mm): "stand-leg-l" 19.0 mm from "tyre-r", joint stand — frame, "stand-leg-r" 11.0 mm 
- VOLUMES volumes-connected 1:200 volumes-connected volumes.200.structure: 1 group of members and joints of the structure of 1:200 has its own load path to a support solid, the ground or an anchor but passes within 30.0 mm (one smallest feature) of the members, joints or supports of the rest of the structure without touching them 
- VOLUMES volumes-connected 1:500 volumes-connected volumes.500.body: The body of 1:500 is not one connected object: 1 group of solids touches neither the rest of the body nor the ground nor a contact or support anchor (contact tolerance 15.0 mm); worst: "crank-arm-f" (+1) 25.9 mm from "chainstay-l". Join every part to what carrie
- VOLUMES volumes-connected 1:500 volumes-connected volumes.500.body: 1 group of body solids of 1:500 stands on its own (on the ground or at an anchor) but within 75.0 mm (one smallest feature) of the rest without touching it (contact tolerance 15.0 mm), a gap no drawing of this scale shows: "stand-leg-l" 19.0 mm from "tyre-r". Jo
- VOLUMES volumes-connected 1:500 volumes-connected volumes.500.structure: 1 group of members and joints of the structure of 1:500 has its own load path to a support solid, the ground or an anchor but passes within 75.0 mm (one smallest feature) of the members, joints or supports of the rest of the structure without touching them 

### person-queuing (2)

- PRINT range-end-feature representations.500.validRange: The feature of sil-shoe-l is 0.198 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of backpack is 0.194 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### person-stretching (1)

- PRINT range-end-feature representations.100.validRange: The feature of sole-l is 0.154 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### person-sweeping (4)

- PRINT range-end-feature representations.500.validRange: The feature of sil-thigh-l is 0.188 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of palm-r is 0.194 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of broom-handle is 0.170 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.body: The body of 1:50 is not one connected object: 2 groups of solids touch neither the rest of the body nor the ground nor a contact or support anchor (contact tolerance 1.5 mm); worst: "drawstring-l" 2.1 mm from "hoodie", "drawstring-r" 2.1 mm from "hoodie". Join eve

### person-taking-selfie (1)

- PRINT range-end-feature representations.500.validRange: The feature of daypack is 0.186 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### person-with-arm-sling (2)

- VOLUMES volumes-structure-coverage 1:50 volumes-structure-coverage volumes.50.structure: Member solids of 1:50 lie 25.8 mm outside the body silhouette in the plan (limit 7.5 mm); the worst are "sk-middle-proximal-r" 25.8 mm, "sk-middle-middle-r" 25.8 mm, "sk-index-proximal-r" 23.4 mm.
- VOLUMES volumes-structure-coverage 1:100 volumes-structure-coverage volumes.100.structure: Member solids of 1:100 lie 27.6 mm outside the body silhouette in the plan (limit 15.0 mm); the worst are "finger-bones-r" 27.6 mm, "finger-end-bones-r" 27.6 mm.

### person-with-guide-dog (1)

- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.body: The body of 1:50 is not one connected object: 1 group of solids touches neither the rest of the body nor the ground nor a contact or support anchor (contact tolerance 1.5 mm); worst: "hand-l-grip-pad" 3.6 mm from "hand-l-finger-2-mid". Join every part to what carr

### person-with-rollator (2)

- PRINT range-end-feature representations.500.validRange: The feature of coat-hip is 0.177 mm at 1:250, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of sleeve-l is 0.192 mm at 1:250, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### person-with-umbrella (3)

- PRINT range-end-feature representations.100.validRange: The feature of rib-back-r is 0.183 mm at 1:75, the end of the declared range of 1:100, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.100.validRange: The feature of rib-l-2 is 0.188 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.100.validRange: The feature of rib-r-2 is 0.188 mm at 1:150, the end of the declared range of 1:100, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### photographer-with-camera (1)

- PRINT range-end-gap representations.50.validRange: The gap of camera-prism+camera-eyepiece is 0.046 mm at 1:20, the end of the declared range of 1:50, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### picnicker-sitting-on-ground (2)

- PRINT range-end-feature representations.500.validRange: The feature of apple is 0.199 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.200.validRange: The feature of blanket is 0.198 mm at 1:350, the end of the declared range of 1:200, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### presenter-at-flipchart (10)

- VOLUMES volumes-structure-coverage 1:50 volumes-structure-coverage volumes.50.structure: Member solids of 1:50 lie 14.3 mm outside the body silhouette in the elevation (limit 7.5 mm); the worst are "scapula-r" 14.3 mm, "easel-feet-bar" 9.4 mm.
- VOLUMES volumes-structure-coverage 1:50 volumes-structure-coverage volumes.50.structure: Member solids of 1:50 lie 7.7 mm outside the body silhouette in the front (limit 7.5 mm); the worst are "easel-feet-bar" 7.7 mm.
- VOLUMES volumes-structure-coverage 1:50 volumes-structure-coverage volumes.50.structure: Member solids of 1:50 lie 329.8 mm outside the body silhouette in the plan (limit 7.5 mm); the worst are "easel-feet-bar" 329.8 mm, "st-lift" 73.1 mm.
- VOLUMES volumes-structure-coverage 1:100 volumes-structure-coverage volumes.100.structure: Member solids of 1:100 lie 326.6 mm outside the body silhouette in the plan (limit 15.0 mm); the worst are "easel-feet-bar" 326.6 mm, "st-lift" 71.3 mm.
- VOLUMES volumes-structure-coverage 1:200 volumes-structure-coverage volumes.200.structure: Member solids of 1:200 lie 323.3 mm outside the body silhouette in the plan (limit 30.0 mm); the worst are "easel-feet-bar" 323.3 mm, "st-lift" 74.3 mm.
- VOLUMES volumes-structure-coverage 1:500 volumes-structure-coverage volumes.500.structure: Member solids of 1:500 lie 329.5 mm outside the body silhouette in the plan (limit 75.0 mm); the worst are "easel-feet-bar" 329.5 mm, "st-lift" 128.6 mm.
- VOLUMES volumes-structure-coverage 1:500 volumes-structure-coverage volumes.500.structure[21].members: Member solid "hand-bones-r" of 1:500 names bone "marker" in `members` but does not hold it: the bone runs up to 82.1 mm away from the solid (limit 75.0 mm, one smallest feature). A member solid spans only bones that lie in it o
- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.body: The body of 1:50 is not one connected object: 1 group of solids touches neither the rest of the body nor the ground nor a contact or support anchor (contact tolerance 1.5 mm); worst: "hand-l-index" 2.4 mm from "hand-l-middle". Join every part to what carries it.
- VOLUMES volumes-connected 1:100 volumes-connected volumes.100.structure: The structure of 1:100 has an open load path: 1 group of members and joints reaches neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without
- VOLUMES volumes-connected 1:100 volumes-connected volumes.100.structure: 1 group of members and joints of the structure of 1:100 has its own load path to a support solid, the ground or an anchor but passes within 15.0 mm (one smallest feature) of the members, joints or supports of the rest of the structure without touching them 

### runner-with-blade-prosthesis (1)

- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.body: The body of 1:50 is not one connected object: 1 group of solids touches neither the rest of the body nor the ground nor a contact or support anchor (contact tolerance 1.5 mm); worst: "forearm-l-pad" 2.7 mm from "forearm-l". Join every part to what carries it.

### running-child (2)

- PRINT range-end-feature representations.500.validRange: The feature of forearm-l is 0.174 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- VOLUMES volumes-views-disagree 1:50 volumes-views-disagree representations.50: The elevation and the plan of 1:50 disagree on the length of the asset: 670 mm against 656 mm (more than 13.4 mm); repair the 2D drawing, no 3D model can agree with both.

### schoolchild-with-backpack (4)

- VOLUMES volumes-structure-coverage 1:50 volumes-structure-coverage volumes.50.structure: Member solids of 1:50 lie 43.8 mm outside the body silhouette in the elevation (limit 7.5 mm); the worst are "sk-strap-l" 43.8 mm, "sk-strap-r" 43.8 mm.
- VOLUMES volumes-structure-coverage 1:100 volumes-structure-coverage volumes.100.structure: Member solids of 1:100 lie 47.3 mm outside the body silhouette in the elevation (limit 15.0 mm); the worst are "sk-strap-l" 47.3 mm, "sk-strap-r" 47.3 mm.
- VOLUMES volumes-structure-coverage 1:100 volumes-structure-coverage volumes.100.structure: Member solids of 1:100 lie 15.5 mm outside the body silhouette in the plan (limit 15.0 mm); the worst are "sk-strap-l" 15.5 mm.
- VOLUMES volumes-structure-coverage 1:200 volumes-structure-coverage volumes.200.structure: Member solids of 1:200 lie 45.9 mm outside the body silhouette in the elevation (limit 30.0 mm); the worst are "sk-strap-l" 45.9 mm, "sk-strap-r" 45.9 mm.

### standing-adult (1)

- PRINT range-end-feature representations.500.validRange: The feature of sil-body is 0.197 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### standing-desk-worker (9)

- PRINT range-end-feature representations.200.validRange: The feature of laptop-base is 0.196 mm at 1:150, the end of the declared range of 1:200, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- VOLUMES volumes-thermal-coverage 1:50 volumes-thermal-coverage volumes.50.thermal: The outer surface of region "desk-drive" at 1:50 is 0.123 m² against areaM2 0.0973 m² (deviation 26 %, limit 15 %).
- VOLUMES volumes-structure-coverage 1:50 volumes-structure-coverage volumes.50.structure: Member solids of 1:50 lie 9.4 mm outside the body silhouette in the elevation (limit 7.5 mm); the worst are "mass-desk" 9.4 mm.
- VOLUMES volumes-structure-coverage 1:50 volumes-structure-coverage volumes.50.structure: Member solids of 1:50 lie 24.4 mm outside the body silhouette in the front (limit 7.5 mm); the worst are "mass-desk" 24.4 mm.
- VOLUMES volumes-structure-coverage 1:100 volumes-structure-coverage volumes.100.structure: Member solids of 1:100 lie 22.5 mm outside the body silhouette in the front (limit 15.0 mm); the worst are "mass-desk" 22.5 mm.
- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.body: 1 group of body solids of 1:50 stands on the ground or at an anchor but does not touch the solids of the bone that a movable joint of the rig ties it to (contact tolerance 1.5 mm): "desk-top" (+15) 3.2 mm from "skin-ring-distal-l", joint desk — pelvis. What a join
- VOLUMES volumes-connected 1:100 volumes-connected volumes.100.body: 1 group of body solids of 1:100 stands on the ground or at an anchor but does not touch the solids of the bone that a movable joint of the rig ties it to (contact tolerance 3.0 mm): "desk-top" (+11) 3.8 mm from "skin-ring-distal-l", joint desk — pelvis. What a j
- VOLUMES volumes-connected 1:200 volumes-connected volumes.200.body: 1 group of body solids of 1:200 stands on the ground or at an anchor but does not touch the solids of the bone that a movable joint of the rig ties it to (contact tolerance 6.0 mm): "desk-top" (+9) 31.7 mm from "hand-r", joint desk — pelvis. What a joint holds t
- VOLUMES volumes-connected 1:500 volumes-connected volumes.500.structure: 1 group of members and joints of the structure of 1:500 has its own load path to a support solid, the ground or an anchor but passes within 75.0 mm (one smallest feature) of the members, joints or supports of the rest of the structure without touching them 

### sunbather-on-towel (14)

- PRINT range-end-feature representations.500.validRange: The feature of pelvis-1 is 0.194 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of neck-2 is 0.184 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of pelvis-2 is 0.181 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of torso-1 is 0.198 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- VOLUMES volumes-structure-coverage 1:50 volumes-structure-coverage volumes.50.structure: Member solids of 1:50 lie 33.9 mm outside the body silhouette in the elevation (limit 7.5 mm); the worst are "toe-bones-l-1" 33.9 mm, "toe-bones-r-1" 33.9 mm, "toe-bones-l-2" 30.1 mm.
- VOLUMES volumes-structure-coverage 1:50 volumes-structure-coverage volumes.50.structure: Member solids of 1:50 lie 19.5 mm outside the body silhouette in the front (limit 7.5 mm); the worst are "toe-bones-l-1" 19.5 mm, "toe-bones-r-1" 19.5 mm, "toe-bones-l-2" 13.1 mm.
- VOLUMES volumes-structure-coverage 1:50 volumes-structure-coverage volumes.50.structure: Member solids of 1:50 lie 24.6 mm outside the body silhouette in the plan (limit 7.5 mm); the worst are "toe-bones-l-1" 24.6 mm, "toe-bones-r-1" 24.6 mm, "toe-bones-l-2" 22.5 mm.
- VOLUMES volumes-structure-coverage 1:100 volumes-structure-coverage volumes.100.structure: Member solids of 1:100 lie 38.2 mm outside the body silhouette in the elevation (limit 15.0 mm); the worst are "finger-bones-l" 38.2 mm, "finger-bones-r" 38.2 mm, "toe-bones-l" 29.8 mm.
- VOLUMES volumes-structure-coverage 1:100 volumes-structure-coverage volumes.100.structure: Member solids of 1:100 lie 22.8 mm outside the body silhouette in the front (limit 15.0 mm); the worst are "finger-bones-l" 22.8 mm, "finger-bones-r" 22.8 mm.
- VOLUMES volumes-structure-coverage 1:100 volumes-structure-coverage volumes.100.structure: Member solids of 1:100 lie 22.5 mm outside the body silhouette in the plan (limit 15.0 mm); the worst are "toe-bones-l" 22.5 mm, "toe-bones-r" 22.5 mm.
- VOLUMES volumes-structure-coverage 1:200 volumes-structure-coverage volumes.200.structure: Member solids of 1:200 lie 67.9 mm outside the body silhouette in the elevation (limit 30.0 mm); the worst are "toe-bones-l" 67.9 mm, "toe-bones-r" 67.9 mm, "finger-bones-l" 39.9 mm.
- VOLUMES volumes-structure-coverage 1:200 volumes-structure-coverage volumes.200.structure: Member solids of 1:200 lie 37.0 mm outside the body silhouette in the front (limit 30.0 mm); the worst are "finger-bones-l" 37.0 mm, "finger-bones-r" 37.0 mm.
- VOLUMES volumes-structure-coverage 1:200 volumes-structure-coverage volumes.200.structure: Member solids of 1:200 lie 52.5 mm outside the body silhouette in the plan (limit 30.0 mm); the worst are "toe-bones-l" 52.5 mm, "toe-bones-r" 52.5 mm.
- VOLUMES volumes-structure-coverage 1:500 volumes-structure-coverage volumes.500.structure: Member solids of 1:500 lie 85.0 mm outside the body silhouette in the elevation (limit 75.0 mm); the worst are "toe-bones-l" 85.0 mm, "toe-bones-r" 85.0 mm.

### surveyor-with-total-station (5)

- PRINT range-end-feature representations.500.validRange: The feature of collar is 0.192 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of shoe-toe-l is 0.194 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of leg-a is 0.190 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.body: The body of 1:50 is not one connected object: 1 group of solids touches neither the rest of the body nor the ground nor a contact or support anchor (contact tolerance 1.5 mm); worst: "handle" 40.0 mm from "standard-r". Join every part to what carries it.
- VOLUMES volumes-connected 1:50 volumes-connected volumes.50.structure: The structure of 1:50 has an open load path: 2 groups of members and joints reach neither a support solid nor the ground nor a contact or support anchor (directly or through one body solid that stands there) through touching solids, nor, in a list without sup

### tennis-player (5)

- PRINT range-end-feature representations.500.validRange: The feature of shoe-toe-r is 0.199 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of shoe-toe-l is 0.199 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of racket is 0.183 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of hair-top is 0.199 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of hand-l is 0.200 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### tour-guide (3)

- PRINT range-end-gap representations.100.validRange: The gap of hand-r-index+hand-r-thumb is 0.026 mm at 1:75, the end of the declared range of 1:100, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.50.validRange: The gap of hand-r-thenar+hand-r-middle is 0.073 mm at 1:75, the end of the declared range of 1:50, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-gap representations.50.validRange: The gap of hand-r-index+hand-r-little is 0.120 mm at 1:75, the end of the declared range of 1:50, below the office-laser minimum 0.15 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### traveller-with-rolling-suitcase (2)

- PRINT range-end-feature representations.500.validRange: The feature of wheels is 0.162 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of hand-l is 0.186 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### volleyball-player (2)

- PRINT range-end-feature representations.500.validRange: The feature of shoe-toe-l is 0.195 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of shoe-toe-r is 0.195 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### waiter-with-tray (2)

- PRINT range-end-feature representations.500.validRange: The feature of palm-l is 0.170 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of sil-thigh-l is 0.199 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### walking-toddler (3)

- PRINT range-end-feature representations.500.validRange: The feature of shoe-l is 0.177 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of sleeve-r is 0.188 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of sleeve-l is 0.184 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).

### worker-with-jackhammer (6)

- PRINT range-end-feature representations.500.validRange: The feature of hand-l is 0.188 mm at 1:350, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of t-bar is 0.192 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of shank-l is 0.184 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- PRINT range-end-feature representations.500.validRange: The feature of shank-r is 0.186 mm at 1:1000, the end of the declared range of 1:500, below the office-laser minimum 0.2 mm: redraw the band so it prints over its whole range (narrowing the range opens a hole, rule valid-range-gap).
- VOLUMES volumes-thermal-coverage 1:50 volumes-thermal-coverage volumes.50.thermal: The outer surface of region "breaker-grips" at 1:50 is 0.052 m² against areaM2 0.07 m² (deviation 25 %, limit 15 %).
- VOLUMES volumes-thermal-coverage 1:100 volumes-thermal-coverage volumes.100.thermal: The outer surface of region "breaker-grips" at 1:100 is 0.098 m² against areaM2 0.07 m² (deviation 39 %, limit 30 %).
