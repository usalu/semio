/** 💄️ Non-destructive styles of one layer: shadows, glows, overlays and a stroke (`outline`), with their admission bounds. */

export const MAX_SHADOW_OFFSET = 1000;
export const MAX_SHADOW_BLUR = 250;
export const MIN_OUTLINE_WIDTH = 0.5;
export const MAX_OUTLINE_WIDTH = 250;
export const MAX_GLOW_SIZE = 250;

export type LayerOutlinePosition = "outside" | "center" | "inside";
export type LayerDropShadow = { color: string; opacity: number; offsetX: number; offsetY: number; blur: number };
export type LayerOutline = { color: string; width: number; position: LayerOutlinePosition };
export type LayerGlow = { color: string; opacity: number; size: number };
export type LayerColorOverlay = { color: string };
export type LayerGradientOverlay = { from: string; to: string; angle: number };
export type LayerStyle = { dropShadow?: LayerDropShadow; outline?: LayerOutline; innerShadow?: LayerDropShadow; outerGlow?: LayerGlow; innerGlow?: LayerGlow; colorOverlay?: LayerColorOverlay; gradientOverlay?: LayerGradientOverlay };

export const DEFAULT_DROP_SHADOW: Readonly<LayerDropShadow> = { color: "#000000", opacity: 0.5, offsetX: 4, offsetY: 4, blur: 8 };
export const DEFAULT_OUTLINE: Readonly<LayerOutline> = { color: "#000000ff", width: 3, position: "outside" };

export const DEFAULT_GLOW: Readonly<LayerGlow> = { color: "#ffffbe", opacity: 0.75, size: 12 };
export const DEFAULT_COLOR_OVERLAY: Readonly<LayerColorOverlay> = { color: "#ff0000ff" };
export const DEFAULT_GRADIENT_OVERLAY: Readonly<LayerGradientOverlay> = { from: "#000000ff", to: "#ffffffff", angle: 90 };
const EFFECTS = { dropShadow: DEFAULT_DROP_SHADOW, outline: DEFAULT_OUTLINE, innerShadow: DEFAULT_DROP_SHADOW, outerGlow: DEFAULT_GLOW, innerGlow: DEFAULT_GLOW, colorOverlay: DEFAULT_COLOR_OVERLAY, gradientOverlay: DEFAULT_GRADIENT_OVERLAY } as const;
const MEMBERS: Readonly<Record<string, readonly [keyof typeof EFFECTS, string]>> = {
  ...Object.fromEntries(([["shadow", "dropShadow"], ["innerShadow", "innerShadow"]] as const).flatMap(([prefix, effect]) => (["Color", "Opacity", "OffsetX", "OffsetY", "Blur"] as const).map((name) => [prefix + name, [effect, name[0]!.toLowerCase() + name.slice(1)] as const]))),
  ...Object.fromEntries((["outerGlow", "innerGlow"] as const).flatMap((effect) => (["Color", "Opacity", "Size"] as const).map((name) => [effect + name, [effect, name.toLowerCase()] as const]))),
  outlineColor: ["outline", "color"], outlineWidth: ["outline", "width"], outlinePosition: ["outline", "position"],
  overlayColor: ["colorOverlay", "color"], gradientFrom: ["gradientOverlay", "from"], gradientTo: ["gradientOverlay", "to"], gradientAngle: ["gradientOverlay", "angle"],
};

/** 🎨️ Reads `#` followed by exactly `bytes` pairs of hex digits; missing channels are opaque. */
export function parseStyleColor(value: string, bytes: 3 | 4): [number, number, number, number] | undefined {
  if (!new RegExp(`^#[0-9a-fA-F]{${bytes * 2}}$`).test(value)) return undefined;
  const channel = (at: number) => (at < bytes ? Number.parseInt(value.slice(1 + at * 2, 3 + at * 2), 16) : 255);
  return [channel(0), channel(1), channel(2), channel(3)];
}

/** 🎛️ `current` with one inspector member set from its text form; `fault` is the notice code of a refusal and a `null`
 * style means no effect is left. */
export function editLayerStyle(current: LayerStyle | null, field: string, value: string): { style: LayerStyle | null } | { fault: string } {
  const style = structuredClone(current ?? {}) as Record<string, Record<string, unknown> | undefined>;
  const refused = { fault: "raster.style.value" };
  const member = Object.hasOwn(MEMBERS, field) ? MEMBERS[field] : undefined;
  if (Object.hasOwn(EFFECTS, field)) {
    if (value !== "true" && value !== "false") return refused;
    if (value === "false") delete style[field];
    else style[field] ??= { ...EFFECTS[field as keyof typeof EFFECTS] };
  } else if (member) {
    const [effect, name] = member;
    const target = (style[effect] ??= { ...EFFECTS[effect] });
    if (name === "position") {
      if (value !== "outside" && value !== "center" && value !== "inside") return refused;
      target[name] = value;
    } else if (typeof (EFFECTS[effect] as Record<string, unknown>)[name] === "string") target[name] = value.trim().toLowerCase();
    else {
      if (value.trim() === "" || !Number.isFinite(Number(value))) return refused;
      target[name] = Number(value);
    }
  } else return { fault: "raster.style.member" };
  const fault = layerStyleFault(style as LayerStyle);
  if (fault) return { fault };
  return { style: Object.values(style).some(Boolean) ? (style as LayerStyle) : null };
}

/** 🛡️ The notice code of the first offending member, `undefined` when the style is admitted. */
export function layerStyleFault(style: LayerStyle): string | undefined {
  const { dropShadow, innerShadow, outerGlow, innerGlow, colorOverlay, gradientOverlay, outline } = style;
  for (const shadow of [dropShadow, innerShadow]) {
    if (!shadow) continue;
    if (!parseStyleColor(shadow.color, 3)) return "raster.style.color";
    if (!(shadow.opacity >= 0 && shadow.opacity <= 1)) return "raster.style.opacity";
    if (![shadow.offsetX, shadow.offsetY].every(value => Math.abs(value) <= MAX_SHADOW_OFFSET)) return "raster.style.offset";
    if (!(shadow.blur >= 0 && shadow.blur <= MAX_SHADOW_BLUR)) return "raster.style.blur";
  }
  for (const glow of [outerGlow, innerGlow]) {
    if (!glow) continue;
    if (!parseStyleColor(glow.color, 3)) return "raster.style.color";
    if (!(glow.opacity >= 0 && glow.opacity <= 1)) return "raster.style.opacity";
    if (!(glow.size >= 0 && glow.size <= MAX_GLOW_SIZE)) return "raster.style.blur";
  }
  if (colorOverlay && !parseStyleColor(colorOverlay.color, 4)) return "raster.style.color";
  if (gradientOverlay) {
    if (!parseStyleColor(gradientOverlay.from, 4) || !parseStyleColor(gradientOverlay.to, 4)) return "raster.style.color";
    if (!(Math.abs(gradientOverlay.angle) <= 360)) return "raster.style.value";
  }
  if (outline) {
    if (!parseStyleColor(outline.color, 4)) return "raster.style.color";
    if (!(outline.width >= MIN_OUTLINE_WIDTH && outline.width <= MAX_OUTLINE_WIDTH)) return "raster.style.width";
  }
  return undefined;
}
