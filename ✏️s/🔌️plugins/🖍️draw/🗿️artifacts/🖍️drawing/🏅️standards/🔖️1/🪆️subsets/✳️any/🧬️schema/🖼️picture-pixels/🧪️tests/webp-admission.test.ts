import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import sharp from "sharp";
import fixture from "../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🕸️webp/📥️decode/🧪️tests/🧫️fixtures/exif.json";
import { AdmissionJob, probePicture } from "../🟦️.ts";

for (const row of fixture.rows) {
  test(`still WebP orientation ${row.orientation} survives admission without private metadata`, async () => {
    const source = Buffer.from(row.data);
    const input = await sharp(source).metadata();
    const info = probePicture(source);
    expect(info).toEqual({ mediaType: "image/webp", width: row.width, height: row.height, orientation: row.orientation });
    const job = new AdmissionJob(source);
    let admitted;
    for (let turn = 0; turn < 16 && !admitted; turn++) admitted = job.advance();
    expect(admitted).toBeDefined();
    if (!admitted) throw Error("WebP admission stalled");
    const bytes = Buffer.from(admitted.source.data, "base64");
    const output = await sharp(bytes).metadata();
    expect(admitted.mediaType).toBe("image/webp");
    expect([admitted.width, admitted.height]).toEqual([row.width, row.height]);
    expect(admitted.source.hash).toBe(createHash("sha256").update(bytes).digest("hex"));
    expect(output.orientation).toBe(input.orientation);
    expect(output.exif!.byteLength).toBeLessThan(input.exif!.byteLength);
    expect(output.icc).toEqual(input.icc);
    const pixels = await sharp(bytes).autoOrient().ensureAlpha().raw().toBuffer();
    expect([...pixels]).toEqual(row.rgba);
  });
}

test("still WebP refuses a truncated RIFF and an animation", () => {
  const valid = Buffer.from(fixture.rows[0]!.data);
  expect(() => new AdmissionJob(valid.subarray(0, -1))).toThrow("drawing.import.image-unreadable");
  const animated = Buffer.from(valid);
  animated[20] = animated[20]! | 2;
  expect(() => new AdmissionJob(animated)).toThrow("drawing.import.image-unreadable");
});

test("still WebP refuses conflicting frame headers", () => {
  const valid = Buffer.from(fixture.rows[0]!.data);
  const mismatch = Buffer.from(valid);
  mismatch[24] = mismatch[24]! + 1;
  expect(() => new AdmissionJob(mismatch)).toThrow("drawing.import.image-unreadable");
  const frame = valid.indexOf("VP8L");
  const version = Buffer.from(valid);
  version[frame + 12] = version[frame + 12]! | 32;
  expect(() => new AdmissionJob(version)).toThrow("drawing.import.image-unreadable");
  const frameLength = valid.readUInt32LE(frame + 4);
  const duplicate = Buffer.concat([valid, valid.subarray(frame, frame + 8 + frameLength + frameLength % 2)]);
  duplicate.writeUInt32LE(duplicate.length - 8, 4);
  expect(() => new AdmissionJob(duplicate)).toThrow("drawing.import.image-unreadable");
});
