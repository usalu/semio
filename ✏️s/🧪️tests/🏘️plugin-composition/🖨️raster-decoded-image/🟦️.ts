/** 🖨️ Raster decoded images agree with the Semio image schema they are stored as, so the law lives where plugins may meet. */
import { expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import { createHash } from "node:crypto";
import { semioSchemaAjvV1 } from "@semio-tech/schema-ts/oracles/validator";
import { imageSnapshotSchema as schema } from "@semio-tech/stdio-semio/standards/v1/subsets/image/schema/snapshot";
import { contractDecodedImageFixture as fixture } from "@semio-tech/raster-js/artifacts/raster/standards/1/subsets/any/testing/fixtures/contract/decoded-image";
import { parseSemioImageSnapshot } from "@semio-tech/raster-js/artifacts/raster/standards/1/subsets/any/schema";
import { parseRasterAssetsDelta } from "@semio-tech/raster-js/artifacts/raster/standards/1/subsets/any/schema/diff";

const wire = (image: ReturnType<typeof parseSemioImageSnapshot>) => ({
  ...image,
  icc: image.icc === null ? null : Buffer.from(image.icc).toString("base64"),
  frames: image.frames.map((frame) => ({ ...frame, rgba8: Buffer.from(frame.rgba8).toString("base64") })),
});
const validate = semioSchemaAjvV1({ allErrors: true }).compile<ReturnType<typeof parseSemioImageSnapshot>>(schema);
for (const row of fixture.cases) test(`decoded image: ${row.id}`, () => {
  expect(validate(row.image)).toBe(true);
  if (!validate(row.image)) throw new Error(`decoded image ${row.id} violates its schema`);
  const image = parseSemioImageSnapshot(row.image);
  expect(wire(image)).toEqual(row.image);
  expect(parseRasterAssetsDelta({ entries: { image } }).entries.image).toEqual(image);
  const hash = createHash("sha256");
  const integer = (value: number, size: number) => { const bytes = new Uint8Array(size); const view = new DataView(bytes.buffer); if (size === 8) view.setBigUint64(0, BigInt(value), true); else view.setUint32(0, value, true); return bytes; };
  const field = (bytes: Uint8Array) => { hash.update(integer(bytes.length, 8)); hash.update(bytes); };
  field(new TextEncoder().encode(image.schema)); field(integer(image.width, 4)); field(integer(image.height, 4));
  field(new Uint8Array([["rgb", "rgba", "grayscale", "grayscaleAlpha", "indexed"].indexOf(image.colorspace), image.bitDepth])); field(integer(image.frames.length, 8));
  for (const frame of image.frames) { field(integer(frame.delayMs, 4)); field(frame.rgba8); }
  field(new Uint8Array([Number(image.icc != null)])); if (image.icc) field(image.icc); field(integer(image.metadata.length, 8));
  for (const entry of image.metadata) { field(new TextEncoder().encode(entry.key)); field(new TextEncoder().encode(entry.value)); }
  expect(`image-${hash.digest("hex").slice(0, 16)}`).toBe(row.contentId);
});
