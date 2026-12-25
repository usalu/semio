// 🔮️ Reads the multi-page downloads of the engine export `pages` tests with fflate, sharp, node:zlib and pdf.js.
// Usage: SEMIO_EXPORT_PAGES=<folder> set for the `pages` test run, then: node export-pages-oracle.mjs <folder>
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import path from "node:path";
import { inflateSync } from "node:zlib";

const require = createRequire(import.meta.url);
const sharp = require("sharp");
const { unzipSync, strFromU8 } = require("fflate");
const pdfjs = await import("pdfjs-dist/legacy/build/pdf.mjs");

const folder = process.argv[2];
const file = async (name) => new Uint8Array(await readFile(path.join(folder, name)));
const law = JSON.parse(await readFile(path.join(folder, "law.json"), "utf8"));
const chosen = (entry) => entry.names.map((name) => law.pages[Number(name.slice(-2)) - 1]);

for (const [index, entry] of law.cases.entries()) {
  const pages = chosen(entry);
  for (const extension of ["png", "svg"]) {
    const files = unzipSync(await file(`case-${index}-${extension}.zip`));
    assert.deepEqual(Object.keys(files), entry.names.map((name) => `${name}.${extension}`));
    for (const [at, [name, body]] of Object.entries(files).entries()) {
      const source = extension === "png" ? body : Buffer.from(strFromU8(body));
      const { data, info } = await sharp(source).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
      const scale = extension === "png" ? entry.scale : 1;
      assert.deepEqual([info.width, info.height], [pages[at].width * scale, pages[at].height * scale], name);
      assert.deepEqual([...data.subarray(0, 3)], pages[at].fill.slice(0, 3).map((channel) => channel * 255), name);
    }
  }
  const document = await pdfjs.getDocument({ data: await file(`case-${index}.pdf`) }).promise;
  assert.equal(document.numPages, pages.length);
  for (const [at, page] of pages.entries()) {
    const { width, height } = (await document.getPage(at + 1)).getViewport({ scale: 1 });
    assert.deepEqual([width, height], [page.width, page.height]);
  }
}
assert.equal((await pdfjs.getDocument({ data: await file("picture.pdf") }).promise).numPages, 1);
for (const print of law.print) {
  const png = Buffer.from(await file(`${print.name}.png`));
  const [width, height] = print.pixels;
  const data = [];
  for (let at = 8; at < png.length; at += 12 + png.readUInt32BE(at)) {
    if (png.toString("latin1", at + 4, at + 8) === "IDAT") data.push(png.subarray(at + 8, at + 8 + png.readUInt32BE(at)));
  }
  const raw = inflateSync(Buffer.concat(data));
  assert.equal(raw.length, height * (width * 4 + 1), print.name);
  const image = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([image.info.width, image.info.height], print.pixels, print.name);
  assert.deepEqual([...image.data.subarray(0, 4)], [255, 0, 0, 255], print.name);
  assert.deepEqual([...image.data.subarray(image.data.length - 4)], [255, 255, 255, 255], print.name);
}
console.log("export pages oracle: ok");
