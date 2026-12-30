import { test, expect } from "bun:test";
import sharp from "sharp";
import Ajv from "ajv/dist/2020";
import fixture from "./psd-mounted-acceptance.json";
import schema from "./psd-mounted-acceptance.schema.json";

test("layered PSD acceptance pixels agree with Sharp", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const top = [...fixture.layer.rgba];
  fixture.layer.mask.forEach((value, i) => { top[i * 4 + 3] = value; });
  const raw = { width: fixture.width, height: fixture.height, channels: 4 as const };
  const image = await sharp(Buffer.from(fixture.base.rgba), { raw }).composite([{ input: Buffer.from(top), raw }]).raw().toBuffer();
  expect([...image]).toEqual(fixture.initialRgba);
  const edited = await sharp(Buffer.from(fixture.base.rgba), { raw }).raw().toBuffer();
  expect([...edited]).toEqual(fixture.editedRgba);
  expect(fixture.layer.mask).toEqual([255, 0]);
});
