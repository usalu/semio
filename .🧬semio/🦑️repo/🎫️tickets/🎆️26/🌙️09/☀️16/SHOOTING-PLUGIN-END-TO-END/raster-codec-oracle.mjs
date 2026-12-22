
import assert from "node:assert/strict";
import sharp from "sharp";
const cases = [
 { mime: "png", width: 2, height: 2, sample: [20,80,40,120,190,20,110,255,90,120,20,220,10,10,210,60] },
 { mime: "jpeg", width: 8, height: 8, sample: [96,96,96,255] },
];
const fixtures = [];
for (const row of cases) {
 const pixels = row.mime === "png" ? Uint8Array.from(row.sample) : Uint8Array.from(Array.from({length: 64}, () => [96,96,96]).flat());
 const source = sharp(pixels, {raw: {width: row.width, height: row.height, channels: row.mime === "png" ? 4 : 3}});
 const encoded = await (row.mime === "png" ? source.png() : source.jpeg({quality: 95, chromaSubsampling: "4:4:4"})).toBuffer();
 const decoded = await sharp(encoded).ensureAlpha().raw().toBuffer({resolveWithObject: true});
 assert.equal(decoded.info.width, row.width);
 assert.equal(decoded.info.height, row.height);
 assert.deepEqual([...decoded.data], row.mime === "png" ? row.sample : Array.from({length: 64}, () => row.sample).flat());
 fixtures.push({...row, uri: "data:image/" + row.mime + ";base64," + encoded.toString("base64")});
}
process.stdout.write(JSON.stringify(fixtures, null, 2) + "\n");