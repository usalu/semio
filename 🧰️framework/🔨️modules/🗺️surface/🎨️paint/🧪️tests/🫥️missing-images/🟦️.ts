/** 🫥️ Sharp composites the pictures that arrived over an empty canvas and gets what the surface paint host must show while the
 * others are missing. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "../🧫️fixtures/🫥️missing-images/🔣️.json";

test("layers without a picture add nothing and the arrived one shows whole", async () => {
  const { size, rgba, uploaded, document } = fixture.composite;
  const [width, height] = size as [number, number];
  const [r, g, b, alpha] = rgba as [number, number, number, number];
  const arrived = document.layers.filter((layer) => layer.imageKey === uploaded);
  const picture = await sharp({ create: { width, height, channels: 4, background: { r, g, b, alpha: alpha / 255 } } }).png().toBuffer();
  const pixels = await sharp({ create: { width, height, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 0 } } })
    .composite(arrived.map(() => ({ input: picture })))
    .raw()
    .toBuffer();
  expect([...pixels]).toEqual(Array.from({ length: width * height }, () => rgba).flat());
});
