import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { SaxesParser } from "saxes";
import sharp from "sharp";

const path = process.argv[2];
if (!path) throw new Error("Pass the SVG emitted by the medium-raster writer test");
const svg = await readFile(path);
let href;
let images = 0;
const parser = new SaxesParser({ xmlns: true });
parser.on("opentag", tag => {
 if (tag.local !== "image") return;
 images++;
 const attribute = Object.values(tag.attributes).find(a => a.local === "href" && (a.uri === "" || a.uri === "http://www.w3.org/1999/xlink"));
 assert.ok(attribute);
 href = attribute.value;
});
parser.write(svg.toString("utf8")).close();
assert.equal(images, 1);
assert.ok(href.startsWith("data:image/png;base64,"));
const encoded = href.slice("data:image/png;base64,".length);
const png = Buffer.from(encoded, "base64");
assert.equal(png.toString("base64"), encoded);
const expected = Buffer.alloc(384 * 384 * 4);
for (let y = 0; y < 384; y++) for (let x = 0; x < 384; x++) {
 const at = (y * 384 + x) * 4;
 expected[at] = x & 255; expected[at + 1] = y & 255; expected[at + 2] = (x ^ y) & 255; expected[at + 3] = 255;
}
const decoded = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
assert.deepEqual([decoded.info.width, decoded.info.height, decoded.info.channels], [384, 384, 4]);
assert.deepEqual(decoded.data, expected);
const rendered = await sharp(svg).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
assert.deepEqual([rendered.info.width, rendered.info.height, rendered.info.channels], [384, 384, 4]);
assert.deepEqual(rendered.data, expected);
console.log("saxes XML and sharp PNG/SVG rendering match all 384×384 fixture pixels");
