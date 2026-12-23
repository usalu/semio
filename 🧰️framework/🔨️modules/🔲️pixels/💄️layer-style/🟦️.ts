/** 💄️ Non-destructive styles of one layer: a drop shadow and an outline, with their admission bounds. */

export const MAX_SHADOW_OFFSET = 1000;
export const MAX_SHADOW_BLUR = 250;
export const MIN_OUTLINE_WIDTH = 0.5;
export const MAX_OUTLINE_WIDTH = 250;

export type LayerOutlinePosition = "outside" | "center" | "inside";
export type LayerDropShadow = { color: string; opacity: number; offsetX: number; offsetY: number; blur: number };
export type LayerOutline = { color: string; width: number; position: LayerOutlinePosition };
export type LayerStyle = { dropShadow?: LayerDropShadow; outline?: LayerOutline };

export const DEFAULT_DROP_SHADOW: Readonly<LayerDropShadow> = { color: "#000000", opacity: 0.5, offsetX: 4, offsetY: 4, blur: 8 };
export const DEFAULT_OUTLINE: Readonly<LayerOutline> = { color: "#000000ff", width: 3, position: "outside" };

/** 🎨️ Reads `#` followed by exactly `bytes` pairs of hex digits; missing channels are opaque. */
export function parseStyleColor(value: string, bytes: 3 | 4): [number, number, number, number] | undefined {
  if (!new RegExp(`^#[0-9a-fA-F]{${bytes * 2}}$`).test(value)) return undefined;
  const channel = (at: number) => (at < bytes ? Number.parseInt(value.slice(1 + at * 2, 3 + at * 2), 16) : 255);
  return [channel(0), channel(1), channel(2), channel(3)];
}

/** 🎛️ `current` with one inspector member set from its text form; `fault` is the notice code of a refusal and a `null`
 * style means no effect is left. */
export function editLayerStyle(current: LayerStyle | null, field: string, value: string): { style: LayerStyle | null } | { fault: string } {
  const style: LayerStyle = structuredClone(current ?? {});
  const refused = { fault: "raster.style.value" };
  const number = () => (value.trim() !== "" && Number.isFinite(Number(value)) ? Number(value) : undefined);
  if (field === "dropShadow" || field === "outline") {
    if (value !== "true" && value !== "false") return refused;
    if (value === "false") delete style[field];
    else if (field === "dropShadow") style.dropShadow ??= { ...DEFAULT_DROP_SHADOW };
    else style.outline ??= { ...DEFAULT_OUTLINE };
  } else if (["shadowColor", "shadowOpacity", "shadowOffsetX", "shadowOffsetY", "shadowBlur"].includes(field)) {
    const shadow = (style.dropShadow ??= { ...DEFAULT_DROP_SHADOW });
    if (field === "shadowColor") shadow.color = value.trim().toLowerCase();
    else {
      const next = number();
      if (next === undefined) return refused;
      shadow[({ shadowOpacity: "opacity", shadowOffsetX: "offsetX", shadowOffsetY: "offsetY", shadowBlur: "blur" } as const)[field as "shadowBlur"]] = next;
    }
  } else if (["outlineColor", "outlineWidth", "outlinePosition"].includes(field)) {
    const outline = (style.outline ??= { ...DEFAULT_OUTLINE });
    if (field === "outlineColor") outline.color = value.trim().toLowerCase();
    else if (field === "outlinePosition") {
      if (value !== "outside" && value !== "center" && value !== "inside") return refused;
      outline.position = value;
    } else {
      const next = number();
      if (next === undefined) return refused;
      outline.width = next;
    }
  } else return { fault: "raster.style.member" };
  const fault = layerStyleFault(style);
  if (fault) return { fault };
  return { style: style.dropShadow || style.outline ? style : null };
}

/** 🛡️ The notice code of the first offending member, `undefined` when the style is admitted. */
export function layerStyleFault(style: LayerStyle): string | undefined {
  const { dropShadow: shadow, outline } = style;
  if (shadow) {
    if (!parseStyleColor(shadow.color, 3)) return "raster.style.color";
    if (!(shadow.opacity >= 0 && shadow.opacity <= 1)) return "raster.style.opacity";
    if (![shadow.offsetX, shadow.offsetY].every(value => Math.abs(value) <= MAX_SHADOW_OFFSET)) return "raster.style.offset";
    if (!(shadow.blur >= 0 && shadow.blur <= MAX_SHADOW_BLUR)) return "raster.style.blur";
  }
  if (outline) {
    if (!parseStyleColor(outline.color, 4)) return "raster.style.color";
    if (!(outline.width >= MIN_OUTLINE_WIDTH && outline.width <= MAX_OUTLINE_WIDTH)) return "raster.style.width";
  }
  return undefined;
}
