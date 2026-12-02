# 🧾️ Futuristic · Chunk 01-humans

Worker `futuristic-b`. Five assets, each with 2D representations and 3D volumes at 1:50, 1:100, 1:200 and 1:500, following `🎚️futuristic-scale-rules.md`.
`S` = `🎓️teaching/🏛️architecture/🧍️staffage`, `T2` = this ticket. Renditions: `S/🗂️catalog/👤️humans/<slug>/🎭️styles/futuristic/🔣️.json` (new files).

## Result

`validateRendition` reports no issue for any of the five files at any scale (`T2/🧰️check-styles-all.ts --style futuristic --asset …`: the only
problems listed are manifest rows, see open issues). `T2/🧰️check-volumes.ts`: all valid, 0 volume issues.

| Asset | Scale | 2D shapes E / F / P | 3D solids | 2D envelope, default pose (worst edge) | 3D envelope at rest (worst axis) | Silhouette 3D vs 2D E / F / P |
|---|---|---|---|---|---|---|
| barista | 1:50 | 64 / 67 / 54 | 92 | 2.2 % | 2.0 % | 0.3 / 0.7 / 0.7 % |
| | 1:100 | 40 / 39 / 36 | 53 | 1.7 % | 1.8 % | 0.4 / 0.5 / 0.5 % |
| | 1:200 | 24 / 24 / 24 | 27 | 2.0 % | 1.9 % | 2.1 / 0.7 / 2.7 % |
| | 1:500 | 15 / 15 / 15 | 15 | 3.8 % | 3.9 % | 0.2 / 0.7 / 0.7 % |
| basketball-player | 1:50 | 56 / 57 / 55 | 77 | 2.4 % | 1.4 % | 0.0 / 0.0 / 0.0 % |
| | 1:100 | 37 / 37 / 37 | 50 | 1.8 % | 1.2 % | 0.0 / 0.0 / 0.0 % |
| | 1:200 | 19 / 19 / 19 | 27 | 3.2 % | 0.9 % | 0.0 / 0.0 / 0.0 % |
| | 1:500 | 15 / 15 / 15 | 17 | 3.3 % | 0.9 % | 0.0 / 0.0 / 0.0 % |
| child-on-kick-scooter | 1:50 | 68 / 64 / 62 | 86 | 1.2 % | 1.5 % | 0.1 / 0.1 / 0.0 % |
| | 1:100 | 51 / 47 / 47 | 61 | 1.2 % | 1.8 % | 0.0 / 0.0 / 0.0 % |
| | 1:200 | 25 / 25 / 25 | 27 | 1.1 % | 1.1 % | 0.0 / 0.0 / 0.0 % |
| | 1:500 | 19 / 19 / 19 | 19 | 0.7 % | 1.3 % | 0.0 / 0.0 / 0.0 % |
| construction-worker-with-shovel | 1:50 | 51 / 52 / 50 | 73 | 2.6 % | 1.6 % | 0.0 / 0.3 / 0.3 % |
| | 1:100 | 40 / 40 / 40 | 51 | 2.1 % | 0.9 % | 0.0 / 0.3 / 0.3 % |
| | 1:200 | 21 / 21 / 21 | 23 | 2.5 % | 2.1 % | 0.0 / 0.3 / 0.3 % |
| | 1:500 | 16 / 16 / 16 | 16 | 3.2 % | 0.9 % | 0.0 / 0.3 / 0.3 % |
| courier-with-hand-truck | 1:50 | 69 / 66 / 64 | 88 | 1.2 % | 1.2 % | 0.0 / 1.0 / 1.0 % |
| | 1:100 | 51 / 47 / 47 | 61 | 1.1 % | 1.1 % | 0.0 / 1.0 / 1.0 % |
| | 1:200 | 30 / 30 / 30 | 32 | 0.7 % | 0.7 % | 0.0 / 0.0 / 0.0 % |
| | 1:500 | 20 / 20 / 20 | 20 | 1.0 % | 1.0 % | 0.0 / 0.0 / 0.0 % |

Tolerance of the style: 6 % envelope, 5 % silhouette. Every figure was looked at in the real depiction (light and dark solid sheets of the three
views at every scale) and in the 3D preview (four axonometrics and the three silhouette overlays at every scale).

Rig check (3D envelope in the pose, volume and style validators clean in each):

| Asset | Second pose | Clip instant |
|---|---|---|
| barista | `serving-cup` 2.2 % | `serve-to-guest` at 1.5 s (1:100) 0.5 % |
| basketball-player | `jump-shot-release` 4.6 % | `dribble` at 0.2 s (1:200) 3.1 % |
| child-on-kick-scooter | `pushing-off` 1.2 % | `kick-and-glide` at 0.6 s (1:100) 1.2 % |
| construction-worker-with-shovel | `lifting-soil` 0.8 % | `dig-cycle` at 1.2 s (1:100): preview ran clean (exit 0), the value was not read back |
| courier-with-hand-truck | `tilted-back` 1.1 % | `push-walk` at 0.4 s (1:100) 1.4 % |

## What was built

- **barista**: slim plated exo-suit (open joints, pauldrons, gauntlets with cyan band, greaves with shin light, magenta soles), the apron as a
  projected hologram (`holo` bib on cyan halter lines, skirt panes over the thighs) tied with a magenta light band, visor helmet with a top-knot
  module for the bun, faceted cup with cyan rim and `glow` crema under a hovering steam shard (the hover part), teal steel jug with spout and
  handle. Legs, trunk and head are plates per view at 1:50 and 1:100 (as the approved adult), arms, hands and vessels are solids on their bones.
- **basketball-player**: tall athlete with raised shorts shells over dark thigh cores, knee pads, high-top boots, stepped chest with magenta
  chevron, cyan wristbands and headband, the ball as a faceted hologram orb with a cyan belt (the part that leaves the figure).
- **child-on-kick-scooter**: small rider with a big visor helmet and crest, knee pads, pack module with spine light; scooter with a chamfered
  deck over a cyan under-glow, fender, fork, stem with light line, T-bar with cyan end lights, wheels as cyan light rings with floating rotor and
  magenta hub.
- **construction-worker-with-shovel**: hi-vis vest as two cyan light bands with a magenta chevron between, hard-hat helmet with peak and ridge,
  mitt gauntlets, safety boots with raised toe caps; shovel with D-grip, octagonal shaft, socket and a hologram blade with a cyan core that hovers
  clear of the socket.
- **courier-with-hand-truck**: cap helmet with peak, hi-vis chest band, cargo pockets; hand truck of rails with a cyan light line, gussets,
  braces, handle and toe plate on two cyan light rings with magenta hubs; three hologram crates in two teals with cyan straps, the top crate
  hovering clear of the stack.

Scale ladder (per the scale rules): 1:100 merges pauldron and upper arm, palm and fingers, abdomen rings, drops soles, knee pads, comm nodes,
seams and hubs' magenta; 1:200 is one module per rigid group in two navy steps with the helmet as the raised part, visor band, one cyan function
light and a magenta chest node (barista: the waist band); 1:500 is a glyph of 12 to 20 plates, all role `body`, visor band as the one light
(plus the light rings of scooter and truck, the teal ball, blade, apron and crate stack as the sign of the asset), no magenta, no hover.

## How the parts are bound

From the second asset on every part is written once and stands in the three drawings and in the body: `lathe` (a half profile turned about its
bone, a `revolved` solid placement in 2D, tapered octagon rings in 3D), `prism` and `slab` (a profile of the bone plane pushed across, an
`extruded` solid placement in 2D, an `extrude` in 3D). This is why the silhouette deviation is 0 % in strongly bent poses (dribbling, crouching,
digging). Slopes across the body are steps of plates (chest centre and flanks, helmet and cheeks), since a pushed plate is a rectangle from ahead.
All numbers are literal and per asset; nothing is read from the realistic shapes or from another style.

## Files

| What | Where |
|---|---|
| Bench (drawing and modelling tools, all scales, writes the whole rendition file) | `T2/🧰️futuristic/🧰️bench-b.ts` |
| The five hand-written figures (`bun <file>` writes the rendition) | `T2/🧰️futuristic/{barista, basketball-player, child-on-kick-scooter, construction-worker-with-shovel, courier-with-hand-truck}.ts` |
| 2D sheet through the real depiction + `validateRendition` + 2D envelope | `T2/🧰️futuristic/🖼️sheet-b.ts <slug> <scale> [--pose id] [--views …] [--zoom n]` |
| 3D preview wrapper, full check of one asset | `T2/🧰️futuristic/🔭️look-b.sh`, `T2/🧰️futuristic/🩺️all-b.sh` |
| Modelling aids | `T2/🧰️futuristic/{🔎️inspect-b.py, 🛰️extents-b.ts, 🔬️shapes-b.ts, 🎞️strip-b.py}` |

## Open issues

- **Manifest**: the rows of the five assets must list `futuristic` (`manifest-styles-mismatch` until the coordinator runs
  `T1/🧰️manifest-styles.py`); not touched.
- **Registry**: no change needed.
- **1:500 legibility**: with the binding figure pens (0.08 / 0.06 mm) and the `glow` outline the 3.5 mm glyphs are mostly outline; the navy mass,
  the visor band and the teal sign (apron, ball, blade, crates) still read, the chamfers of the small plates do not. Thinner pens (0.03 mm) read
  better in a trial but are against the scale rules, so the rules were kept.
- **Shape counts above the ladder**: 1:500 has 12 to 20 shapes per view (rule: 2 to 10) because every limb keeps two plates so knees and elbows
  bend, and the props add theirs; 1:200 of the courier has 30.
- **Front and plan of pushed plates**: a `slab` is a rectangle from ahead and from above, so the front views of basketball player, child, worker
  and courier are stepped rather than chamfered; tilted light bands (vest bands, crate straps) grow in the front view with the lean of the trunk.
  The crate straps are painted behind the crates in front and plan for that reason and show in the side view only.
- **Barista 1:50 and 1:100**: trunk and head are plates per view; with the head nodding in `pouring-latte-art` the front view of the helmet sits
  a little lower than the body (front silhouette 0.7 %).
- **Hover parts** float free by design (steam shard, ball, shovel blade, top crate), against "parts overlap rather than float".
- **Hip-rooted rigs** (basketball player, worker): "ground contacts on y = 0" holds in the poses (lowest point −0.001 m in `dribbling`); at rest the
  rig itself hangs from the hip origin.
