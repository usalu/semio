/** 🧽️ The magic eraser's kernel, the twin of `🦀️.rs`: the pixels similar to a clicked one and their erasure. */
import { floodSelection, validateImage, type PixelEditOptions, type PixelImage } from "../🟦️.ts";

/** 🔍️ Per-pixel coverage of the pixels whose channels lie within `tolerance` of the seed's, all of them or the 4-connected region. */
export async function similarSelection(image: PixelImage, x: number, y: number, tolerance: number, contiguous: boolean, options: PixelEditOptions = {}): Promise<Uint8Array> {
  if (contiguous) return floodSelection(image, x, y, tolerance, options);
  validateImage(image);
  const count = image.width * image.height, selection = options.selection;
  if (selection && selection.length !== count) throw new RangeError("Selection extent does not match image");
  if (![x, y, tolerance].every(Number.isInteger) || x < 0 || y < 0 || x >= image.width || y >= image.height || tolerance < 0 || tolerance > 255) throw new RangeError("Invalid flood selection seed or tolerance");
  const seed = (y * image.width + x) * 4;
  const target = image.pixels.slice(seed, seed + 4);
  return Uint8Array.from({ length: count }, (_, index) => {
    for (let channel = 0; channel < 4; channel++) if (Math.abs(image.pixels[index * 4 + channel]! - target[channel]!) > tolerance) return 0;
    return selection ? selection[index]! : 255;
  });
}

/** 🧽️ The alpha left after erasing by `coverage`, rounded to the nearest byte. */
export function erasedAlpha(alpha: number, coverage: number): number {
  return Math.floor((alpha * (255 - coverage) + 127) / 255);
}

/** 🧽️ A copy of `image` erased under `coverage`; a `mask` loses coverage only, a layer pixel without alpha becomes transparent black. */
export function eraseSimilar(image: PixelImage, coverage: Uint8Array, mask = false): PixelImage {
  validateImage(image);
  if (coverage.length !== image.width * image.height) throw new RangeError("Selection extent does not match image");
  const pixels = image.pixels.slice();
  coverage.forEach((amount, index) => {
    const at = index * 4 + 3, alpha = erasedAlpha(pixels[at]!, amount);
    if (amount === 0 || alpha === pixels[at]) return;
    if (alpha === 0 && !mask) pixels.fill(0, at - 3, at + 1);
    else pixels[at] = alpha;
  });
  return { ...image, pixels };
}
