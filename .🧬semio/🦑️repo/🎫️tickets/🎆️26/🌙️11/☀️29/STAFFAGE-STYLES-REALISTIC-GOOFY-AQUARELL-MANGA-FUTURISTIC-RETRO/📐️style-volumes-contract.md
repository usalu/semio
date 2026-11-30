# 📐️ Styled 3D Volumes: Contract

Extends `📐️style-contract.md`. Request of the dev: "The 3d model must be handcrafted for each style."
Root `S` = `🎓️teaching/🏛️architecture/🧍️staffage`.

## Data (schema-first, `S/🧬️schema/🎭️style/🔣️.json` + `🟦️.ts`)

- A rendition gains a required `volumes` object keyed exactly like its `representations` (approval set: `"50"` only).
  Validator `style-volumes-mismatch` when the key sets differ.
- `StyleVolume` = `{ "status": "authored", "denominator": 50, "body": StyleVolumeSolid[], "decisions": { essence, proportions, simplified, omitted } }`
  (every decision `{en,de}`). No `thermal` and no `structure`: those scenes are measured and always come from the realistic asset.
- `StyleVolumeSolid` = the existing `VolumeSolid` of `semio.staffage/v2` (all six kinds: box, ellipsoid, capsule, revolve, extrude, loft;
  same `bone` frame, `weights`, `transform`, `repeat`, `role`, `tone`, `material` = an id of the asset's `materials`) **plus required `swatch`**
  (a slug of the style's `swatches`). Every kernel validator of body solids applies (`volume-size`, `volume-profile-*`, `volume-loft-sections`, …).
- Validators (`🔨️modules/🗂️catalog/🎭️styles`): `style-volumes-mismatch`, `style-bone-unknown`, `style-swatch-unknown`, `style-material-unknown`,
  `style-volume-empty`, `style-envelope` (3D axis-aligned box of the styled body at rest vs. the realistic body at rest, per axis, within the style's
  `envelope.tolerance`), plus the volume kernel validators.

## Look (style registry `S/🗂️catalog/🎭️styles/<style>/🔣️.json`)

- A file style gains a required `look` (`StyleLook`), the 3D counterpart of `paint`, with material-only effects (no textures, no shaders of our own;
  glTF/FBX core material fields only, so GLB, FBX, the stage and the axonometric drawing agree):
  - `shading`: `lit` (rough PBR) · `unlit` (flat colour) — per style.
  - `roughness`, `metallic` (0–1) defaults for the style.
  - `outline`: `{ "widthMm": number }` ink feature edges at the style ink colour (the existing line-view edge mechanism), drawn in solid views too
    where the style has a key line (goofy, manga; not retro, thin for aquarell, glow-coloured for futuristic).
  - per swatch optional `emissive: true` (futuristic accents glow: emissive = swatch colour).
- Realistic keeps the current looks unchanged.

## Engine (`🔨️modules/🧊️volume`, `🔨️modules/🎨️depiction`)

- `ModelOptions.style: StyleId` is **required** (no default, like `DepictionCommon.style`), plus `styling?: Styling` (the same `{ style, rendition }`
  value `evaluate` already takes). `modelOf`/`modelOfAsset`: graphic views (`dark-line`, `dark-solid`, `light-line`, `light-solid`) of a non-realistic
  style build the **body** scene from `rendition.volumes[scale].body`, coloured by swatch (`light`/`dark` per theme) with the style look;
  `thermal`, `forces`, `moments` build the realistic scenes (the analytic views are measured). A missing styled scale is refused by name
  (`model-style-scale-unavailable`), never substituted.
- Same skeleton, poses and clips: styled solids hang on the asset's bones, so every pose and clip animates the styled model.
- The axonometric depiction draws the styled volumes with the style paint (swatch fills, style outline); `style-analytic-view` stays only for the
  analytic views. GLB, FBX, model JSON/ZIP, stage and batch export take `--style`; the style is in the output stem.

## Viewer (`🎯️targets/⚛️react`)

- The style select applies to "3D model" and "Axonometric view" too; the disabled note about 3D being realistic is removed.
- Thermal/force/moment views keep disabling the select with the existing reason.

## Consistency rule for modellers

The styled 3D model is the same handcrafted figure as the style's 2D rendition: its silhouettes from the side, front and top must match the
rendition's `elevation`, `front` and `plan` drawings (same proportions, same exaggerations, same parts, same swatches). Check with the preview tool
(`🧰️styled-model-preview.ts`): axonometric PNGs from several angles + orthographic silhouettes overlaid on the 2D rendition.
