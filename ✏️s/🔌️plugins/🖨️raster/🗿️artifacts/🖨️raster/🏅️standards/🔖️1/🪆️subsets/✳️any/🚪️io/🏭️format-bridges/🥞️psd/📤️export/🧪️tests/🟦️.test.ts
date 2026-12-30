import { expect, test } from "bun:test";
import Ajv from "ajv/dist/2020";
import sharp from "sharp";
import fixture from "./projection.json";
import schema from "./projection.schema.json";

test("PSD plane fixture is schema-valid and agrees with Sharp RGBA channels", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (let channel = 0; channel < 4; channel++) {
    const bytes = await sharp(Buffer.from(fixture.rgba), { raw: { width: fixture.width, height: fixture.height, channels: 4 } }).extractChannel(channel).raw().toBuffer();
    expect([...bytes]).toEqual(fixture.planes[channel]);
  }
});

test("mask coverage matches independently decoded RGBA and inversion", async () => {
  const data = await sharp(Buffer.from(fixture.maskRgba), { raw: { width: fixture.width, height: fixture.height, channels: 4 } }).raw().toBuffer();
  const coverage = Array.from({ length: fixture.width * fixture.height }, (_, i) => {
    const [r, g, b, a] = data.subarray(i * 4, i * 4 + 4);
    return Math.round((0.2126 * r + 0.7152 * g + 0.0722 * b) * a / 255);
  });
  expect(coverage).toEqual(fixture.maskCoverage);
  expect(coverage.map((value) => 255 - value)).toEqual(fixture.invertedMaskCoverage);
});
