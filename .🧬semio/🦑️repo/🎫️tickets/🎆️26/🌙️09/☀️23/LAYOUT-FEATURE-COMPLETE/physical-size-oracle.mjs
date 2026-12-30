import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {XMLParser} from "fast-xml-parser";
import {getDocument} from "pdfjs-dist/legacy/build/pdf.mjs";
import sharp from "sharp";
import {unzipSync} from "fflate";

const folder = process.argv[2];
const {physicalSize, cases, print} = JSON.parse(await readFile(join(folder, "law.json"), "utf8"));

async function checkPng(input, [width, height], dpi) {
  const reference = await sharp({create: {width: 1, height: 1, channels: 4, background: "white"}})
    .withMetadata({density: dpi}).png().toBuffer();
  const [expected, actual] = await Promise.all([sharp(reference).metadata(), sharp(input).metadata()]);
  assert.deepEqual([actual.width, actual.height, actual.density], [width, height, expected.density]);
}

function checkSvg(source, [width, height]) {
  const {svg} = new XMLParser({ignoreAttributes: false}).parse(source);
  assert.equal(svg["@_width"], `${width}pt`);
  assert.equal(svg["@_height"], `${height}pt`);
  assert.deepEqual(svg["@_viewBox"].split(/\s+/).map(Number), [0, 0, width, height]);
}

async function checkPdf(path, points) {
  const bytes = new Uint8Array(await readFile(path));
  const pdf = await getDocument({data: bytes}).promise;
  try {
    assert.equal(pdf.numPages, points.length);
    for (const [index, [width, height]] of points.entries()) {
      const page = await pdf.getPage(index + 1);
      assert.deepEqual(page.view, [0, 0, width, height]);
    }
  } finally {
    await pdf.destroy();
  }
}

async function readArchive(path, names) {
  const files = unzipSync(await readFile(path));
  assert.deepEqual(Object.keys(files), names);
  return Object.values(files);
}

if (process.argv.includes("--print")) {
  for (const {name, pixels, dpi} of print) {
    await checkPng(join(folder, `${name}.png`), pixels, dpi);
    console.log(`${name}: ${pixels.join(" × ")} at ${dpi} dpi`);
  }
} else if (process.argv.includes("--multipage")) {
  for (const [index, scenario] of cases.entries()) {
    await checkPdf(join(folder, `case-${index}.pdf`), scenario.points);
    const png = await readArchive(join(folder, `case-${index}-png.zip`), scenario.names.map(name => `${name}.png`));
    const svg = await readArchive(join(folder, `case-${index}-svg.zip`), scenario.names.map(name => `${name}.svg`));
    for (const [page, points] of scenario.points.entries()) {
      await checkPng(png[page], scenario.sizes[page], scenario.dpi);
      checkSvg(Buffer.from(svg[page]).toString("utf8"), points);
    }
  }
} else {
  await checkPng(join(folder, "physical-size.png"), physicalSize.pixels, physicalSize.dpi);
  checkSvg(await readFile(join(folder, "physical-size.svg"), "utf8"), physicalSize.points);
  await checkPdf(join(folder, "physical-size.pdf"), [physicalSize.points]);
}
