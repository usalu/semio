/** 🫥️ Alpha to selection, the TypeScript twin of `🦀️.rs` for unrotated masks. */

export type OpaqueCase = {
  width: number;
  height: number;
  pixels?: number[];
  maskPixels?: number[];
  target: "pixels" | "mask";
  mask?: { width: number; height: number; x: number; y: number; scale: number; invert: boolean };
};

const maskValue = (pixels: number[], at: number): number => Math.round(((0.2126 * pixels[at]! + 0.7152 * pixels[at + 1]! + 0.0722 * pixels[at + 2]!) * pixels[at + 3]!) / 255);

/** 🧮️ `mask.x` and `mask.y` move the centre of the scaled mask away from the centre of the layer. */
export function opaqueCoverage(row: OpaqueCase): number[] {
  return Array.from({ length: row.width * row.height }, (_, index) => {
    if (row.target === "mask") {
      const value = maskValue(row.maskPixels!, index * 4);
      return row.mask?.invert ? 255 - value : value;
    }
    const own = row.pixels![index * 4 + 3]!;
    const mask = row.mask;
    if (!mask) return own;
    const column = Math.floor(((index % row.width) + 0.5 - row.width / 2 - mask.x) / mask.scale + mask.width / 2);
    const line = Math.floor((Math.floor(index / row.width) + 0.5 - row.height / 2 - mask.y) / mask.scale + mask.height / 2);
    const inside = column >= 0 && line >= 0 && column < mask.width && line < mask.height;
    const sampled = inside ? maskValue(row.maskPixels!, (line * mask.width + column) * 4) : 0;
    return Math.floor((own * (mask.invert ? 255 - sampled : sampled) + 127) / 255);
  });
}
