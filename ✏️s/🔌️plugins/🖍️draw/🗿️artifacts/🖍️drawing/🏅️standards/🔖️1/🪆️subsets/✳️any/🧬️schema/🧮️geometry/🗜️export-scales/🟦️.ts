/** 🗜️ Exporting one drawing at several scales in one step: the typed scale set, the file names and the pixel sizes; twin of the Rust module. */

export const EXPORT_SCALE_CAPACITY = 8;
export const EXPORT_SCALE_LIMIT = 16;

export type ScaleSet = { readonly scales: readonly number[] } | { readonly refusal: "empty" | "syntax" | "range" | "tooMany" };

/** 🔢️ Reads `1, 2x 0.5`: scales above 0 and up to the limit, each once, ascending. */
export function parseScales(text: string): ScaleSet {
  const words = text.split(/[\s,;]+/).filter(Boolean);
  if (words.length === 0) return { refusal: "empty" };
  const scales = new Set<number>();
  for (const word of words) {
    if (!/^(\d+(\.\d+)?|\.\d+)x?$/i.test(word)) return { refusal: "syntax" };
    const scale = Number(word.replace(/x$/i, ""));
    if (!(scale > 0 && scale <= EXPORT_SCALE_LIMIT)) return { refusal: "range" };
    scales.add(scale);
  }
  if (scales.size > EXPORT_SCALE_CAPACITY) return { refusal: "tooMany" };
  return { scales: [...scales].sort((a, b) => a - b) };
}

/** 🏷️ `stem.png` for the authored size, else `stem@2x.png`. */
export function scaledFileName(stem: string, scale: number, extension: string): string {
  return `${stem}${scale === 1 ? "" : `@${scale}x`}.${extension}`;
}

/** 📐️ The pixel size at `scale`, never below one pixel; `null` above `maximumPixels`. */
export function scaledPixelSize(width: number, height: number, scale: number, maximumPixels: number): readonly [number, number] | null {
  const size = [Math.max(1, Math.ceil(width * scale - 1e-9)), Math.max(1, Math.ceil(height * scale - 1e-9))] as const;
  return size[0] * size[1] <= maximumPixels ? size : null;
}
