/** 💧️ The eyedropper window, the TypeScript twin of `🦀️.rs`: the pixels around one pixel, clipped to the image and
 * averaged by their opacity. */
export type SampleSize = 1 | 3 | 5;

function samples(pixels: ArrayLike<number>, width: number, height: number, x: number, y: number, size: number): number[][] | null {
  if (!(x >= 0 && y >= 0 && x < width && y < height) || pixels.length < width * height * 4) return null;
  const column = Math.floor(x), row = Math.floor(y), reach = Math.floor(size / 2), found: number[][] = [];
  for (let v = Math.max(0, row - reach); v < Math.min(height, row + reach + 1); v++)
    for (let u = Math.max(0, column - reach); u < Math.min(width, column + reach + 1); u++) {
      const at = (v * width + u) * 4;
      found.push([pixels[at]!, pixels[at + 1]!, pixels[at + 2]!, pixels[at + 3]!]);
    }
  return found;
}

/** 🎨️ The straight-alpha colour of the window of `size` around `x`, `y`; `null` outside the image. */
export function windowAverage(pixels: ArrayLike<number>, width: number, height: number, x: number, y: number, size: number): [number, number, number, number] | null {
  const found = samples(pixels, width, height, x, y, size);
  if (!found) return null;
  if (size <= 1) return found[0] as [number, number, number, number];
  const alpha = found.reduce((sum, pixel) => sum + pixel[3]!, 0);
  if (alpha === 0) return [0, 0, 0, 0];
  const channel = (index: number) => Math.floor((found.reduce((sum, pixel) => sum + pixel[index]! * pixel[3]!, 0) + Math.floor(alpha / 2)) / alpha);
  return [channel(0), channel(1), channel(2), Math.floor((alpha + Math.floor(found.length / 2)) / found.length)];
}

/** 🌗️ The mean of `of` over the window of `size` around `x`, `y`; `null` outside the image. */
export function windowCoverage(pixels: ArrayLike<number>, width: number, height: number, x: number, y: number, size: number, of: (red: number, green: number, blue: number, alpha: number) => number): number | null {
  const found = samples(pixels, width, height, x, y, size);
  if (!found) return null;
  return Math.floor((found.reduce((sum, pixel) => sum + of(pixel[0]!, pixel[1]!, pixel[2]!, pixel[3]!), 0) + Math.floor(found.length / 2)) / found.length);
}
