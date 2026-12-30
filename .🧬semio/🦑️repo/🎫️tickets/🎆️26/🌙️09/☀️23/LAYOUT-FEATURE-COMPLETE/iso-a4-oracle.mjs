import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {XMLParser} from "fast-xml-parser";
import {getDocument} from "pdfjs-dist/legacy/build/pdf.mjs";

const [fixturePath, directory] = process.argv.slice(2);
const {formats} = JSON.parse(await readFile(fixturePath, "utf8"));
const {millimetres} = formats.find(({id}) => id === "a4");
const expected = [0, 0, ...millimetres.map(side => side / 25.4 * 72)];

function compare(actual, reference) {
  assert.equal(actual.length, reference.length);
  for (const [axis, points] of actual.entries()) {
    assert.ok(Math.abs(points - reference[axis]) < 1e-10, `point coordinate ${points} expected ${reference[axis]}`);
  }
}

const data = new Uint8Array(await readFile(join(directory, "iso-a4.pdf")));
const document = await getDocument({data}).promise;
try {
  assert.equal(document.numPages, 1);
  compare((await document.getPage(1)).view, expected);
} finally {
  await document.destroy();
}

const {svg} = new XMLParser({ignoreAttributes: false}).parse(await readFile(join(directory, "iso-a4.svg"), "utf8"));
const dimensions = [svg["@_width"], svg["@_height"]];
assert.ok(dimensions.every(side => side.endsWith("pt")));
compare(dimensions.map(side => Number(side.slice(0, -2))), expected.slice(2));
compare(svg["@_viewBox"].split(/\s+/).map(Number), expected);
