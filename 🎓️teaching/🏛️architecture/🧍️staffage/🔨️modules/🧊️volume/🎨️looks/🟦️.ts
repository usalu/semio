/** 🎨️ The looks of the seven views as materials of one geometry.
 *
 * The geometry of a model is shared by every view: each solid has a base material (its {@link Surface}: bone, role, tone and thermal regions) and every view is a variant that rebinds the base materials to the materials of its look, exactly as the 2D depiction paints the same shapes in seven ways.
 * The base materials carry the `light-solid` look. `dark-solid` and `light-solid` paint the tone ramp of the theme (`toneColour`), glazing translucent; `dark-line` and `light-line` an unlit paper-coloured surface (glazing transparent) under ink feature edges;
 * the analytic looks (`thermal`, `forces`, `moments`) live in ../🌡️thermal and ../🏗️structure and return the same {@link LookSpec}.
 *
 * Colours are sRGB `#rrggbb` hex strings as everywhere in the depiction; a material holds them linear, as glTF and FBX expect.
 *
 * @see ../../🎨️depiction/🖍️palette/🟦️.ts — `THEMES`, `toneColour`
 */
import type { Material as AssetMaterial, Slug, StructuralPart, Text, VolumeSolid } from "../../../🧬️schema/🟦️.ts";
import type { FileStyle } from "../../../🧬️schema/🎭️style/🟦️.ts";
import type { Material, Variant } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { View } from "../../🔗️contracts/🟦️.ts";
import { type Theme, THEMES, toneColour, tx } from "../../🎨️depiction/🖍️palette/🟦️.ts";
import type { ListSolid } from "../🧊️solids/🟦️.ts";
import * as portable from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧮️math/🎯️portable/🟦️.ts";

/** 🔢️ The sRGB `#rrggbb` colour as linear `[r, g, b]`. */
export function linearOf(hex: string): [number, number, number] {
  const v = Number.parseInt(hex.slice(1), 16);
  const lin = (c: number): number => ((c /= 255) <= 0.04045 ? c / 12.92 : portable.pow(((c + 0.055) / 1.055), 2.4));
  return [lin((v >> 16) & 255), lin((v >> 8) & 255), lin(v & 255)];
}

/** 📤️ The linear `[r, g, b]` as sRGB `#rrggbb`. */
export function hexOf(linear: readonly number[]): string {
  const enc = (c: number): string => {
    const x = Math.max(0, Math.min(1, c));
    const s = x <= 0.0031308 ? x * 12.92 : 1.055 * portable.pow(x, (1 / 2.4)) - 0.055;
    return Math.round(s * 255).toString(16).padStart(2, "0");
  };
  return `#${enc(linear[0]!)}${enc(linear[1]!)}${enc(linear[2]!)}`;
}

/** 🖌️ A painted surface: sRGB colour and opacity, optionally the `roughness` (default 0.85), `metallic` (default 0) and the `emissive` sRGB colour (default none) of a styled swatch. */
export type Paint = { readonly hex: string; readonly alpha: number; readonly roughness?: number; readonly metallic?: number; readonly emissive?: string };

/** 🧱️ The material of a paint: lit (rough, non-metallic unless the paint says otherwise) or unlit, opaque or blended by its alpha. */
export function materialOf(id: Slug, title: Text, paint: Paint, unlit = false): Material {
  const [r, g, b] = linearOf(paint.hex);
  return { id, title, baseColor: [r, g, b, paint.alpha], metallic: paint.metallic ?? 0, roughness: paint.roughness ?? 0.85, emissive: paint.emissive === undefined ? [0, 0, 0] : linearOf(paint.emissive), alphaMode: paint.alpha < 1 ? "blend" : "opaque", doubleSided: paint.alpha < 1, unlit };
}

/** 🧊️ How the visible material of a coloured asset material looks: its colour and opacity, glossy when it lets light through (glass, water) or is a metal. */
export type Finish = Required<Pick<Paint, "hex" | "alpha" | "roughness" | "metallic">> & { readonly material: Slug; readonly title: Text };

/** 🔩️ Thermal conductivity in W/(m·K) from which a material counts as a metal. */
export const METAL_CONDUCTIVITY_WMK = 15;

/** 🎨️ The finishes of the materials that state a `colour`, by material id; a material without colour has none and keeps the tone ramp. */
export function finishesOf(materials: readonly AssetMaterial[]): ReadonlyMap<Slug, Finish> {
  return new Map(materials.flatMap((m) => {
    if (m.colour === undefined) return [];
    const alpha = m.opacity ?? 1;
    const metal = (m.conductivityWmK ?? 0) >= METAL_CONDUCTIVITY_WMK;
    return [[m.id, { material: m.id, title: m.title, hex: m.colour, alpha, roughness: alpha < 1 ? 0.08 : metal ? 0.4 : 0.85, metallic: metal && alpha === 1 ? 0.3 : 0 }] as const];
  }));
}

/** 🧩️ A surface: all solids of one list that share bone, role, tone, swatch, finish and binding (thermal region and layer, structural member and part), so one base material paints them. */
export type Surface = { readonly id: Slug; readonly bone: Slug; readonly role: VolumeSolid["role"]; readonly tone: number; readonly swatch?: Slug; readonly regions: readonly Slug[]; readonly layer?: Slug; readonly member?: Slug; readonly part?: StructuralPart; readonly finish?: Finish; readonly solids: readonly Slug[] };

/** 🧊️ The surfaces of a set of solids in order of first use, `surface-1`, `surface-2`, …, and the surface of every solid id. */
export function surfacesOf(solids: readonly ListSolid[], finishes?: ReadonlyMap<Slug, Finish>): { readonly surfaces: readonly Surface[]; readonly of: ReadonlyMap<Slug, Surface> } {
  const byKey = new Map<string, { id: Slug; bone: Slug; role: VolumeSolid["role"]; tone: number; swatch?: Slug; regions: readonly Slug[]; layer?: Slug; member?: Slug; part?: StructuralPart; finish?: Finish; solids: Slug[] }>();
  const of = new Map<Slug, Surface>();
  for (const solid of solids) {
    const regions = solid.region === undefined ? [] : [solid.region];
    const finish = finishes?.get(solid.material);
    const key = `${solid.bone}|${solid.role}|${solid.tone}|${solid.swatch ?? ""}|${regions.join("+")}|${solid.layer ?? ""}|${solid.member ?? ""}|${solid.part ?? ""}|${finish?.material ?? ""}`;
    let surface = byKey.get(key);
    if (surface === undefined) {
      surface = { id: `surface-${byKey.size + 1}`, bone: solid.bone, role: solid.role, tone: solid.tone, ...(solid.swatch === undefined ? {} : { swatch: solid.swatch }), regions, ...(solid.layer === undefined ? {} : { layer: solid.layer }), ...(solid.member === undefined ? {} : { member: solid.member }), ...(solid.part === undefined ? {} : { part: solid.part }), ...(finish === undefined ? {} : { finish }), solids: [] };
      byKey.set(key, surface);
    }
    surface.solids.push(solid.id);
    of.set(solid.id, surface);
  }
  return { surfaces: [...byKey.values()], of };
}

/** 🎭️ One look of one view: the time-independent key of the material a surface gets, its title, whether it is unlit, and the paint of every key at one instant. Surfaces with equal keys share one material; `paint` of a static look ignores its argument. */
export type LookSpec<Frame = undefined> = {
  readonly view: View;
  readonly unlit: boolean;
  readonly keyOf: (surface: Surface) => string;
  readonly titleOf: (key: string, surface: Surface) => Text;
  readonly paint: (frame: Frame) => ReadonlyMap<string, Paint>;
};

const glazing = (surface: Surface): boolean => surface.role === "glazing";
const toneKey = (surface: Surface): string => (surface.finish === undefined ? `${Math.round(surface.tone * 1000)}${glazing(surface) ? "-glazing" : ""}` : `finish-${surface.finish.material}`);

/** 🖌️ A material of a finish: translucent ones stay single-sided, so a closed pane or basin of water is crossed by the eye once and not blended with its own far side. */
function finishMaterialOf(id: Slug, title: Text, finish: Finish): Material {
  return { ...materialOf(id, title, finish), doubleSided: false };
}

/** 🌗️ The look of the `dark-solid` and `light-solid` views: the finish of a coloured material, else `toneColour` of the surface tone with glazing at 45 % opacity. */
export function solidLook(theme: Theme, view: "dark-solid" | "light-solid", surfaces: readonly Surface[]): LookSpec {
  const paints = new Map<string, Paint>();
  for (const s of surfaces) paints.set(toneKey(s), s.finish ?? { hex: toneColour(theme, s.tone), alpha: glazing(s) ? 0.45 : 1 });
  return { view, unlit: false, keyOf: toneKey, titleOf: (_key, s) => s.finish?.title ?? tx(`Tone ${Math.round(s.tone * 100)} %${glazing(s) ? ", glazing" : ""}`, `Tonwert ${Math.round(s.tone * 100)} %${glazing(s) ? ", Verglasung" : ""}`), paint: () => paints };
}

/** ✏️ The paper-surface look of the `dark-line` and `light-line` views: an unlit surface in the theme's paper colour that hides what lies behind it (glazing is not filled and stays transparent), drawn under the feature edges. */
export function lineLook(theme: Theme, view: "dark-line" | "light-line"): LookSpec {
  const paints = new Map<string, Paint>([["paper", { hex: THEMES[theme].background, alpha: 1 }], ["glazing", { hex: THEMES[theme].background, alpha: 0 }]]);
  return { view, unlit: true, keyOf: (s) => (glazing(s) ? "glazing" : "paper"), titleOf: (key) => (key === "glazing" ? tx("Transparent glazing", "Transparente Verglasung") : tx("Paper", "Papier")), paint: () => paints };
}

/** 🧵️ The base material of a surface in the `light-solid` look. */
export function baseMaterial(surface: Surface, title: Text): Material {
  return surface.finish === undefined ? materialOf(surface.id, title, { hex: toneColour("light", surface.tone), alpha: glazing(surface) ? 0.45 : 1 }) : finishMaterialOf(surface.id, title, surface.finish);
}

/** 🏷️ The id of the material a look gives a key: `<view>-<n>`, numbered by first use. */
export function materialIds(view: View, surfaces: readonly Surface[], look: Pick<LookSpec<never>, "keyOf">): ReadonlyMap<string, Slug> {
  const ids = new Map<string, Slug>();
  for (const surface of surfaces) {
    const key = look.keyOf(surface);
    if (!ids.has(key)) ids.set(key, `${view}-${ids.size + 1}`);
  }
  return ids;
}

/** 🔭️ A variant of the document: the view's id and title, binding every base material id to the material of its look. */
export function variantOf(view: View, title: Text, bindings: Readonly<Record<Slug, Slug>>): Variant {
  return { id: view, title, bindings };
}

/** 🎨️ The paint of a swatch of a style in a theme: the swatch colour with the roughness, metallic factor and shading of the style `look`, glowing in its own colour when the swatch is `emissive`. */
export function swatchPaint(style: FileStyle, theme: Theme, swatch: Slug): Paint {
  const entry = style.swatches[swatch];
  if (entry === undefined) throw new Error(`the style "${style.id}" has no swatch "${swatch}"`);
  return { hex: entry[theme], alpha: 1, roughness: style.look.roughness, metallic: style.look.metallic, ...(entry.emissive === true ? { emissive: entry[theme] } : {}) };
}

/** 🌗️ The swatch look of the `dark-solid` and `light-solid` views of a style: one material per swatch in the colour of the theme, shaded as the style `look` says (`unlit` is a flat colour). */
export function styleSolidLook(style: FileStyle, theme: Theme, view: "dark-solid" | "light-solid", surfaces: readonly Surface[]): LookSpec {
  const paints = new Map<string, Paint>();
  for (const s of surfaces) paints.set(s.swatch!, swatchPaint(style, theme, s.swatch!));
  return { view, unlit: style.look.shading === "unlit", keyOf: (s) => s.swatch!, titleOf: (key) => style.swatches[key]!.title, paint: () => paints };
}

/** ✏️ The paper look of the `dark-line` and `light-line` views of a style: an unlit surface in the paper colour of the style under the ink feature edges. */
export function styleLineLook(style: FileStyle, theme: Theme, view: "dark-line" | "light-line"): LookSpec {
  const paints = new Map<string, Paint>([["paper", { hex: style.paper[theme], alpha: 1 }]]);
  return { view, unlit: true, keyOf: () => "paper", titleOf: () => tx("Paper", "Papier"), paint: () => paints };
}

/** 🧵️ The base material of a surface of a styled body in the light colour of its swatch. */
export function styleBaseMaterial(style: FileStyle, surface: Surface, title: Text): Material {
  return materialOf(surface.id, title, swatchPaint(style, "light", surface.swatch!), style.look.shading === "unlit");
}

/** 📐️ Whether the feature edges of a view of a style are visible: always in the line views, in the solid views when the style `look` has an outline. */
export const styleEdgeVisible = (style: FileStyle, view: View): boolean => view.endsWith("-line") || style.look.outline !== undefined;

/** 📏️ The paper width in millimetres of the ink edges of a figure in a style at a preset denominator: the `figureMm` of its styled body (`StyleVolume.outlineMm`), else the entry of the style in `look.outline.scales`, else `look.outline.widthMm`; `undefined` without an outline. */
export const outlineWidthMm = (style: FileStyle, denominator: number, figureMm?: number): number | undefined => style.look.outline === undefined ? undefined : figureMm ?? (style.look.outline.scales as Readonly<Record<string, number | undefined>> | undefined)?.[`${denominator}`] ?? style.look.outline.widthMm;
