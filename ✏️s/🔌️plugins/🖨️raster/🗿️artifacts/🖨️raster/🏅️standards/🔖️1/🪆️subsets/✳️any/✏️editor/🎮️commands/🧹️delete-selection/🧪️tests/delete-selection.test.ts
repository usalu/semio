/** 🧪️ Checks the shared Delete vectors against sharp's destination-out compositing and an independent brush-step table. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./fixture.json";

const raw = (width: number, height: number) => ({ raw: { width, height, channels: 4 as const } });

describe("🧹️ clearing a partial pixel selection", () => {
  test("alpha falls by the coverage and fully covered pixels vanish, as sharp composites them", async () => {
    const mask = Buffer.from(fixture.coverage.flatMap((coverage) => [0, 0, 0, coverage]));
    const cleared = await sharp(Buffer.from(fixture.rgba), raw(fixture.width, fixture.height))
      .composite([{ input: mask, ...raw(fixture.width, fixture.height), blend: "dest-out" }])
      .raw()
      .toBuffer();
    fixture.clearedAlpha.forEach((alpha, pixel) => expect(Math.abs(cleared[pixel * 4 + 3]! - alpha)).toBeLessThanOrEqual(1));
  });

  test("brush steps follow the size bands", () => {
    const bands = [[10, 1], [50, 5], [100, 10], [200, 25], [Infinity, 50]] as const;
    const step = (size: number) => bands.find(([below]) => size < below)![1];
    for (const { size, larger, smaller } of fixture.brushSteps) {
      expect(Math.min(2048, size + step(size))).toBe(larger);
      expect(Math.max(1, size - step(size - 1))).toBe(smaller);
    }
  });
});
