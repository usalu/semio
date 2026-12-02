# 🧾️ Retro 02-humans (worker retro-c)

Chunk `02-humans`, scales 50, 100, 200, 500: `cyclist`, `dancer`, `doctor-with-clipboard`, `e-scooter-rider`, `elderly-person-knitting`
(`S/🗂️catalog/👤️humans/<slug>/🎭️styles/retro/🔣️.json`, all new files). Every number is typed by hand in `T2/🧰️retro/<slug>.py`, one
function per scale; `T2/🧰️retro/retro_c_kit.py` only bends hand-set points into curves, expresses them in the rest frame of the bone and
writes one scale of the file. Study sheets came from `retro-b-study.ts` (boxes and rest frames only, no geometry was read).

## How the figures are built

Every part is stated once and stands as the 2D shape of all three views and as the 3D solid of the same scale: limbs, necks, collars, stem
are turned tapers (`revolved` shape = `revolve` solid), trunks, shoes, helmets, tubes are `loft` shapes = `loft` solids, plates (bench planks,
clipboard, deck, mudguards, cranks, pedals, noses) are `extruded` shapes = `extrude` solids, heads and hair are ellipsoids drawn as their stack
of level cuts, wheels are rings and discs about the wheel bone. Only face marks, lapels, fringes, buttons and pocket strokes are flat shapes
of one view (with beads or rods as their 3D twins). So 2D and 3D are one figure in every pose and clip instant by construction.
No `weights` are used: every part rides on one bone and overlaps its neighbour with a ball end.

## Result (default pose; envelope tolerance 0.1; silhouette = 3D against 2D of the same scale)

| Asset | Scale | 2D shapes E / F / P | 3D solids | 2D envelope E / F / P | 3D envelope (z, y, x) | Silhouette E / F / P |
|---|---|---|---|---|---|---|
| cyclist | 50 | 59 / 60 / 57 | 60 | 0.4 / 0.5 / 0.5 % | 0.5 / 0.5 / 0.4 % | 0.0 / 0.0 / 0.0 % |
| | 100 | 53 / 53 / 52 | 54 | 0.5 / 0.5 / 0.5 % | 0.0 / 0.6 / 0.5 % | 0.1 / 0.1 / 0.0 % |
| | 200 | 37 / 37 / 37 | 37 | 0.4 / 0.6 / 0.4 % | 0.1 / 0.7 / 0.4 % | 0.1 / 0.1 / 0.0 % |
| | 500 | 26 / 26 / 26 | 26 | 1.2 / 4.4 / 5.2 % | 5.6 / 0.1 / 1.3 % | 0.0 / 0.0 / 0.0 % |
| dancer | 50 | 32 / 34 / 30 | 33 | 1.0 / 1.0 / 0.9 % | 1.1 / 0.1 / 5.0 % | 0.1 / 0.1 / 0.0 % |
| | 100 | 30 / 31 / 29 | 31 | 0.4 / 0.5 / 0.3 % | 0.7 / 0.1 / 4.9 % | 0.1 / 0.1 / 0.0 % |
| | 200 | 23 / 23 / 23 | 23 | 0.9 / 1.8 / 1.8 % | 0.4 / 0.1 / 2.2 % | 0.1 / 0.1 / 0.0 % |
| | 500 | 17 / 17 / 17 | 17 | 0.6 / 1.7 / 1.8 % | 1.3 / 0.1 / 3.3 % | 0.1 / 0.1 / 0.1 % |
| doctor-with-clipboard | 50 | 32 / 43 / 32 | 38 | 2.5 / 3.3 / 3.3 % | 3.3 / 0.1 / 0.3 % | 0.1 / 0.1 / 0.0 % |
| | 100 | 27 / 30 / 26 | 30 | 2.4 / 3.3 / 3.3 % | 3.3 / 0.0 / 0.2 % | 0.0 / 0.0 / 0.0 % |
| | 200 | 16 / 18 / 16 | 17 | 2.5 / 2.9 / 2.9 % | 3.3 / 0.0 / 0.3 % | 0.3 / 0.3 / 0.0 % |
| | 500 | 14 / 14 / 14 | 14 | 3.5 / 3.4 / 3.6 % | 3.4 / 0.0 / 0.3 % | 0.3 / 0.3 / 0.0 % |
| e-scooter-rider | 50 | 38 / 38 / 35 | 38 | 1.1 / 0.9 / 1.5 % | 0.9 / 0.6 / 1.3 % | 0.2 / 0.0 / 0.2 % |
| | 100 | 34 / 34 / 33 | 35 | 1.0 / 0.6 / 1.0 % | 0.2 / 0.6 / 1.0 % | 0.0 / 0.0 / 0.0 % |
| | 200 | 28 / 28 / 28 | 28 | 0.4 / 0.6 / 0.4 % | 0.2 / 0.7 / 0.0 % | 0.0 / 0.0 / 0.0 % |
| | 500 | 25 / 25 / 25 | 25 | 0.3 / 0.8 / 0.8 % | 0.2 / 0.2 / 0.0 % | 0.3 / 0.3 / 0.0 % |
| elderly-person-knitting | 50 | 41 / 46 / 37 | 44 | 0.5 / 0.2 / 0.5 % | 0.0 / 0.2 / 0.5 % | 0.1 / 0.1 / 0.0 % |
| | 100 | 36 / 37 / 35 | 37 | 0.4 / 0.1 / 0.4 % | 0.0 / 0.0 / 0.4 % | 0.1 / 0.1 / 0.0 % |
| | 200 | 29 / 29 / 29 | 29 | 0.3 / 0.3 / 0.3 % | 0.0 / 0.0 / 0.2 % | 0.3 / 0.3 / 0.0 % |
| | 500 | 24 / 24 / 24 | 24 | 1.3 / 1.3 / 0.3 % | 0.0 / 0.0 / 0.3 % | 0.4 / 0.4 / 0.0 % |

Validation: `T2/🧰️retro/proof.ts` (`validateRendition`, kernel volume validators, 2D and 3D envelope) reports 0 issues for all 20 scales;
`T2/🧰️check-styles-all.ts --style retro --asset …` reports no rendition problem (only `manifest-styles-mismatch` rows, the coordinator's
`manifest-styles.py` run). Proof sheets of every asset at every scale were opened (solid, line, two axonometric views, three overlays).

Poses and clips checked (0 issues, silhouette at most 0.4 %, nothing detached):

| Asset | Pose | Clip instant |
|---|---|---|
| cyclist | `standing-on-pedals` (all scales) | `pedal-cycle` 1.3 s |
| dancer | `passe-releve` | `pirouette` 1.2 s |
| doctor-with-clipboard | `talking-to-patient` | `look-up-and-talk` 2.5 s |
| e-scooter-rider | `kicking-off` (sheet at 50 and 200) | `kick-start` 1.5 s |
| elderly-person-knitting | `standing` (sheet at 50 and 200 opened) | `stand-up` 2.5 s |

## What was built

- **cyclist** — burnt-orange step-through frame of round bars (wave tube, seat tube, fork running through head tube and stem, two pairs of
  stays), mustard mudguard bands, tyre rings with cream whitewalls, a two-spoke cross that shows the roll, proud mustard hubs, dark carrier
  with legs, kidney saddle, bar with mustard grips, lamp bead, mustard chainring, cranks and pedals on their bones; rider: leaning teal jacket
  wedge with a cream collar, mustard hips and tapered legs, cream sock, pointed shoes on foot and toe, fist gloves, pebble head, ponytail,
  burnt-orange helmet dome with a dark peak. 1:100 drops mouth, grips, carrier legs, collar; 1:200 merges whitewall, spokes, the stay pairs
  (one bent bar), sock, peak, ponytail, lamp, face; 1:500 keeps two tyre rings, four frame bars, bar, saddle block and the rider masses.
- **dancer** — burnt-orange wedge top and waist on `chest` and `torso`, teal shorts with a dark belt on `pelvis` and shorts legs on the
  thighs, bare cream limbs (key-lined), short sleeves, mustard socks, pointed jazz shoes on foot and toe, mitten hands, pebble head with a
  brown-black hair cap, bun and mustard headband. 1:100 drops mouth and belt; 1:200 merges hand, sock, bun, face (band stays as the accent,
  52 mm high); 1:500 merges sleeves, shorts legs, neck, band.
- **doctor-with-clipboard** — cream coat as inverted wedge on `torso` over an A-line skirt on `pelvis` (key-lined), teal legs, mustard socks,
  pointed shoes, cream sleeves and mittens, teal shirt V with cream lapels and a mustard tie, brown-black stethoscope as one bent round bar
  with a mustard chest piece, three buttons, pocket strokes, pebble head with side-parted quiff; burnt-orange A4 board with cream sheet and
  dark clip on `clipboard`, mustard pen in the left hand. 1:100 drops mouth, lapels, buttons, pockets, pen, chest piece, clip; 1:200 keeps
  coat, legs, arms with the hand as ball end, shirt V, head, hair, board (36 mm thick); 1:500 is one coat loft, limbs, head, hair, board.
- **e-scooter-rider** — mustard surfboard deck plate, boomerang neck, dark fork plate, turned needle stem with a mustard knob, round bar, two
  dark discs with proud mustard hubs; rider: leaning burnt-orange jacket wedge with a dark hem, teal hips and tapered legs, cream sock,
  pointed shoes, fist gloves, pebble head, ponytail, mustard helmet dome with a dark band and chin strap stroke. 1:100 drops mouth, strap, hem,
  band; 1:200 drops face, sock, ponytail, knob; 1:500 is a straight deck slab, neck, fork, stem, bar and two discs under the rider masses.
- **elderly-person-knitting** — mustard bench: seat plank with rolled front, kidney back plank (plan-shaped plate on `backrest`), two end
  frames of tapered brown-black post, leg and rail; burnt-orange cardigan wedge on `lumbar` and `torso` with a cream shawl collar and four
  cream buttons, teal hips and legs, mustard sock, pointed shoes, mitten hands, pebble head with white (cream, key-lined) hair and bun, round
  teal glasses with a temple stroke, teal knitted panel on `work`, two dark needles on their bones, teal ball of wool with a wrap stroke.
  1:100 turns the lenses into dark dots and drops mouth, buttons, rails; 1:200 drops glasses, nose, collar, sock; 1:500 drops needles and bun.

## Thickenings (scale rule 4)

Stethoscope tube 30 mm at 1:100; clipboard 20 / 36 / 80 mm; knitting needles 20 / 36 mm (gone at 1:500); spokes 20 mm at 1:100; bicycle tubes
and bar 80 mm, tyres 80 mm at 1:500; scooter stem, bar, neck at least 80 mm at 1:500; all limbs at least 80 mm at 1:500; headband 52 mm at 1:200.

## Open issues

- Registry: `teal-flat` and `burnt-orange-flat` (requested in `🎚️retro-scale-rules.md`) are used from 1:100 on; they were present when the
  last proofs ran (`registry: complete`).
- Manifest rows of the five assets still list only `realistic` (`manifest-styles-mismatch`): needs the coordinator's `manifest-styles.py`.
- Cream on cream: coat, sleeves and hands of the doctor and the bare limbs of the dancer have no key line in the unlit 3D look, so the arms
  do not separate from the coat in the axonometric views.
- Doctor plan view at 1:50 and 1:100: the stethoscope reads as a dark V in front of the neck because the tube is 22 to 30 mm thick.
- Cyclist 1:500 is 5.6 % narrower than the realistic body (bar 0.63 m drawn as an 80 mm bar of 0.55 m plus its radius); within tolerance.
- Wheel rings are drawn with their hole only in the side elevation; front and plan draw the disc (an even-odd ring would cancel itself).
- Mudguards and fork of the cyclist ride on `frame` (the rig has no fork bone), as in the realistic asset.
- Poses and clips were proofed at one pose and one instant each, not over their whole length.
- Kit note for other retro workers: `retro_c_kit.py` (`Fig`) states each part once for 2D and 3D; it is independent of `board.py`.
