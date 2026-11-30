# 🧾️ Futuristic Modelling Report

Style id `futuristic` — sci-fi holographic hard-surface. Six approval assets at 1:50 (valid 1:20–1:75), three views each, all on the rig of their asset.

## Files

| What | Where (`S` = `🎓️teaching/🏛️architecture/🧍️staffage`) |
|---|---|
| Style document | `S/🗂️catalog/🎭️styles/futuristic/🔣️.json` |
| Renditions | `S/🗂️catalog/{👤️humans/standing-adult, 🌳️vegetation/apple-tree, 🐕️animals/domestic-cat, 🛋️furniture/cafe-chair, 🚜️vehicles/city-car, 🪑️objects/street-lamp}/🎭️styles/futuristic/🔣️.json` |
| Drawing board (tools: chamfered box, mirror, plate, strip, seam, light ring, solid) | `🧰️futuristic-atelier/🧰️board.ts` |
| The six hand drawings (every coordinate written by hand, in rest-pose metres) | `🧰️futuristic-atelier/{🧍️standing-adult, 🌳️apple-tree, 🐈️domestic-cat, 🪑️cafe-chair, 🚗️city-car, 💡️street-lamp}.ts` |
| Writes the rendition files from the drawings | `repo ./🧰️futuristic-atelier.ts [asset…]` |
| Schema (ajv) + `validateStyle` + `validateRendition` + envelope of every pose | `repo ./🧰️futuristic-validate.ts --poses` |
| Render through the real depiction (style paint) into `🗑️generated/futuristic/` | `repo ./🧰️futuristic-render.ts [asset…] [--pose id] [--views dark-solid,light-solid,dark-line,light-line]` then `sh ./🧰️futuristic-raster.sh depicted-` |
| Early preview with emulated paint and realistic envelope ghost (`--ghost`), realistic reference (`--realistic`, `--rest`) | `repo ./🧰️futuristic-preview.ts <asset> …` |
| Rest frames and realistic extents per bone | `repo ./🧰️futuristic-inspect.ts [asset…] [--rest] [--bones]` |

The renditions are the source of truth once written; the atelier files are the drawings they were written from (hand-entered numbers only, nothing is read from or derived from the realistic shapes; the realistic geometry was only looked at for extents, joint positions and proportions). Generated SVG/PNG were deleted; the two commands above recreate them. No `rsvg-convert` on this host, so `🧰️futuristic-raster.sh` rasterises with headless Chrome.

## Style document

- **Envelope** tolerance `0.06` (hard-surface keeps the measured size; nothing is exaggerated).
- **Pens "50"** body 0.18 · detail 0.13 · texture 0.09 · glazing 0.13 · ground 0.18 mm — thin luminous lines. There is no size-scaled pen rule in the style (paint agent, follow-up 7); the shapes of small assets state `penMm` themselves so an outline never outweighs its plate: figure 0.13 body / 0.09 detail, chair 0.10 / 0.08, cat 0.08 / 0.07. The atelier sets it per drawing (`new Drawing(folder, { body, detail })`), the rendition carries it on every body, detail and glazing shape.
- **Hatches** `scanline` (horizontal lines 0.45 mm, hologram scan lines on visor and hologram panes), `lattice` (45° cross 0.9 mm, reserved for projection pads; not used by the approval set).
- **Paint** fill `bands` (4 steps, darker), outline `glow` (factor 1, butt, miter), light azimuth 135°.
- **Ink** light `#0a3d8f` · dark `#5ff2ff`. **Paper** light `#f1f5fc` · dark `#050a1e`.

| Swatch | Use | Light | Dark | Tone |
|---|---|---|---|---|
| `hull-deep` | frames, recesses, under-suit, far limbs | `#1a2a63` | `#0a1238` | 0.14 |
| `hull` | plates | `#2c4a9a` | `#13296b` | 0.26 |
| `hull-lift` | raised plates | `#4f76c6` | `#21459a` | 0.42 |
| `visor` | glass, canopies, back foliage | `#3d8fb8` | `#0d5378` | 0.50 |
| `holo` | projected volumes | `#62b9cf` | `#127f9c` | 0.60 |
| `cyan` | emissive strips, light rings, visors | `#00b4dc` | `#35e6ff` | 0.86 |
| `magenta` | emissive accents | `#e0189a` | `#ff3dc8` | 0.62 |
| `glow` | hot cores (lamp emitter, head lights) | `#ffffff` | `#eaffff` | 0.97 |

All eight swatches are used; no colour outside them.

## Rules every asset obeys

1. Straight edges only; every corner is a 45° chamfer; round forms are octagons. The only true circles are light rings and joint lights.
2. Forms are separate plates with open seams (gaps of 0.2–0.8 mm on paper) over a `hull-deep` core; depth by three navy steps.
3. Emissive parts: light bars, bands and nodes are filled strips (role `detail`), cyan for function light, magenta for one accent per asset, `glow` for light sources. Thin accent lines are unfilled shapes with a swatch, which depiction strokes in the swatch colour: cyan panel seams and construction lines everywhere, the magenta flank line of the car and the magenta fin line of the lamp blade.
4. Faces are one cyan visor (figure, cat); wheels are cyan light rings with a floating rotor and a magenta hub.
5. One part of every asset hovers free: companion shard (figure), tail tip (cat), light blade (lamp), light bars (chair), rotor inside the ring (car), loose shards (tree).
6. Role use: plates `body`, strips and nodes `detail`, panes `glazing` (opaque swatch in the solid views, no key line in the line views), facet lines `texture`.

## Assets

| Asset | Shapes E / F / P | Notes |
|---|---|---|
| standing-adult | 52 / 52 / 43 | Plated exo-suit, helmet with visor, magenta chest chevron and soles, companion shard. Arms are `revolved` solids on arm and forearm, hands `extruded` solids on hand, thumb, index and middle finger bones, identical in all views, so pointing, arms-crossed and hands-warming read right in every view. Legs and trunk are flat plates on their bones. Far limbs in the side elevation are one navy step darker. |
| apple-tree | 68 / 60 / 46 | Trunk pylon on a projector pad, straight branch struts, canopy of chamfered shards in two depths (plain `visor` plates behind, scan-lined `holo` panes with a cyan facet seam in front; glazing is opaque in styles now, so the two depths are a design choice and no longer a workaround: the darker back layer gives the crown its volume and hides the branch ends), three wire-outline shards, loose shards at the rim, magenta fruit diamonds. Shards are bound to the seven foliage bones and keep the extent of each realistic lobe. |
| domestic-cat | 41 / 35 / 37 | Four trunk plates under a cyan spine light, haunch and shoulder shields, strut legs (29–44 mm wide, pens 0.08 / 0.07) with cyan joint lights, wedge head with visor, tail of five `revolved` segments (magenta tip hovers) so the wrapped tail of the sitting pose reads in all views. |
| cafe-chair | 8 / 14 / 14 | Strut plates for legs (50 mm wide, posts 32 mm, pens 0.10 / 0.08, so the navy fill shows between the outlines), chamfered seat slab with magenta edge light, split back shield on dark posts with cyan slot, cyan light bars instead of stretchers. |
| city-car | 29 / 19 / 21 | Faceted wedge hull with half-octagon arches, one scan-lined canopy, belt light, magenta flank line, head-light and tail bars, light-ring wheels. Bonnet and hatch are `extruded` solids in front and plan so the open poses read in every view. |
| street-lamp | 20 / 19 / 11 | Plinth, sleeve, three shaft plates on a dark core with a cyan light line, 45° gusset, hovering light blade with `glow` emitter and magenta fin. |

## Validation (`repo ./🧰️futuristic-validate.ts --poses`)

Schema (ajv against `S/🧬️schema/🎭️style/🔣️.json`): style document and all six renditions valid. `validateStyle`, `validateRendition`: no issue. `repo typecheck` of the six ticket scripts: passed.

| Asset | Envelope default pose E / F / P | Worst over every pose |
|---|---|---|
| standing-adult | 0.0 % / 2.0 % / 2.0 % | 3.3 % (arms-crossed, front) |
| apple-tree | 0.5 % / 0.0 % / 0.5 % | 3.1 % (gale-windfall, elevation) |
| domestic-cat | 0.1 % / 0.2 % / 0.2 % | 5.0 % (sitting-tail-wrapped, elevation) |
| cafe-chair | 0.8 % / 0.9 % / 0.1 % | 0.9 % |
| city-car | 0.0 % / 0.0 % / 0.0 % | 4.6 % (hatch-open, elevation) |
| street-lamp | 0.0 % / 0.0 % / 0.0 % | 0.0 % |

Every pose of every asset stays inside the 6 % tolerance, not only the default pose. Widths, heights and depths agree across the three views (the same numbers are used for the shared extents).

Looked at through the real depiction (dark-solid, light-solid, dark-line, light-line) for all six assets, and in non-default poses: figure `pointing`, `arms-crossed`, `hands-warming`; cat `sitting-tail-wrapped`, `walk-phase-2`; car `hatch-open`.

## Remaining issues

- The manifest rows (`styles`) of the six assets must list `futuristic`; the manifest is not mine and was not touched.
- The `scanline` hatch on glazing panes is fine at 1:50 (0.07 mm lines every 0.45 mm); it reads as texture on the large tree and car panes only.
- In plan the `revolved` arms of the figure are circles (pauldrons seen from above), the only round plates of the style; the alternative (`extruded`) would lose the chamfered silhouette in the front view.
- Bonnet and hatch are rectangles in front and plan (prisms), so the wedge of the bonnet in plan comes from the hull below it.
- The cat is 15 mm long at 1:50: with pens of 0.08 mm and wider struts the plates show their fill, but the paws and tail segments (under 0.6 mm) remain mostly line; that is the limit of the scale, not of the drawing.
- Ring and little finger and the distal phalanges carry no shape; curled fingers of the relaxed hand are two rigid parts per finger.
- 3D (`volumes`) is not part of the renditions (follow-up after approval, per contract).

## Round 2 (after the paint agent's follow-ups)

- **Accent lines**: the filled-strip workarounds for thin magenta lines are gone (car `flank-line`, lamp `blade-fin` in elevation and front are unfilled magenta lines again); cyan seams now stroke in the cyan swatch, which is brighter than the ink in light mode. Bars, bands and nodes that have a real width stay filled strips.
- **Tree canopy**: kept in two depths, see the asset table; with opaque glazing the front panes cover the back plates cleanly in both modes.
- **Chair and cat**: wider plates and thinner per-shape pens, see pens and asset table. `paint.outline.roles` stays unset: every role of this style keeps its glowing key line.
- Envelopes unchanged (table above), schema and both validators clean after the changes.
- Rendered with `repo ./🧰️render-approval.ts --style futuristic` into `🗑️generated/approval/futuristic/` (54 SVG with PNG: light-solid, light-line and dark per view) and inspected there; `repo tools exec bun -- …` stalled for minutes on the busy host and was stopped. Poses and enlarged sheets with `repo ./🧰️futuristic-render.ts`.
