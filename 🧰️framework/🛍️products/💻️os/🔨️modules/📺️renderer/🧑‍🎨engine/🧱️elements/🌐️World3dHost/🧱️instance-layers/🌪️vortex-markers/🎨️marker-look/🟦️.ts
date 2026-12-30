/** 🎨️ How a marker shows its authored colour and stays recognisable when selected or hovered without relying on colour. */
const MODERN_HSL = /^\s*hsl\(\s*(\d*\.?\d+)(?:deg)?[\s,]+(\d*\.?\d+)%[\s,]+(\d*\.?\d+)%\s*(?:[/,]\s*[\d.]+%?\s*)?\)\s*$/u;

/** 🖍️ The spelling three.js reads: it takes `hsl()` only with commas and otherwise leaves the material white. */
export function worldMarkerColorV1(color: string): string {
  return color.replace(MODERN_HSL, "hsl($1, $2%, $3%)");
}

/** 🔍️ The size of a marker against its authored radius. */
export function worldMarkerScaleV1(marker: { readonly selected?: boolean; readonly hovered?: boolean }): number {
  return marker.selected ? 1.6 : marker.hovered ? 1.3 : 1;
}
