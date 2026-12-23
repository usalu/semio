/** 🔬️ Measures how far two continued leaves differ from one unbroken stroke at partial opacity (the TypeScript rasterizer twin). */
import { paintStroke, type PixelImage, type PixelPoint } from "../../../../../../../🧰️framework/🔨️modules/🔲️pixels/✍️editing/🟦️.ts";

const sample = (i: number): PixelPoint => { const row = Math.floor(i / 64), column = i % 64; return [(row % 2 === 0 ? column : 63 - column) + 0.5, row + 0.5]; };
const range = (from: number, to: number) => Array.from({ length: to - from }, (_, i) => sample(from + i));
for (const size of [1, 8]) {
  const brush = { size, hardness: size === 1 ? 1 : 0.5, opacity: 0.5, color: [255, 0, 0, 255] as [number, number, number, number] };
  const blank: PixelImage = { width: 64, height: 40, pixels: new Uint8Array(64 * 40 * 4) };
  const leaves = await paintStroke(await paintStroke(blank, range(0, 2048), brush), range(2047, 2048 + 52), brush);
  const once = new Uint8Array(blank.pixels.length);
  for (const [from, to] of [[0, 2048], [2047, 2100]] as const) {
    const alone = await paintStroke(blank, range(from, to), brush);
    for (let at = 0; at < once.length; at += 4) if (alone.pixels[at + 3]! > once[at + 3]!) once.set(alone.pixels.subarray(at, at + 4), at);
  }
  let pixels = 0, largest = 0;
  for (let at = 0; at < once.length; at += 4) { const delta = Math.abs(leaves.pixels[at + 3]! - once[at + 3]!); if (delta) pixels++; largest = Math.max(largest, delta); }
  console.log({ size, differingPixels: pixels, largestAlphaError: largest });
}
