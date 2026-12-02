/** 🎭️ Typed twin of `🧬️schema/🎭️style/🔣️.json` (`semio.staffage-style/v1`): the depiction styles of the staffage archive.
 *
 * Realistic is the asset itself; every other style is a rendition file, a complete handcrafted re-drawing of one asset on its own rig (same bone ids, poses and clips). The style registry
 * (`🗂️catalog/🎭️styles/<style>/🔣️.json`) holds what every rendition of a style shares: pens, hatches, the closed palette, ink, paper and paint. Schema-first — the JSON file is the source of truth; this module restates
 * every `$defs` entry under the same name with `readonly` fields and no runtime dependency.
 *
 * @see ./🔣️.json — the normative contract
 * @see ../🟦️.ts — `Shape`, `PenSet`, `Hatch`, `Text`, `StyleId`
 */
import type { Hatch, PenSet, ScaleDenominator, Shape, ShapeRole, Slug, StyleId, Text, VolumeSolid } from "../🟦️.ts";
export { STYLE_IDS } from "../🟦️.ts";
export type { StyleId } from "../🟦️.ts";

/** 🔖️ The document version of every style and rendition file. */
export const STYLE_SCHEMA_VERSION = "semio.staffage-style/v1" as const;

/** 🎨️ The styles that are rendition files (every style except realistic). */
export const RENDITION_STYLE_IDS = ["goofy", "aquarell", "manga", "futuristic", "retro"] as const;

/** 🖌️ One of {@link RENDITION_STYLE_IDS}. */
export type RenditionStyleId = (typeof RENDITION_STYLE_IDS)[number];

/** 🌈️ An sRGB colour as lower-case hexadecimal (`#rrggbb`). */
export type Color = string;

/** 🌗️ A colour per graphic mode: light on paper, dark on the dark ground. */
export type ModeColor = { readonly light: Color; readonly dark: Color };

/** 🎨️ One colour of the closed palette of a style. */
export type Swatch = { readonly title: Text; readonly light: Color; readonly dark: Color; readonly treated: boolean; readonly emissive?: boolean };

/** 📦️ The largest relative deviation of every edge of the bounding box of one view (default pose) from the realistic one, relative to the realistic extent of that view. */
export type Envelope = { readonly tolerance: number };

/** 🖌️ How a swatch is painted; plain geometry only (no filter, no gradient primitive). */
export type PaintFill =
  | { readonly kind: "flat" }
  | { readonly kind: "wash"; readonly layers: number; readonly opacity: number; readonly offsetMm: number; readonly relativeJitter?: number; readonly edgeDarken: number }
  | { readonly kind: "tone"; readonly dotMm: number; readonly spacingMm: number; readonly angleDeg: number }
  | { readonly kind: "bands"; readonly steps: number; readonly direction: "darker" | "lighter" }
  | { readonly kind: "halftone"; readonly spacingMm: number; readonly angleDeg: number; readonly misregisterMm: number };

/** 🖋️ The outline of the body and detail pens: `factor` scales the pen of the preset. */
export type PaintOutline = { readonly factor: number; readonly cap: "butt" | "round" | "square"; readonly join: "miter" | "round" | "bevel"; readonly texture: "uniform" | "pencil" | "brush" | "glow"; readonly roles?: readonly ShapeRole[]; readonly lineRoles?: readonly ShapeRole[] };

/** 💡️ The light of the style: the azimuth in degrees counter-clockwise from the paper's right. */
export type PaintLight = { readonly azimuthDeg: number };

/** 💡️ How the solids of a style are shaded in 3D: `lit` (rough PBR) or `unlit` (flat colour). */
export type StyleShading = "lit" | "unlit";

/** 🧊️ How a style looks in 3D, the counterpart of {@link StylePaint} made of material fields only (glTF and FBX core): `shading`, the default `roughness` and `metallic` of a swatch material, and the ink feature edges `outline` in paper millimetres, `widthMm` or the entry of `scales` for the denominator (absent: none in the solid views; the line views always draw them). A swatch with `emissive` glows in its own colour. */
export type StyleLook = { readonly shading: StyleShading; readonly roughness: number; readonly metallic: number; readonly outline?: { readonly widthMm: number; readonly scales?: Readonly<Partial<Record<`${ScaleDenominator}`, number>>> } };

/** 🖌️ How a style paints its shapes. */
export type StylePaint = { readonly fill: PaintFill; readonly outline: PaintOutline; readonly light: PaintLight };

/** 📷️ The registry entry of realistic: the asset itself, so no pens, hatches or palette of its own. */
export type AssetStyle = { readonly id: "realistic"; readonly title: Text; readonly summary: Text; readonly rendition: "asset" };

/** 🖼️ The registry entry of a style of rendition files. */
export type FileStyle = {
  readonly id: RenditionStyleId;
  readonly title: Text;
  readonly summary: Text;
  readonly rendition: "file";
  readonly envelope: Envelope;
  readonly pens: Readonly<Partial<Record<`${ScaleDenominator}`, PenSet>>>;
  readonly hatches: readonly Hatch[];
  readonly swatches: Readonly<Record<Slug, Swatch>>;
  readonly ink: ModeColor;
  readonly paper: ModeColor;
  readonly paint: StylePaint;
  readonly look: StyleLook;
};

/** 🗂️ One entry of the style registry. */
export type Style = AssetStyle | FileStyle;

/** 📄️ A style file: `🗂️catalog/🎭️styles/<style>/🔣️.json`. */
export type StyleDocument = { readonly $schema: string; readonly version: typeof STYLE_SCHEMA_VERSION; readonly style: Style };

/** ✏️ A shape of a rendition: a shape of the asset with its swatch. */
export type RenditionShape = Shape & { readonly swatch: Slug };

/** 📝️ The authored design decisions of one representation of a rendition. */
export type RenditionDecisions = { readonly essence: Text; readonly proportions: Text; readonly simplified: Text; readonly omitted: Text };

/** 🗺️ The re-drawing of an asset for one preset denominator; the style is offered inside `validRange` only, never substituted outside it. */
export type RenditionRepresentation = {
  readonly status: "authored";
  readonly denominator: ScaleDenominator;
  readonly validRange: { readonly minDenominator: number; readonly maxDenominator: number };
  readonly geometry: { readonly elevation: readonly RenditionShape[]; readonly front: readonly RenditionShape[]; readonly plan: readonly RenditionShape[] };
  readonly decisions: RenditionDecisions;
};

/** 🧱️ A solid of a styled body: a {@link VolumeSolid} of the asset's rig with its swatch (required). */
export type StyleVolumeSolid = VolumeSolid & { readonly swatch: Slug };

/** 🧊️ The handcrafted 3D body of a rendition at one preset scale (`outlineMm`: the paper width of the ink hull of this figure instead of the one of the style, for small figures whose 2D shapes use a thinner `penMm`): the same figure as the 2D drawing of that scale, hung on the bones of the asset (thermal and structural scenes always come from the realistic asset). */
export type StyleVolume = { readonly status: "authored"; readonly denominator: ScaleDenominator; readonly body: readonly StyleVolumeSolid[]; readonly outlineMm?: number; readonly decisions: RenditionDecisions };

/** 🧾️ Who drew the rendition and how. */
export type RenditionProvenance = { readonly author: string; readonly method: "handcrafted"; readonly created: string; readonly notes: Text };

/** 🧑‍🎨️ A complete handcrafted re-drawing of one asset in one style on the rig of the asset. */
export type Rendition = {
  readonly asset: Slug;
  readonly style: RenditionStyleId;
  readonly provenance: RenditionProvenance;
  readonly representations: Readonly<Partial<Record<`${ScaleDenominator}`, RenditionRepresentation>>>;
  readonly volumes: Readonly<Partial<Record<`${ScaleDenominator}`, StyleVolume>>>;
};

/** 📄️ A rendition file: `🗂️catalog/<category>/<asset>/🎭️styles/<style>/🔣️.json`. */
export type RenditionDocument = { readonly $schema: string; readonly version: typeof STYLE_SCHEMA_VERSION; readonly rendition: Rendition };
