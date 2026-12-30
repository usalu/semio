import { expect, test } from "bun:test";
import sharp from "sharp";
import { gaussian, weights } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

test("weights and pixels match the shared fixture", () => {
  for (const { sigma, values } of fixture.weights) expect(weights(sigma)).toEqual(values);
  for (const c of fixture.cases) expect([...gaussian(Uint8Array.from(c.pixels), c.width, c.height, c.sigma, c.unsharp ?? undefined, c.selection ? Uint8Array.from(c.selection) : undefined)]).toEqual(c.expected);
});

test("an opaque blur agrees with libvips within its mask truncation", async () => {
  const [width, height, sigma] = [48, 32, 2];
  const rgb = Uint8Array.from({ length: width * height * 3 }, (_, i) => (((i / 3) | 0) % width < 24 ? 40 : 210));
  const rgba = Uint8Array.from({ length: width * height * 4 }, (_, i) => (i % 4 === 3 ? 255 : rgb[((i / 4) | 0) * 3 + (i % 4)]));
  const oracle = await sharp(rgb, { raw: { width, height, channels: 3 } }).blur({ sigma, precision: "float", minAmplitude: 0.001 }).raw().toBuffer();
  const ours = gaussian(rgba, width, height, sigma);
  for (let p = 0; p < width * height; p++) expect(Math.abs(ours[p * 4] - oracle[p * 3])).toBeLessThanOrEqual(2);
});
