import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createCanvas, ImageData } from "@napi-rs/canvas";
import sharp from "sharp";

const fixture = JSON.parse(await readFile(new URL("./png-alpha-sampling.json", import.meta.url), "utf8"));
const { sourceWidth, sourceHeight, width, height, background, probe, tolerance } = fixture;

for (const { id, rgba, expected, straight } of fixture.cases) {
  const input = createCanvas(sourceWidth, sourceHeight);
  input.getContext("2d").putImageData(new ImageData(Uint8ClampedArray.from(rgba.flat()), sourceWidth, sourceHeight), 0, 0);
  const average = component => (rgba[0][component] + rgba[1][component]) / 2;
  const opacity = average(3) / 255;
  const withoutPremultiplication = [0, 1, 2].map(channel => Math.round(average(channel) * opacity + background[channel] * (1 - opacity))).concat(255);
  assert.deepEqual(withoutPremultiplication, straight);
  for (const rotation of [0, Math.PI / 2]) {
    const canvas = createCanvas(width, height);
    const context = canvas.getContext("2d");
    context.fillStyle = `rgb(${background.slice(0, 3).join(",")})`;
    context.fillRect(0, 0, width, height);
    context.translate(width / 2, height / 2);
    context.rotate(rotation);
    context.drawImage(input, -width / 2, -height / 2, width, height);
    const decoded = await sharp(canvas.toBuffer("image/png")).ensureAlpha().extract({ left: probe[0], top: probe[1], width: 1, height: 1 }).raw().toBuffer();
    assert.ok([...decoded].every((sample, index) => Math.abs(sample - expected[index]) <= tolerance), `${id}: ${decoded}`);
    assert.ok([...decoded].some((sample, index) => Math.abs(sample - straight[index]) > 25));
    console.log(`${id} at ${rotation.toFixed(2)} radians: [${decoded.join(",")}] vs straight RGB control [${straight}]`);
  }
}
