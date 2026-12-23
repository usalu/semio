/** 🎨️ Swatches from the selection: its distinct colours, fills before strokes, without those already kept; twin of the Rust module. */

export type Color = readonly [number, number, number, number];
export type Painted = { readonly fills: readonly Color[]; readonly stroke: Color | null };

/** 🔢️ The colour as the eight bits per channel it shows. */
export const colorKey = (color: Color): string => color.map((channel) => Math.round(Math.min(1, Math.max(0, channel)) * 255)).join(",");

/** 🎨️ `fills` holds the solid fill or every gradient stop of a layer. Invisible colours and colours in `kept` are skipped; at most `capacity` are returned. */
export function extractSwatches(layers: readonly Painted[], kept: readonly Color[], capacity: number): readonly Color[] {
  const seen = new Set(kept.map(colorKey));
  const swatches: Color[] = [];
  for (const color of layers.flatMap((layer) => (layer.stroke ? [...layer.fills, layer.stroke] : layer.fills))) {
    const key = colorKey(color);
    if (swatches.length >= capacity) break;
    if (color[3] <= 0 || seen.has(key)) continue;
    seen.add(key);
    swatches.push(color);
  }
  return swatches;
}
