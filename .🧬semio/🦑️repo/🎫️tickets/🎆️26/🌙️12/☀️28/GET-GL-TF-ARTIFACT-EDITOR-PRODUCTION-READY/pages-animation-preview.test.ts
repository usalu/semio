import { expect, test } from "bun:test";
import sharp from "sharp";
import { changedAnimationSamples } from "./pages-animation-preview.ts";
import law from "./pages-animation-preview-law.json" with { type: "json" };

test("animation preview distinguishes a translated frame from its restored pose", async () => {
  const { width, height, firstX, lastX, y, changedSamples } = law.fixture;
  const rectangle = await sharp({ create: { width, height, channels: 3, background: "#bfd24a" } }).png().toBuffer();
  const render = (left: number) => sharp({ create: {
    width: law.extent, height: law.extent, channels: 3, background: "#132839",
  } }).composite([{ input: rectangle, left, top: y }]).removeAlpha().raw().toBuffer();
  const first = await render(firstX);
  const last = await render(lastX);
  expect(changedAnimationSamples(first, last)).toBe(changedSamples);
  expect(changedAnimationSamples(first, first)).toBe(0);
  expect(changedAnimationSamples(first, await render(firstX))).toBe(0);
  expect(() => changedAnimationSamples(first, last.subarray(3))).toThrow();
});
