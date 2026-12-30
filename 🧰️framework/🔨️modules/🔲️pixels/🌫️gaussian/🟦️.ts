/** 🌫️ TypeScript twin of `🦀️.rs`: separable Gaussian blur and unsharp mask in exact integers on alpha-weighted colour. */

export type Sharpening = { readonly amount: number; readonly threshold: number } | undefined;

export const MAXIMUM_SIGMA = 100;
const UNIT = 65_536;

function expNegative(x: number): number {
  let halvings = 0;
  let small = x;
  while (small > 0.5) { small *= 0.5; halvings++; }
  let result = 1;
  for (let term = 14; term >= 1; term--) result = 1 - (result * small) / term;
  for (let i = 0; i < halvings; i++) result *= result;
  return result;
}

/** ⚖️ One side of the kernel, centre first, in units of 1/65536. */
export function weights(sigma: number): number[] {
  const radius = Math.ceil(3 * sigma);
  const values = Array.from({ length: radius + 1 }, (_, i) => expNegative((i * i) / (2 * sigma * sigma)));
  let tail = 0;
  for (let i = 1; i <= radius; i++) tail += values[i];
  const total = values[0] + 2 * tail;
  const result = new Array<number>(radius + 1).fill(0);
  let sum = 0;
  let given = 0;
  for (let i = radius; i >= 1; i--) {
    sum += values[i];
    const through = Math.floor((sum / total) * UNIT + 0.5);
    result[i] = through - given;
    given = through;
  }
  result[0] = UNIT - 2 * given;
  return result;
}

/** 🌫️ The blurred or unsharp-masked copy of a straight RGBA8 image, limited by an optional coverage mask. */
export function gaussian(pixels: Uint8Array, width: number, height: number, sigma: number, sharpening?: Sharpening, selection?: Uint8Array): Uint8Array {
  if (!(sigma > 0 && sigma <= MAXIMUM_SIGMA) || pixels.length !== width * height * 4 || (selection && selection.length !== width * height)) throw new RangeError("invalid blur");
  const kernel = weights(sigma);
  const radius = kernel.length - 1;
  const clamp = (v: number, max: number) => Math.max(0, Math.min(max, v));
  const middle = new Uint16Array(width * height * 4);
  const weighted = (x: number, y: number, c: number) => {
    const at = (y * width + x) * 4;
    return pixels[at + 3] * (c === 3 ? 255 : pixels[at + c]);
  };
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) for (let c = 0; c < 4; c++) {
    let sum = weighted(x, y, c) * kernel[0] + UNIT / 2;
    for (let i = 1; i <= radius; i++) sum += (weighted(clamp(x - i, width - 1), y, c) + weighted(clamp(x + i, width - 1), y, c)) * kernel[i];
    middle[(y * width + x) * 4 + c] = Math.floor(sum / UNIT);
  }
  const output = new Uint8Array(pixels.length);
  const sum = [0, 0, 0, 0];
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    for (let c = 0; c < 4; c++) {
      let value = middle[(y * width + x) * 4 + c] * kernel[0] + UNIT / 2;
      for (let i = 1; i <= radius; i++) value += (middle[(clamp(y - i, height - 1) * width + x) * 4 + c] + middle[(clamp(y + i, height - 1) * width + x) * 4 + c]) * kernel[i];
      sum[c] = Math.floor(value / UNIT);
    }
    const at = (y * width + x) * 4;
    const before = pixels.subarray(at, at + 4);
    const alpha = sum[3];
    const opaque = Math.floor((alpha + 127) / 255);
    let after: ArrayLike<number> = opaque === 0 ? [0, 0, 0, 0] : [0, 1, 2, 3].map((c) => (c === 3 ? opaque : Math.min(255, Math.floor((sum[c] * 255 + Math.floor(alpha / 2)) / alpha))));
    if (sharpening) {
      const blurred = after;
      after = before[3] === 0 || blurred[3] === 0 ? before : [0, 1, 2, 3].map((c) => {
        const difference = before[c] - blurred[c];
        if (c === 3 || Math.abs(difference) < sharpening.threshold) return before[c];
        return clamp(before[c] + Math.sign(difference) * Math.floor((Math.abs(difference) * sharpening.amount + 50) / 100), 255);
      });
    }
    const coverage = selection ? selection[y * width + x] : 255;
    const kept = before[3] * (255 - coverage);
    const taken = after[3]! * coverage;
    const weight = kept + taken;
    for (let c = 0; c < 4; c++) output[at + c] = coverage === 0 ? before[c] : coverage === 255 ? after[c]! : c === 3 ? Math.floor((weight + 127) / 255) : weight === 0 ? before[c] : Math.floor((before[c] * kept + after[c]! * taken + Math.floor(weight / 2)) / weight);
  }
  return output;
}
