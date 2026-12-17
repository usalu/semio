import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { deflateSync } from "node:zlib";
import sharp from "sharp";

const fixture = JSON.parse(await readFile(new URL("./compressed-clipboard-fixture.json", import.meta.url), "utf8"));
function crc(bytes: Uint8Array): number {
  let value = 0xffffffff;
  for (const byte of bytes) {
    value ^= byte;
    for (let bit = 0; bit < 8; bit++) value = (value >>> 1) ^ ((value & 1) ? 0xedb88320 : 0);
  }
  return (value ^ 0xffffffff) >>> 0;
}
function chunk(type: string, data: Uint8Array): Buffer {
  const name = Buffer.from(type, "ascii"), length = Buffer.alloc(4), checksum = Buffer.alloc(4);
  length.writeUInt32BE(data.length); checksum.writeUInt32BE(crc(Buffer.concat([name, data])));
  return Buffer.concat([length, name, data, checksum]);
}
const {width,height,rgba,maxPngBytes} = fixture;
const raw = Buffer.alloc((width * 4 + 1) * height);
for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) raw.set(rgba, y * (width * 4 + 1) + 1 + x * 4);
const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(width); ihdr.writeUInt32BE(height,4); ihdr.set([8,6,0,0,0],8);
const idat = deflateSync(raw);
const png = Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),chunk("IHDR",ihdr),chunk("IDAT",idat),chunk("IEND",Buffer.alloc(0))]);
assert(png.length < maxPngBytes);
const decoded = await sharp(png).ensureAlpha().raw().toBuffer({resolveWithObject:true});
assert.deepEqual([decoded.info.width,decoded.info.height],[width,height]);
for (let i=0;i<decoded.data.length;i+=4) assert.deepEqual([...decoded.data.subarray(i,i+4)],rgba);
console.log("[REFERENCE] zlib+Sharp 1024px exact RGBA", {pngBytes:png.length, maxPngBytes});
