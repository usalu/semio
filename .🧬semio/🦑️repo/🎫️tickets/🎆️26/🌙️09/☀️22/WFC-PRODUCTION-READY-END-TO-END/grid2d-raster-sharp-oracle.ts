/** 🖼️ Independently checks the neutral 9×9 tile through Sharp's PNG codec. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import sharp from "sharp";
const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🖼️tile-raster.json","utf8"));
const pixels = Buffer.from(fixture.rows.flatMap((row: string) => [...row].flatMap(index => fixture.palette[Number(index)])));
assert.equal(pixels.length, fixture.width * fixture.height * 4);
assert.deepEqual(Buffer.from(fixture.pixels, "base64"), Buffer.from(fixture.rows.flatMap((row: string) => [...row].map(Number))));
const candidate = process.argv[2];
const supplied = candidate ? await readFile(candidate) : null;
const png = supplied?.subarray(0, 22).toString() === "data:image/png;base64,"
  ? Buffer.from(supplied.subarray(22).toString(), "base64")
  : supplied ?? await sharp(pixels, {raw: {width:fixture.width,height:fixture.height,channels:4}}).png().toBuffer();
const decoded = await sharp(png).ensureAlpha().raw().toBuffer({resolveWithObject:true});
assert.equal(decoded.info.width, fixture.width);
assert.equal(decoded.info.height, fixture.height);
assert.deepEqual(decoded.data, pixels);
console.log(candidate ? "Production PNG decodes to the neutral 9×9 RGBA fixture." : "Sharp PNG round-trip matches the 9×9 neutral RGBA fixture.");
