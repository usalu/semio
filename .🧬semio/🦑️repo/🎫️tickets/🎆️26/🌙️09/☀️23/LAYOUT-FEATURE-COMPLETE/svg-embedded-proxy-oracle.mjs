import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {XMLParser, XMLValidator} from "fast-xml-parser";
import sharp from "sharp";

const [fixturePath, exportPath] = process.argv.slice(2);
const {svgEmbeddedImages: fixture} = JSON.parse(await readFile(fixturePath, "utf8"));
const uri = fixture.goodData;
const graphic = exportPath ? await readFile(exportPath, "utf8")
  : `<svg xmlns="http://www.w3.org/2000/svg" width="120pt" height="80pt" viewBox="0 0 120 80"><rect width="100%" height="100%" fill="white"/><image x="1" y="1" width="14" height="14" href="${uri}"/></svg>`;

assert.equal(XMLValidator.validate(graphic), true);
const {svg} = new XMLParser({ignoreAttributes: false}).parse(graphic);
const images = Array.isArray(svg.image) ? svg.image : [svg.image];
assert.deepEqual(images.map(image => image["@_href"]), [uri]);
const {data, info} = await sharp(Buffer.from(graphic), {density: 72}).ensureAlpha().raw().toBuffer({resolveWithObject: true});
assert.deepEqual([...data.subarray((8 * info.width + 8) * 4, (8 * info.width + 8) * 4 + 4)], fixture.ink);
