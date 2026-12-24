/** 🪟️ Which layer stacks a retouch preview can rebuild above the composite: the edited layer's real pixels, then every layer
 * above it, so that the composite underneath only holds what lies below. */
export type PreviewLayer = { readonly id: string; readonly imageKey: string; readonly opacity: number; readonly blend: string };
export type PreviewStack = { readonly opacity: number; readonly blend: string; readonly above: readonly PreviewLayer[]; readonly hidden: readonly string[] };

type Layer = { kind?: string; id?: string; visible?: boolean; clipping?: boolean; opacity?: number; blendMode?: string; imageKey?: string; mask?: { enabled?: boolean } | null; style?: { dropShadow?: unknown; outline?: unknown } | null };

/** 🎨️ The blend modes a browser composites by the same W3C formulas. */
const BLENDS = new Set(["normal", "multiply", "screen", "overlay", "darken", "lighten", "color-dodge", "color-burn", "hard-light", "soft-light", "difference", "exclusion", "hue", "saturation", "color", "luminosity"]);

const blendOf = (layer: Layer): string | null => {
  const blend = (layer.blendMode ?? "normal").replace(/[A-Z]/g, letter => "-" + letter.toLowerCase());
  return BLENDS.has(blend) ? blend : null;
};
const plain = (layer: Layer): boolean => layer.kind === "pixel" && !layer.clipping && !layer.mask?.enabled && !layer.style?.dropShadow && !layer.style?.outline && blendOf(layer) !== null;

/** 🔎️ The stack of the layer `id`, or `null` where the browser cannot rebuild it: the layer or one above it lies in a group,
 * is masked, clipped or styled, is an adjustment or has a blend mode the browser lacks. */
export function previewStack(documentJson: string, id: string): PreviewStack | null {
  let layers: Layer[];
  try {
    layers = (JSON.parse(documentJson) as { layers?: Layer[] }).layers ?? [];
  } catch {
    return null;
  }
  const at = layers.findIndex(layer => layer.id === id), edited = layers[at];
  if (!edited || edited.visible === false || !plain(edited)) return null;
  const above: PreviewLayer[] = [], hidden = [id];
  for (const layer of layers.slice(at + 1)) {
    if (layer.visible === false) continue;
    if (!plain(layer) || !layer.id) return null;
    hidden.push(layer.id);
    if (layer.imageKey) above.push({ id: layer.id, imageKey: layer.imageKey, opacity: layer.opacity ?? 1, blend: blendOf(layer)! });
  }
  return { opacity: edited.opacity ?? 1, blend: blendOf(edited)!, above, hidden };
}
