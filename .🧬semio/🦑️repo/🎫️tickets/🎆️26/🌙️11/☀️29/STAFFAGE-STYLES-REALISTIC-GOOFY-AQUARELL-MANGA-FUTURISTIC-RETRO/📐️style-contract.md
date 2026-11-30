# 📐️ Staffage Style Contract

Normative design for the style dimension. Project root `S` = `🎓️teaching/🏛️architecture/🧍️staffage`.
Art direction: `🎨️style-guide.md` (same folder).

## Concepts

- **Style** `StyleId = "realistic" | "goofy" | "aquarell" | "manga" | "futuristic" | "retro"` (closed enum, schema-first).
- **Realistic** is the asset itself: the `representations` and `volumes` of `🗂️catalog/<category>/<slug>/🔣️.json`. It is declared
  explicitly in the style registry with `"rendition": "asset"`. Every other style is a **rendition file**.
- **Rendition** `🗂️catalog/<category>/<slug>/🎭️styles/<style>/🔣️.json` (schema `semio.staffage-style/v1`, `S/🧬️schema/🎭️style/🔣️.json`):
  a complete handcrafted re-drawing of the asset in one style on the asset's own rig (same bone ids, same poses and clips; no rig of its own).

```json
{
  "$schema": "../../../../../🧬️schema/🎭️style/🔣️.json",
  "version": "1.0.0",
  "rendition": {
    "asset": "<slug>",
    "style": "goofy",
    "provenance": { "author": "…", "method": "handcrafted", "created": "YYYY-MM-DD", "notes": { "en": "…", "de": "…" } },
    "representations": {
      "50": {
        "status": "authored",
        "denominator": 50,
        "validRange": { "minDenominator": 20, "maxDenominator": 75 },
        "geometry": { "elevation": [Shape…], "front": [Shape…], "plan": [Shape…] },
        "decisions": { "essence": {"en","de"}, "proportions": {"en","de"}, "simplified": {"en","de"}, "omitted": {"en","de"} }
      }
    }
  }
}
```

- Representation keys are a subset of `50 | 100 | 200 | 500`; the approval set authors `50` only. A style is offered for a
  denominator only inside the `validRange` of one of its representations; outside, the style is unavailable (never substituted).
- **Shapes** are the existing `Shape` (all 8 kinds, same bone binding, same `solid` placements, even-odd fill) with one extra field
  `swatch` (slug), **required** in renditions and **forbidden** in asset representations. `tone` stays required (it is the
  luminance used by the dark/light line views and for accessibility contrast). `hatch` names a hatch of the **style registry**.
  `region`/`regions`/`material` are allowed but not required in renditions.
- Pens and hatches of a rendition come from the **style registry** (not from the rendition) so every asset of a style shares them.

## Style registry `S/🗂️catalog/🎭️styles/<style>/🔣️.json` (one `Style` document per style, schema `S/🧬️schema/🎭️style/🔣️.json#/$defs/StyleDocument` `{ $schema, version, style }`)

The registry is the folder: exactly one document per `StyleId`, each owned by its author. Per style:

| Field | Meaning |
|---|---|
| `id`, `title {en,de}`, `summary {en,de}` | identity |
| `rendition` | `"asset"` (realistic only) or `"file"` |
| `envelope` | `{ "tolerance": 0.25 }` max relative deviation of the styled bounding box (per view) from the realistic one at the same pose |
| `pens` | `PenSet` per preset denominator `{ "50": PenSet, … }` |
| `hatches` | `Hatch[]` (existing `Hatch` def) |
| `swatches` | `{ <slug>: { "title": {en,de}, "light": "#rrggbb", "dark": "#rrggbb" } }` the closed palette of the style |
| `ink` | `{ "light": "#rrggbb", "dark": "#rrggbb" }` outline colour |
| `paper` | `{ "light": "#rrggbb", "dark": "#rrggbb" }` background |
| `paint` | `StylePaint` (below) |

`StylePaint` (all geometric, so SVG, PDF, PNG/MP4 frames, canvas and DXF render the same; **no SVG filters, no gradients primitives**):

| Field | Values | Effect expanded by `S/🔨️modules/🎨️depiction/🎭️style` into plain `path` items |
|---|---|---|
| `fill` | `flat` | one fill in the swatch colour |
|  | `wash` `{ layers, opacity, offsetMm, edgeDarken }` | `layers` translucent copies of the fill, each offset by a deterministic seeded jitter `offsetMm`, plus a pooled darker edge stroke (swatch darkened by `edgeDarken`) |
|  | `tone` `{ dotMm, spacingMm, angleDeg }` | manga screentone: swatch luminance → white base + black dot grid clipped to the shape (dot radius from luminance; pure black swatch = spot black) |
|  | `bands` `{ steps, direction }` | stepped gradient bands from swatch to its darker/lighter variant (futuristic) |
|  | `halftone` `{ spacingMm, angleDeg, misregisterMm }` | flat spot colour shifted by `misregisterMm` from the key line + halftone dot shading in the darker ink on the shadow side (retro) |
| `outline` | `{ factor, cap, join, texture }` with `texture` ∈ `uniform` · `pencil` (broken, light, 2 thin passes with seeded gaps) · `brush` (round, thick, single) · `glow` (3 stacked strokes: wide low-opacity → thin bright) | applied to the body/detail pens |
| `light` | `{ azimuthDeg: 135 }` | shadow side used by `halftone`, `bands`, `wash` edge |

Seeds are derived from `asset id + style + shape id + viewpoint`, so every render is bit-identical.

## Views

- Styles apply to the four graphic views (`dark-line`, `dark-solid`, `light-line`, `light-solid`). Solid views paint swatches with the
  style paint; line views draw the style outline on the style paper (fills in paper colour, as today).
- The analytic views (`thermal`, `forces`, `moments`) are measured views and always use the realistic asset; requesting a
  non-realistic style with an analytic view is refused (`style-analytic-view`) by depiction, CLI and viewer (viewer disables it).
- 3D (`modelOf`, GLB, FBX, stage) stays realistic until the rendition carries `volumes` (follow-up after approval); the viewer shows
  the realistic model and says so.

## Option surface

- `DepictionCommon.style?: StyleId` → absent = `realistic` is **not** allowed (no default): `style` is required in `DepictionCommon`;
  every caller passes it explicitly.
- CLI: `--style <id>` required for 2D formats.
- Viewer: "Style" / "Stil" select next to the representation select, address parameter `st=<id>`.
- Manifest row: `styles: StyleId[]` (always contains `realistic`), validated against the rendition files on disk (`manifest-styles-mismatch`).

## Validator codes (`🔨️modules/🗂️catalog`)

`style-unknown`, `style-asset-mismatch`, `style-bone-unknown`, `style-swatch-unknown`, `style-swatch-forbidden`, `style-hatch-unknown`,
`style-envelope`, `style-view-empty`, `style-range-invalid`, `manifest-styles-mismatch`, `style-analytic-view`.

## Approval set (1:50, three views each, five non-realistic styles)

| Kind | Asset |
|---|---|
| human | `👤️humans/standing-adult` |
| vegetation | `🌳️vegetation/apple-tree` |
| animal | `🐕️animals/domestic-cat` |
| furniture | `🛋️furniture/cafe-chair` |
| vehicle | `🚜️vehicles/city-car` |
| object | `🪑️objects/street-lamp` |
