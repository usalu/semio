import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { PNG } from "pngjs";
import sharp from "sharp";
import { previewPixelEvidence } from "./box-preview-pixels.mjs";

const fixture = JSON.parse(readFileSync(new URL("./box-preview-pixels.json", import.meta.url), "utf8"));
const { width, height, background, body, policy } = fixture;

const raw = (rectangle, paint = body) => ({
  width, height, data: Uint8Array.from({ length: width * height * 4 }, (_, offset) => {
    const pixel = offset >> 2;
    const x = pixel % width;
    const y = Math.floor(pixel / width);
    const color = rectangle && x >= rectangle[0] && y >= rectangle[1] && x < rectangle[2] && y < rectangle[3]
      ? paint : background;
    return color[offset % 4];
  }),
});

test("the Box footprint adds a filled region, moves, and clears in the composited pixels", async () => {
  const first = raw(fixture.first);
  const next = raw(fixture.next);
  const cleared = raw();
  const noise = raw([0, 0, width, height], fixture.noise);
  const frames = [first, next, cleared, noise];
  const decoded = await Promise.all(frames.map(async ({ data }) =>
    PNG.sync.read(await sharp(data, { raw: { width, height, channels: 4 } }).png().toBuffer())));
  const evidence = previewPixelEvidence(...decoded);
  expect(evidence).toEqual({ passed: true, interiorPixels: fixture.expectedInteriorPixels });

  const independent = async (before, after) => {
    const pipeline = bytes => sharp(bytes, { raw: { width, height, channels: 4 } }).removeAlpha();
    const image = await pipeline(before.data)
      .composite([{ input: await pipeline(after.data).png().toBuffer(), blend: "difference" }])
      .removeAlpha().raw().toBuffer();
    let interior = 0;
    for (let y = 1; y < height - 1; y++) {
      for (let x = 1; x < width - 1; x++) {
        const opaque = [-1, 0, 1].every(dy => [-1, 0, 1].every(dx => {
          const index = ((y + dy) * width + x + dx) * 3;
          return Math.max(...image.subarray(index, index + 3)) >= policy.channelDelta;
        }));
        interior += Number(opaque);
      }
    }
    return interior;
  };
  expect(await Promise.all([[first, cleared], [next, cleared], [first, next], [cleared, noise]]
    .map(([before, after]) => independent(before, after)))).toEqual(Object.values(evidence.interiorPixels));
});

test("point and edge overlays, stale footprints, and unsettled frames fail", () => {
  const first = raw(fixture.first);
  const next = raw(fixture.next);
  const blank = raw();
  const guide = raw(fixture.guide);
  expect(previewPixelEvidence(guide, guide, blank, blank, policy).passed).toBe(false);
  expect(previewPixelEvidence(blank, blank, blank, blank, policy).passed).toBe(false);
  expect(previewPixelEvidence(first, first, blank, blank, policy).passed).toBe(false);
  expect(previewPixelEvidence(first, next, next, next, policy).passed).toBe(false);
  expect(previewPixelEvidence(first, next, blank, first, policy).passed).toBe(false);
  expect(() => previewPixelEvidence({ ...first, width: 23 }, next, blank, blank, policy)).toThrow(/dimensions/u);
});
