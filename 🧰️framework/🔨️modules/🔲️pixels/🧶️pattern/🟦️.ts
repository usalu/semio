/** 🧶️ Pattern fill, the TypeScript twin of `🦀️.rs`: the pattern repeats from `offset`, each of its pixels `scale` pixels wide,
 * and is laid over what is selected. Neighbourhood zero; the phase follows image coordinates. */
import { coverTiles, type CoverRect } from "../🧭️tile-cover/🟦️.ts";
import { sourceOver, type PixelImage } from "../✍️editing/🟦️.ts";

export const MAXIMUM_PATTERN_SIDE = 512;
export const MAXIMUM_SCALE = 16;
export type PatternPlacement = { scale: number; offset: readonly [number, number]; opacity: number; target: "pixels" | "mask" };

/** 🧵️ A pattern placed on an image. */
export class PatternFill {
  private readonly pattern: PixelImage;
  private readonly placement: PatternPlacement;
  constructor(pattern: PixelImage, placement: PatternPlacement) {
    const side = (value: number) => Number.isInteger(value) && value >= 1 && value <= MAXIMUM_PATTERN_SIDE;
    if (!side(pattern.width) || !side(pattern.height) || pattern.pixels.length !== pattern.width * pattern.height * 4) throw new RangeError("pattern");
    if (!Number.isInteger(placement.scale) || placement.scale < 1 || placement.scale > MAXIMUM_SCALE || !(placement.opacity >= 0 && placement.opacity <= 1) || !placement.offset.every(Number.isInteger)) throw new RangeError("setting");
    this.pattern = pattern;
    this.placement = placement;
  }

  /** 📍️ The pattern pixel over the image pixel `x`, `y`. */
  sample(x: number, y: number): [number, number, number, number] {
    const { scale, offset } = this.placement, { width, height, pixels } = this.pattern;
    const along = (at: number, origin: number, side: number) => ((Math.floor((at - origin) / scale) % side) + side) % side;
    const at = (along(y, offset[1], height) * width + along(x, offset[0], width)) * 4;
    return [pixels[at]!, pixels[at + 1]!, pixels[at + 2]!, pixels[at + 3]!];
  }

  /** 🧭️ The tiles the fill can change: those of the selection's bounds, or of the whole image without a selection. */
  static tiles(bounds: CoverRect | null, width: number, height: number): CoverRect[] {
    return coverTiles([bounds ?? { x: 0, y: 0, width, height }], width, height);
  }

  /** 🎨️ Fills `window`, the RGBA8 pixels of `rect`; answers whether a byte changed. */
  paint(window: Uint8Array, rect: CoverRect, selection?: Uint8Array): boolean {
    const pixels = rect.width * rect.height;
    if (window.length !== pixels * 4 || (selection !== undefined && selection.length !== pixels)) throw new RangeError("samples");
    let changed = false;
    for (let at = 0; at < pixels; at++) {
      const source = this.sample(rect.x + (at % rect.width), rect.y + Math.floor(at / rect.width));
      const amount = ((selection?.[at] ?? 255) / 255) * this.placement.opacity;
      if (amount <= 0 || source[3] === 0) continue;
      const before = [window[at * 4]!, window[at * 4 + 1]!, window[at * 4 + 2]!, window[at * 4 + 3]!] as const;
      let after: readonly number[];
      if (this.placement.target === "pixels") after = sourceOver(before, source, amount);
      else {
        const grey = Math.floor((2126 * source[0] + 7152 * source[1] + 722 * source[2] + 5000) / 10_000);
        after = [before[0], before[1], before[2], Math.round(Math.max(0, Math.min(255, before[3] + (grey - before[3]) * ((source[3] / 255) * amount))))];
      }
      changed ||= after.some((channel, c) => channel !== before[c]);
      window.set(after, at * 4);
    }
    return changed;
  }
}
