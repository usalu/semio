/** 🐍️ The long-stroke fixture against `sharp`: chunks of 2048 points merged by the stronger painting equal one unbroken
 * stroke for opaque, translucent and soft brushes. The oracle paints short pieces cut elsewhere and lets `sharp` take
 * each pixel's maximum alpha. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import law from "./🧫️fixtures/🔣️.json";
import { paintStroke, type PixelImage, type PixelPoint } from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/✍️editing/🟦️.ts";

const CHUNK = 2048;
const span = law.width - 8;

const serpentine = (count: number): PixelPoint[] =>
  Array.from({ length: count }, (_, index) => {
    const row = Math.floor(index / span), at = index % span;
    return [4.5 + (row % 2 === 0 ? at : span - 1 - at), 4.5 + ((row * 3) % span)];
  });

const pieces = (points: PixelPoint[], length: number): PixelPoint[][] =>
  Array.from({ length: Math.ceil((points.length - 1) / (length - 1)) }, (_, index) => points.slice(index * (length - 1), index * (length - 1) + length));

const blank = (): PixelImage => ({ width: law.width, height: law.width, pixels: new Uint8Array(law.width * law.width * 4) });

const paint = (points: PixelPoint[], row: (typeof law.cases)[number]): Promise<PixelImage> =>
  paintStroke(blank(), points, { size: row.size, hardness: row.hardness, opacity: row.opacity, color: law.color as [number, number, number, number] });

/** 🥇️ The TypeScript statement of `keep_strongest` on a blank canvas. */
const chunked = async (points: PixelPoint[], row: (typeof law.cases)[number]): Promise<Uint8Array> => {
  const out = new Uint8Array(law.width * law.width * 4);
  const distance = (pixels: Uint8Array, at: number) => pixels[at]! + pixels[at + 1]! + pixels[at + 2]! + pixels[at + 3]!;
  for (const chunk of pieces(points, CHUNK)) {
    const image = await paint(chunk, row);
    for (let at = 0; at < out.length; at += 4) if (distance(image.pixels, at) > distance(out, at)) out.set(image.pixels.subarray(at, at + 4), at);
  }
  return out;
};

const alpha = (pixels: Uint8Array): Buffer => Buffer.from(Uint8Array.from({ length: pixels.length / 4 }, (_, index) => pixels[index * 4 + 3]!));

const strongest = async (points: PixelPoint[], row: (typeof law.cases)[number]): Promise<Buffer> => {
  const raw = { width: law.width, height: law.width, channels: 1 as const };
  const layers = [];
  for (const piece of pieces(points, law.piece)) layers.push({ input: alpha((await paint(piece, row)).pixels), raw, blend: "lighten" as const });
  return sharp(Buffer.alloc(law.width * law.width), { raw }).composite(layers).toColourspace("b-w").raw().toBuffer();
};

for (const row of law.cases) {
  test(`${row.name}: chunks equal the unbroken stroke`, async () => {
    const points = serpentine(row.samples);
    const painted = await chunked(points, row);
    expect(alpha(painted).equals(await strongest(points, row))).toBe(true);
    for (let at = 0; at < painted.length; at += 4) if (painted[at + 3]) expect([painted[at], painted[at + 1], painted[at + 2]]).toEqual(law.color.slice(0, 3));
  });
}
