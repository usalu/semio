import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import sharp from "sharp";
import corpus from "./🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/still-chunks.json";
import schema from "./🧫️fixtures/still-chunks.schema.json";

test("the WebP container cases conform to the neutral schema", () => {
  const ajv = new Ajv2020({ strict: true });
  expect(ajv.validate(schema, fixture)).toBe(true);
});

test("valid ancillary and outside-RIFF bytes preserve the Sharp pixel reference", async () => {
  const source = corpus.cases.find(row => row.name === fixture.base);
  expect(source).toBeDefined();
  for (const row of fixture.cases.filter(row => row.outcome === "valid")) {
    const bytes = Buffer.concat([Buffer.from(source!.base64, "base64"), Buffer.from(row.hex, "hex")]);
    if (row.placement === "inside") bytes.writeUInt32LE(bytes.length - 8, 4);
    const { data, info } = await sharp(bytes, { ignoreIcc: true }).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    expect([info.width, info.height]).toEqual([source!.width, source!.height]);
    expect(data.equals(Buffer.from(source!.rgba, "base64"))).toBe(true);
  }
});

for (const name of fixture.paged.references) {
  test(`deeply paged ${name} preserves the original pixels`, async () => {
    const source = corpus.cases.find(row => row.name === name);
    expect(source).toBeDefined();
    const bytes = Buffer.alloc(fixture.paged.encodedLength);
    Buffer.from(source!.base64, "base64").copy(bytes);
    const { data, info } = await sharp(bytes, { ignoreIcc: true }).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    expect([info.width, info.height]).toEqual([source!.width, source!.height]);
    expect(data.equals(Buffer.from(source!.rgba, "base64"))).toBe(true);
  });
}
