/** 📐️ Exercises the physical SVG dimension check on valid files with identical raster dimensions. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { XMLParser } from "fast-xml-parser";
import { validateMedia } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/media-oracles.mjs";

const fixture = JSON.parse(await readFile(new URL("./pages-svg-size-fixture.json", import.meta.url), "utf8"));
const { width, height, cases } = fixture;
const parse = new XMLParser({ ignoreAttributes: false });
for (const { unit, valid } of cases) {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}${unit}" height="${height}${unit}" viewBox="0 0 ${width} ${height}"><rect width="20" height="25" fill="red"/></svg>`;
  const root = parse.parse(svg).svg;
  assert.equal(root["@_width"] === `${width}pt` && root["@_height"] === `${height}pt`, valid);
  const verdict = validateMedia("svg", Buffer.from(svg), 1, { width, height, pointUnits: true });
  if (valid) assert.equal((await verdict).valid, true);
  else await assert.rejects(verdict, /SVG page width in points/u);
}
console.log(`Verified ${cases.length} physical SVG size cases`);
