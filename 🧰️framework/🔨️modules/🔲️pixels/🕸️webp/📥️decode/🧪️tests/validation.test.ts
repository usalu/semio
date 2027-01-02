import { expect, test } from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import fixture from "./🧫️fixtures/validation.json";
import schema from "./🧫️fixtures/validation.schema.json";

test("the neutral validation cases conform to their schema", () => {
  const valid = new Ajv().compile(schema);
  expect(valid(fixture)).toBe(true);
  expect(new Set(fixture.cases.map(row => row.readable)).size).toBe(2);
});

for (const row of fixture.cases) {
  test(`WebP entropy ${row.name} after a valid header`, async () => {
    const data = Buffer.from(row.data, "base64");
    const metadata = await sharp(data).metadata();
    expect([metadata.width, metadata.height, metadata.orientation]).toEqual([row.width, row.height, row.orientation]);
    const decoding = sharp(data).autoOrient().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    if (row.readable) {
      const result = await decoding;
      expect([result.info.width, result.info.height]).toEqual([row.height, row.width]);
      expect(result.data.byteLength).toBe(row.width * row.height * 4);
    } else {
      await expect(decoding).rejects.toThrow();
    }
  });
}
