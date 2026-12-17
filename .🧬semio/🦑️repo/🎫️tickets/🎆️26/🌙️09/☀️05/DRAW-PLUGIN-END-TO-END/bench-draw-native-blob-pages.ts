/** 🧪️ Produces the same full raster-sized page chain for both native folder readers. */
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { blake3 } from "@noble/hashes/blake3.js";

const directory = join(import.meta.dir, "🗑️generated", "native-snapshot-scope", "large-raster");
const raster = { width: 1600, height: 1600, channels: 4 };
const bytes = raster.width * raster.height * raster.channels;
const payload = 65480;
const count = Math.ceil(bytes / payload);
await mkdir(directory, { recursive: true });
const identities = new Array<string>(count);
let next = Buffer.alloc(32);
for (let index = count - 1; index >= 0; index--) {
    const size = Math.min(payload, bytes - index * payload);
    const page = Buffer.alloc(56 + size);
    page.write("SPB1");
    page.writeUInt32BE(index, 4);
    page.writeUInt32BE(count, 8);
    page.writeBigUInt64BE(BigInt(bytes), 12);
    page.writeUInt32BE(size, 20);
    next.copy(page, 24);
    for (let at = 0; at < size; at++) page[56 + at] = (at + 17 * index) & 255;
    next = Buffer.from(blake3(page));
    identities[index] = next.toString("hex");
    await Bun.write(join(directory, index + ".spb"), page);
}
assert.equal(count, 157);
assert.equal(new Set(identities).size, count);
await Bun.write(join(directory, "index.json"), JSON.stringify({ ...raster, bytes, count, identities }));
