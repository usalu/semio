import assert from "node:assert/strict";
import { Buffer } from "node:buffer";
import { blake3 } from "@noble/hashes/blake3.js";
import sharp from "sharp";

/** 📦️ Verifies the browser download independently of the app's portable reader. */
export async function assertPortableRasterArchive(archive, original, tolerance) {
  assert.equal(archive.toString("ascii", 0, 8), "SEMIOAP1");
  const canonicalBytes = Number(archive.readBigUInt64BE(8));
  const closureBytes = Number(archive.readBigUInt64BE(16));
  const start = 24 + canonicalBytes;
  assert(canonicalBytes > 0 && canonicalBytes < 512 * 1024);
  assert.equal(start + closureBytes, archive.length);
  assert.equal(archive.toString("ascii", start, start + 8), "SEMIOBP1");
  assert.equal(archive.readUInt32BE(start + 8), 1);
  const size = Number(archive.readBigUInt64BE(start + 12));
  const pages = archive.readUInt32BE(start + 20);
  const root = archive.toString("ascii", start + 24, start + 88);
  assert.match(root, /^[0-9a-f]{64}$/u);
  const { data: expected, info } = await sharp(original).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.equal(info.channels, 4);
  assert.equal(expected.length, size);
  assert.equal(pages, Math.ceil(size / 65480));
  let offset = start + 88;
  let compared = 0;
  let digest = root;
  let worst = 0;
  for (let index = 0; index < pages; index++) {
    const length = archive.readUInt32BE(offset);
    assert(length >= 56 && length <= 65536 && offset + 4 + length <= archive.length);
    const page = archive.subarray(offset + 4, offset + 4 + length);
    assert.equal(Buffer.from(blake3(page)).toString("hex"), digest);
    assert.equal(page.toString("ascii", 0, 4), "SPB1");
    assert.equal(page.readUInt32BE(4), index);
    assert.equal(page.readUInt32BE(8), pages);
    assert.equal(Number(page.readBigUInt64BE(12)), size);
    assert.equal(page.readUInt32BE(20), length - 56);
    digest = page.toString("hex", 24, 56);
    for (const byte of page.subarray(56)) worst = Math.max(worst, Math.abs(byte - expected[compared++]));
    offset += 4 + length;
  }
  assert.equal(digest, "0".repeat(64));
  assert.equal(compared, size);
  assert.equal(offset, archive.length);
  assert(worst <= tolerance, `Maximum portable raster channel difference ${worst} exceeds ${tolerance}`);
  return { root, canonicalBytes, closureBytes, size, pages, worst };
}
