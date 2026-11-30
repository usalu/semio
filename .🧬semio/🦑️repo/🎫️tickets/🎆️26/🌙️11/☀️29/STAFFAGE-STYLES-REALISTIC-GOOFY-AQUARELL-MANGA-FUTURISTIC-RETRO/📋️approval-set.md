# 📋️ Staffage Styles: Approval Set

Six styles × six object kinds, all at 1:50 in three views (elevation, front, plan). Realistic is the existing asset; the other five
are handcrafted renditions (each drawn by one modelling agent per style, so every style is consistent across its assets).

## Contact sheets (rows = assets, columns = styles)

| Sheet | File |
|---|---|
| Elevation, light solid | `🖼️approval/elevation.png` |
| Elevation, dark solid | `🖼️approval/elevation-dark.png` |
| Elevation, light line | `🖼️approval/elevation-line.png` |
| Front, light solid | `🖼️approval/front.png` |
| Plan, light solid | `🖼️approval/plan.png` |
| 3D model (axonometric, style look) | `🖼️approval/model-3d.png` |
| 3D model mid-clip (adult, car) | `🖼️approval/model-3d-clip.png` |
| 3D stage outline check | `🖼️hull-crease/*` |

Regenerate: `🧰️render-approval.ts` (all SVG/PNG cells), then `python3 🧰️contact-sheet.py <elevation|front|plan> [-dark|-line]`.
Live: the archive viewer, style select "Style / Stil", address `st=<id>`; archive filter `sty=<id>`.

## Assets

| Kind | Asset |
|---|---|
| human | `👤️humans/standing-adult` |
| vegetation | `🌳️vegetation/apple-tree` |
| animal | `🐕️animals/domestic-cat` |
| furniture | `🛋️furniture/cafe-chair` |
| vehicle | `🚜️vehicles/city-car` |
| object | `🪑️objects/street-lamp` |

## Styles

| Style | Essence as built | Paint | Palette | Envelope tolerance |
|---|---|---|---|---|
| Realistic | measured architectural staffage (unchanged) | tone / hatch per mode | monochrome | — |
| Goofy | rubber-hose cartoon: 1/3 heads, hose limbs, mitten gloves, jelly-bean car with face, gumdrop lamp | flat, round brush contour | cherry, sunflower, sky, grass, cream, ink, cocoa shade | 0.25 |
| Aquarell | wet watercolour: broken graphite underdrawing, pale first wash + loose second wash on shadow side, pooled edges, paper whites, wash-cloud foliage | wash (per-bone knock-out, glazing on one form), pencil outline | 15 transparent pigments (ultramarine, burnt sienna, sap green, yellow ochre, alizarin, neutral tint, sepia + pales) | 0.08 |
| Manga | B/W comic ink: G-pen contour, tapered strokes as filled shapes, spot blacks, 20 %/50 % screentone, spiky hair, big eyes | tone (screentone dots), uniform pen | black, two tones, white | 0.05 |
| Futuristic | holographic hard-surface: 45° chamfered plates, panel seams, glowing cyan/magenta accent lines, wheels as light rings, visor face | bands (stepped gradient), glow outline | navy ×3, visor, holo, cyan, magenta, glow | 0.06 |
| Retro | 1950s–60s print: flat spot colours without key line, halftone shadow, misregistered key plate, triangular torso, lollipop crown, finned car, boomerang lamp | halftone + misregister, uniform pen | cream, mustard, teal, burnt orange, brown-black | 0.10 |

Each style is one document `🗂️catalog/🎭️styles/<style>/🔣️.json`; each rendition `🗂️catalog/<category>/<slug>/🎭️styles/<style>/🔣️.json`.
All renditions validate (schema + `validateRendition`: bones, swatches, hatches, ranges, envelope) and follow the asset's rig, so every pose and clip moves the styled drawing.

## What a style does and does not change

- Changes: the handcrafted 2D geometry and its paint in the four graphic views (light/dark × line/solid), sheets, SVG/PDF/DXF/DWG/PNG/MP4 exports;
  the handcrafted 3D body (`rendition.volumes["50"]`, swatch per solid) with the style `look` (lit/unlit, roughness, emissive accents, opaque glazing,
  inverted-hull ink outline) in the stage, axonometric view, 3D playground, GLB/FBX/model/ZIP/batch exports (`--style`, style in the file name).
- Never changes: dimensions, masses, power, rig, poses, clips, physics. The measured analytic views (thermal, forces, moments) and their thermal and
  structural 3D scenes stay realistic (`style-analytic-view`; the viewer disables the select there).

## 3D models

| Style | Solids (adult / tree / cat / chair / car / lamp) | 3D look |
|---|---|---|
| Goofy | 38 / 50 / 29 / 12 / 38 / 6 | unlit flat, round bodies only, 2.5 cm ink hull at 1:50 |
| Aquarell | 41 / 73 / 52 / 25 / 63 / 18 | lit, very rough, two-tone wash bodies, 0.5 cm hull |
| Manga | 95 / 87 / 66 / 26 / 60 / 19 | unlit greyscale, shadow planes as solids, 1.25 cm hull |
| Futuristic | 78 / 122 / 55 / 18 / 87 / 35 | lit metallic panels, emissive cyan/magenta/glow strips, 0.9 cm glow hull |
| Retro | 29 / 48 / 48 / 14 / 43 / 9 | unlit flat spot colours, no outline |

Each 3D body matches its 2D rendition (side/front/top silhouette deviation ≤ 3.6 %), stays within the style envelope in every pose and clip
instant measured, and hangs on the asset's bones, so poses and clips animate it. Some 2D renditions were redrawn so 2D and 3D are one figure
(goofy adult/tree/car, futuristic adult/cat, retro tree/car). Contract: `📐️style-volumes-contract.md`; reports `🧾️<style>-volumes-report.md`,
`🧾️styled-volumes-engine-report.md`, `🧾️styled-volumes-viewer-report.md`.

Known gaps: manga tree foliage balls read a little like eyeballs; goofy chair plan in the tilted pose and goofy car front with open hatch lack 2D shapes
for what the 3D shows; retro car wheel arches are proud half-discs, not cut; aquarell ground washes are 2D only.

## After approval (next phase)

1. Renditions at 1:100, 1:200, 1:500 for the six assets (generalised per scale like realistic).
2. Roll-out to the remaining 369 assets, wave per category, one modelling agent per style per wave.

Detailed per-style notes: `🧾️goofy-modelling-report.md`, `🧾️aquarell-modelling-report.md`, `🧾️manga-modelling-report.md`,
`🧾️futuristic-modelling-report.md`, `🧾️retro-modelling-report.md`. Code: `🧾️schema-agent-report.md`, `🧾️paint-agent-report.md`,
`🧾️viewer-agent-report.md`, `🧾️integration-report.md`.
