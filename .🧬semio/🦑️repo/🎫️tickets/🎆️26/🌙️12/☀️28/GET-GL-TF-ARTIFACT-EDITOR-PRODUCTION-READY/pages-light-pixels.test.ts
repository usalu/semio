import assert from "node:assert/strict";
import { test } from "bun:test";
import sharp from "sharp";
import fixture from "./pages-light-law.json" with { type: "json" };
import { comparePunctualLightFrames } from "./pages-light-pixels.ts";

function frame(control: number[], lit: number[]) {
  const shape = { width: fixture.width, height: fixture.height, channels: 3 as const };
  const rect = ({ x, y, width, height }: typeof fixture.control, rgb: number[]) => ({
    input: Buffer.from(Array.from({ length: width * height }, () => rgb).flat()),
    raw: { width, height, channels: 3 as const },
    left: x,
    top: y,
  });
  return sharp({ create: { ...shape, background: { r: 0, g: 0, b: 0 } } })
    .composite([rect(fixture.control, control), rect(fixture.response, lit)])
    .removeAlpha().raw().toBuffer();
}

for (const example of fixture.cases) {
  test(example.id, async () => {
    const off = await frame(fixture.control.rgb, fixture.response.rgb);
    const on = await frame(example.control, example.lit);
    const result = comparePunctualLightFrames(off, on, fixture.width);
    assert.deepEqual(result, { litPixels: example.litPixels, greenPixels: 4, stableGreenPixels: example.stableGreenPixels });
    const litRegion = { left: fixture.width / 2, top: 0, width: fixture.width / 2, height: fixture.height };
    const stats = (input: Buffer) => sharp(input, { raw: { width: fixture.width, height: fixture.height, channels: 3 } }).extract(litRegion).toBuffer()
      .then(crop => sharp(crop, { raw: { width: litRegion.width, height: litRegion.height, channels: 3 } }).stats());
    const [before, after] = await Promise.all([stats(off), stats(on)]);
    assert.equal(after.channels.some((row, i) => row.mean > before.channels[i]!.mean), example.litPixels > 0);
  });
}
