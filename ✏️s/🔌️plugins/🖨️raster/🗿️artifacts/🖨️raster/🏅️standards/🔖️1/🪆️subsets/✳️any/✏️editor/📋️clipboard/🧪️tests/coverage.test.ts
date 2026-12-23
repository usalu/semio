/** 🧪️ Checks the shared copy and cut coverage vectors against sharp's destination-in and destination-out compositing. */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "../../../🧪️tests/🧫️fixtures/📋️clipboard/🔣️.json";

const raw = { raw: { width: fixture.width, height: fixture.height, channels: 4 as const } };
const mask = Buffer.from(fixture.coverage.flatMap((coverage) => [0, 0, 0, coverage]));
const composite = (blend: "dest-in" | "dest-out") => sharp(Buffer.from(fixture.rgba.flat()), raw).composite([{ input: mask, ...raw, blend }]).raw().toBuffer();

describe("📋️ partial pixel selection clipboard", () => {
  for (const [name, blend, expected] of [["copy", "dest-in", fixture.copiedRgba], ["cut", "dest-out", fixture.cutRgba]] as const) {
    test(`${name} keeps the alpha sharp composites`, async () => {
      const actual = await composite(blend);
      expected.forEach((pixel, at) => {
        expect(Math.abs(actual[at * 4 + 3]! - pixel[3]!)).toBeLessThanOrEqual(1);
        if (pixel[3]! > 0) for (let channel = 0; channel < 3; channel++) expect(Math.abs(actual[at * 4 + channel]! - pixel[channel]!)).toBeLessThanOrEqual(3);
      });
    });
  }
});
