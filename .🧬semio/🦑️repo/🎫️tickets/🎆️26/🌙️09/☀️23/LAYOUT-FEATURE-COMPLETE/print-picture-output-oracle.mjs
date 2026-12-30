/** 🖨️ Checks application-produced raster quality after reversing whole pages. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { unzipSync } from "fflate";
import { JSDOM } from "jsdom";
import sharp from "sharp";
import { getDocument, OPS } from "pdfjs-dist/legacy/build/pdf.mjs";

const [root, fixture] = process.argv.slice(2);
assert.ok(root && fixture, "Pass mounted export outputs and the print-resolution-budget.json fixture");
const law = JSON.parse(await readFile(fixture, "utf8"));
const dpi = law.resolution.png;
const [width, height] = law.placements.photo.source;
const expectedRed = [224, 36, 64];
const expectedBlue = [24, 80, 222];
const toolOptions = { env: { ...process.env, LC_ALL: "C" }, timeout: 45_000 };

async function member(kind, order, index) {
  const zip = unzipSync(await readFile(join(root, `print-${order}-${kind}.zip`)));
  const selected = Object.keys(zip).filter(name => basename(name).endsWith(`-page-0${index + 1}.${kind}`));
  assert.equal(selected.length, 1, `exactly one ${kind} member for page ${index + 1}`);
  return Buffer.from(zip[selected[0]]);
}

async function ink(bytes, name, input = {}) {
  const { data, info } = await sharp(bytes, input).toColourspace("srgb").removeAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([info.width, info.height, info.channels], [width, height, 3], name);
  return [[25, 26, expectedRed], [29, 26, expectedBlue]].map(([x, y, expected]) => {
    const at = (y * width + x) * 3;
    const pixel = [...data.subarray(at, at + 3)];
    assert.ok(pixel.every((value, i) => Math.abs(value - expected[i]) < 22),
      `${name} detail at (${x},${y}): ${pixel}, expected ${expected}`);
    return pixel;
  });
}

let referencePng, referenceSvgOriginal, referencePdfInk;
for (const order of ["photo-first", "badge-first"]) {
  const index = order === "photo-first" ? 0 : 1;
  const [png, svg] = await Promise.all([member("png", order, index), member("svg", order, index)]);
  const meta = await sharp(png).metadata();
  assert.equal(meta.density, dpi, "PNG advertises the same DPI at which the photo is painted");
  await ink(png, order + " PNG");
  if (referencePng) assert.deepEqual(png, referencePng, "PNG page bytes are invariant under reordering");
  referencePng = png;

  const browser = new JSDOM(svg.toString("utf8"), { contentType: "image/svg+xml" });
  try {
    const image = browser.window.document.querySelector("image");
    assert.ok(image);
    const href = image.getAttribute("href");
    assert.match(href ?? "", /^data:image\/png;base64,/u);
    const original = Buffer.from(href.split(",", 2)[1], "base64");
    if (referenceSvgOriginal) assert.deepEqual(original, referenceSvgOriginal);
    referenceSvgOriginal = original;
    await ink(original, order + " SVG embedded source");
    const page = browser.window.document.documentElement;
    for (const [axis, dimension, pixels] of [["width", law.placements.photo.shown[0], width], ["height", law.placements.photo.shown[1], height]]) {
      const measured = page.getAttribute(axis);
      assert.match(measured ?? "", /^\d+(?:\.\d+)?pt$/u);
      assert.equal(Number(measured.slice(0, -2)), dimension);
      page.setAttribute(axis, String(pixels));
    }
    const atPrintScale = new browser.window.XMLSerializer().serializeToString(page);
    await ink(Buffer.from(atPrintScale), order + " SVG");
  } finally {
    browser.window.close();
  }

  const filename = join(root, `print-${order}.pdf`);
  const task = getDocument({ data: new Uint8Array(await readFile(filename)), stopAtErrors: true });
  try {
    const pdf = await task.promise;
    assert.equal(pdf.numPages, 2);
    const page = await pdf.getPage(index + 1);
    const operations = await page.getOperatorList();
    const images = operations.fnArray.flatMap((operator, at) =>
      operator === OPS.paintImageXObject ? [operations.argsArray[at].slice(1, 3)] : []);
    assert.deepEqual(images, [[width, height]], "PDF stores the full print-size image");
    const viewport = page.getViewport({ scale: 1 });
    assert.ok(Math.abs(width * 72 / viewport.width - dpi) < 0.0001);
    assert.ok(Math.abs(height * 72 / viewport.height - dpi) < 0.0001);
  } finally {
    await task.destroy();
  }
  const rendered = execFileSync(process.env.SEMIO_PDFTOPPM ?? "pdftoppm",
    ["-f", String(index + 1), "-l", String(index + 1), "-r", String(dpi), "-singlefile", "-png", filename],
    { ...toolOptions, maxBuffer: width * height * 4 + 1_048_576 });
  const pdfInk = await ink(rendered, order + " PDF");
  if (referencePdfInk) assert.deepEqual(pdfInk, referencePdfInk);
  referencePdfInk = pdfInk;
}
console.log("Poppler, Sharp, JSDOM, and fflate verified invariant print resolution and paint in PDF, SVG, and PNG.");
