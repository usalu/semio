/** 📷️ The focal-ratio fixture against libvips and libexif (through sharp) and mathjs: every block is put into a real
 * JPEG, libexif parses and rewrites it, and the ratios are recomputed from the rewritten tags. */
import { expect, test } from "bun:test";
import { norm } from "mathjs";
import sharp from "sharp";
import fixture from "../🧫️fixtures/📷️photos/🔣️focal-ratio.json";

/** 🗂️ Numeric tags of IFD0 and the Exif IFD of a well-formed TIFF block. */
function numericTags(block: Buffer): Map<number, number> {
  const little = block.toString("latin1", 0, 2) === "II";
  const u16 = (at: number) => (little ? block.readUInt16LE(at) : block.readUInt16BE(at));
  const u32 = (at: number) => (little ? block.readUInt32LE(at) : block.readUInt32BE(at));
  const tags = new Map<number, number>();
  const directory = (at: number) => {
    for (let index = 0; index < u16(at); index += 1) {
      const entry = at + 2 + index * 12;
      const [tag, type] = [u16(entry), u16(entry + 2)];
      if (type === 3) tags.set(tag, u16(entry + 8));
      if (type === 4) tags.set(tag, u32(entry + 8));
      if (type === 5) tags.set(tag, u32(u32(entry + 8)) / u32(u32(entry + 8) + 4));
    }
  };
  directory(u32(4));
  if (tags.has(0x8769)) directory(tags.get(0x8769)!);
  return tags;
}

/** 🧮️ The focal length over the long edge the tags imply, computed apart from the Rust reader. */
function ratioOf(tags: Map<number, number>, capture: number, [width, height]: number[]): number | null {
  const plausible = (ratio: number) => ratio >= fixture.plausibleRatio[0]! && ratio <= fixture.plausibleRatio[1]!;
  const equivalent = tags.get(0xa405) ?? 0;
  const byEquivalent = (equivalent / (norm([36, 24]) as number)) * ((norm([width!, height!]) as number) / Math.max(width!, height!));
  if (equivalent > 0 && plausible(byEquivalent)) return byEquivalent;
  const [focal, resolution, unit, zoom] = [tags.get(0x920a), tags.get(0xa20e), tags.get(0xa210) ?? 2, tags.get(0xa404) ?? 0];
  const bySensor = (((focal ?? 0) * (resolution ?? 0)) / ({ 3: 10, 4: 1, 5: 0.001 }[unit] ?? 25.4) / capture) * (zoom > 0 ? zoom : 1);
  return Number.isFinite(bySensor) && plausible(bySensor) ? bySensor : null;
}

async function cameraJpeg(block: Buffer): Promise<Buffer> {
  const jpeg = await sharp({ create: { width: 64, height: 48, channels: 3, background: "#808080" } }).jpeg().toBuffer();
  const length = block.length + 8;
  return Buffer.concat([jpeg.subarray(0, 2), Buffer.from([0xff, 0xe1, length >> 8, length & 255]), Buffer.from("Exif\0\0", "latin1"), block, jpeg.subarray(2)]);
}

const readable = fixture.cases.filter((entry) => entry.ratio !== null || /equivalent|denominators|missing|millimetres/.test(entry.name));

test("libexif reads every vendor block and its tags give the fixture ratios", async () => {
  expect(readable.length).toBeGreaterThan(18);
  for (const { name, tiff, source, stored, orientation, ratio } of readable) {
    const written = Buffer.from(tiff, "hex");
    const original = numericTags(written);
    const camera = await cameraJpeg(written);
    expect((await sharp(camera).metadata()).orientation ?? 1, name).toBe(orientation);
    const rewritten = (await sharp(await sharp(camera).keepExif().jpeg().toBuffer()).metadata()).exif!;
    const parsed = numericTags(rewritten.subarray(rewritten.indexOf("Exif\0\0") === 0 ? 6 : 0));
    const capture = Math.max(original.get(0xa002) ?? 0, original.get(0xa003) ?? 0) || Math.max(...source);
    const expected = ratioOf(parsed, capture, stored);
    if (ratio === null) expect(expected, name).toBeNull();
    else expect(expected, name).toBeCloseTo(ratio, 6);
  }
});

test("libvips turns a portrait block upright, so the long edge follows the rotated picture", async () => {
  for (const { name, tiff, orientation } of fixture.cases.filter((entry) => entry.orientation > 4)) {
    const { info } = await sharp(await cameraJpeg(Buffer.from(tiff, "hex"))).autoOrient().raw().toBuffer({ resolveWithObject: true });
    expect([info.width, info.height], `${name} ${orientation}`).toEqual([48, 64]);
  }
});

test("the PNG fixture carries the eXIf block libvips wrote", async () => {
  const { hex, size, equivalentMm, ratio } = fixture.libvipsPng;
  const metadata = await sharp(Buffer.from(hex, "hex")).metadata();
  expect([metadata.width, metadata.height]).toEqual(size);
  const exif = metadata.exif!;
  const tags = numericTags(exif.subarray(exif.indexOf("Exif\0\0") === 0 ? 6 : 0));
  expect(tags.get(0xa405)).toBe(equivalentMm);
  expect(ratioOf(tags, Math.max(...size), size)).toBeCloseTo(ratio, 9);
});
