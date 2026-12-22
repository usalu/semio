import { expect, test } from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import fixture from "../../../🧪️tests/🔣️output.json";
import schema from "../🧬️schema/🔣️.json";

test("lossless overlap oracle matches an independent WebP decoder", async () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  const row = fixture.overlap;
  const payload = Buffer.from(row.payload_hex, "hex");
  const encoded = Buffer.alloc(20 + payload.length + (payload.length & 1));
  encoded.write("RIFF", 0); encoded.writeUInt32LE(encoded.length - 8, 4); encoded.write("WEBPVP8L", 8); encoded.writeUInt32LE(payload.length, 16); payload.copy(encoded, 20);
  const { data, info } = await sharp(encoded).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  expect([info.width, info.height]).toEqual([row.width, row.height]);
  expect(Array.from(data)).toEqual(row.rgba_row.flat());
  expect(row.literal_pixels + row.copy_length).toBe(row.width * row.height);
});
