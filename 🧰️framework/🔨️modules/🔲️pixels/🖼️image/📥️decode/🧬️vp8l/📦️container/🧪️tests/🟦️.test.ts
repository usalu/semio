import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "../paged-webp.json";

test("paged WebP fixture matches the independent decoder", async () => {
  const encoded = Buffer.from(fixture.bytes_hex, "hex");
  const { data, info } = await sharp(encoded).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  expect([info.width, info.height]).toEqual([4, 1]);
  expect(Array.from(data)).toEqual(fixture.rgba_row.flat());
  expect(encoded.length).toBe(fixture.length);
});
