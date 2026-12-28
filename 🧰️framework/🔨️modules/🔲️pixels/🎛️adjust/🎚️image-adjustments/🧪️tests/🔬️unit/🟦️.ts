/** 🧪️ The slider mapping against the shared cases: the listed effects, and their pixels against `sharp` (invert, brightness,
 * contrast), Three.js HSL (hue and saturation) and the colour balance formula written out (warmth). */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import { applyEffect } from "../../../🟦️.ts";
import fixture from "../🧫️fixtures/🔣️.json";
import { adjustmentCacheKey, adjustmentEffects, adjustmentRefusal, NEUTRAL_ADJUSTMENTS, type ImageAdjustments } from "../../🟦️.ts";

const width = fixture.rgb.length / 3;
const painted = (adjust: ImageAdjustments): number[] => {
  const start = Uint8Array.from({ length: width * 4 }, (_, at) => (at % 4 === 3 ? 255 : fixture.rgb[Math.floor(at / 4) * 3 + (at % 4)]!));
  const done = adjustmentEffects(adjust).reduce((pixels, effect) => applyEffect(effect, { x: 0, y: 0, width, height: 1 }, pixels), start);
  return [...done].filter((_, at) => at % 4 !== 3);
};

describe("image adjustments", () => {
  test("effects, keys and pixels", () => {
    for (const row of fixture.cases) {
      expect<unknown>(adjustmentEffects(row.adjust)).toEqual(row.effects);
      expect(adjustmentCacheKey(row.adjust)).toBe(row.key);
      painted(row.adjust).forEach((value, at) => expect(Math.abs(value - row.pixels[at]!)).toBeLessThanOrEqual(row.tolerance));
    }
  });
  test("inversion and brightness are sharp's negate and linear", async () => {
    const raw = () => sharp(Buffer.from(fixture.rgb), { raw: { width, height: 1, channels: 3 } });
    expect(painted({ ...NEUTRAL_ADJUSTMENTS, invert: true })).toEqual([...(await raw().negate().raw().toBuffer())]);
    for (const brightness of [-77, -1, 1, 33, 100]) expect(painted({ ...NEUTRAL_ADJUSTMENTS, brightness })).toEqual([...(await raw().linear(1, brightness).raw().toBuffer())]);
  });
  test("order and ranges", () => {
    expect(adjustmentEffects(fixture.order.adjust).map((effect) => effect.kind)).toEqual(fixture.order.kinds as never);
    expect(adjustmentCacheKey(fixture.order.adjust)).toBe(fixture.order.key);
    for (const row of fixture.refusals) {
      expect<unknown>(adjustmentRefusal(row.adjust)).toBe(row.field);
      expect(() => adjustmentEffects(row.adjust)).toThrow(RangeError);
    }
    for (let value = -100; value <= 100; value++) expect(() => painted({ ...NEUTRAL_ADJUSTMENTS, brightness: value, contrast: value, warmth: value, saturation: value, hue: value })).not.toThrow();
  });
});
