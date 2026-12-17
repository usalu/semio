/** 🧪️ Independently checks the neutral row with Sharp's PNG round trip. */
import assert from "node:assert/strict";
import sharp from "sharp";

const law = await Bun.file(new URL("./png-rgba-row-fixture.json", import.meta.url)).json();
const bytes = Buffer.from(Array.from({ length: law.width * law.height * law.channels }, (_, index) => index % 256));
const encoded = await sharp(bytes, { raw: { width: law.width, height: law.height, channels: law.channels } }).png({ compressionLevel: 0 }).toBuffer();
const decoded = await sharp(encoded).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
assert.equal(decoded.info.width, law.width); assert.equal(decoded.info.height, law.height); assert.deepEqual(decoded.data, bytes);
console.log(`Sharp PNG oracle: ${law.expectedPixels} RGBA pixels match`);
