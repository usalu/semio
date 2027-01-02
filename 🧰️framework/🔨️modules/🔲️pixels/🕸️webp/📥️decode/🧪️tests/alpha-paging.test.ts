import { expect, test } from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import fixture from "./🧫️fixtures/alpha-paging.json";
import schema from "./🧫️fixtures/alpha-paging.schema.json";

test("the filtered alpha fixture crosses its first page and matches Sharp", async () => {
  expect(new Ajv().compile(schema)(fixture)).toBe(true);
  const encoded = Buffer.from(fixture.base64, "base64");
  expect(encoded.includes(Buffer.from("ALPH"))).toBe(true);
  expect(fixture.width * fixture.height).toBeGreaterThan(4096);
  const { data, info } = await sharp(encoded).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  expect([info.width, info.height]).toEqual([fixture.width, fixture.height]);
  expect(data.toString("base64")).toBe(fixture.rgba);
});

test("the unfiltered raw alpha container crosses an encoded page and matches Sharp", async () => {
  const encoded = Buffer.from(fixture.base64, "base64");
  const rgba = Buffer.from(fixture.rgba, "base64");
  const header = encoded.indexOf("ALPH");
  const previous = encoded.readUInt32LE(header + 4);
  const length = 1 + rgba.length / 4;
  const raw = Buffer.alloc(length + (length % 2));
  for (let pixel = 0; pixel < length - 1; pixel += 1) raw[pixel + 1] = rgba[pixel * 4 + 3];
  const rebuilt = Buffer.concat([encoded.subarray(0, header + 8), raw, encoded.subarray(header + 8 + previous + (previous % 2))]);
  rebuilt.writeUInt32LE(length, header + 4);
  rebuilt.writeUInt32LE(rebuilt.length - 8, 4);
  expect(header + 8 + length).toBeGreaterThan(4096);
  expect(await sharp(rebuilt).ensureAlpha().raw().toBuffer()).toEqual(rgba);
});
