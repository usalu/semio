import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { validateSparsePageExports } from "./media-oracles.mjs";

const require = createRequire(import.meta.url);
const sharp = require("sharp");
const { zipSync } = require("fflate");
const fixture = JSON.parse(readFileSync(new URL("./page-arrangement.json", import.meta.url), "utf8"));
const expected = {
  ...fixture.sparseExports,
  pageTexts: fixture.sparseExports.pages.map(index => fixture.pdfPageText[index - 1]),
};
const rectangles = [
  [[160, 224, 8, 12], [173, 226, 11, 10], [194, 231, 15, 5]],
  [[160, 224, 15, 5], [181, 230, 15, 5], [213, 221, 12, 14]],
];

function referencePdf(stories = expected.pageTexts) {
  const { width, height } = expected.trim;
  const page = contents => `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${width} ${height}] /Resources << /Font << /F1 7 0 R >> >> /Contents ${contents} 0 R >>`;
  const stream = (story, marks) => {
    const body = `BT /F1 12 Tf 12 460 Td (${story}) Tj ET\n0 g\n` +
      marks.map(([x, y, w, h]) => `${x} ${height - y - h} ${w} ${h} re f\n`).join("");
    return `<< /Length ${body.length} >>\nstream\n${body}endstream`;
  };
  const objects = [
    "<< /Type /Catalog /Pages 2 0 R >>",
    "<< /Type /Pages /Count 2 /Kids [3 0 R 5 0 R] >>",
    page(4), stream(stories[0], rectangles[0]), page(6), stream(stories[1], rectangles[1]),
    "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
  ];
  let contents = "%PDF-1.4\n";
  const offsets = objects.map((body, index) => {
    const offset = contents.length;
    contents += `${index + 1} 0 obj\n${body}\nendobj\n`;
    return String(offset).padStart(10, "0") + " 00000 n \n";
  });
  const xref = contents.length;
  return Buffer.from(contents + `xref\n0 8\n0000000000 65535 f \n${offsets.join("")}trailer\n<< /Size 8 /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`, "ascii");
}

test("sparse exports require ordered glyphs and physical metadata in every file", async () => {
  const { width, height } = expected.trim;
  const svg = rectangles.map(marks => Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}pt" height="${height}pt" viewBox="0 0 ${width} ${height}">
    ${marks.map(([x, y, w, h]) => `<rect x="${x}" y="${y}" width="${w}" height="${h}"/>`).join("")}</svg>`));
  const raster = (source, dpi) => {
    const image = sharp(source).resize(expected.png.width, expected.png.height, { fit: "fill" });
    return (dpi ? image.withMetadata({ density: dpi }) : image).png().toBuffer();
  };
  const png = await Promise.all(svg.map(source => raster(source, expected.png.dpi)));
  const archive = (format, bytes, order = [0, 1]) => zipSync(Object.fromEntries(order.map(index =>
    [`${expected.entryStems[index]}.${format}`, bytes[index]],
  )));
  const downloads = { pdf: referencePdf(), svg: archive("svg", svg), png: archive("png", png) };
  const result = await validateSparsePageExports(downloads, expected);
  assert.deepEqual(result.pages, [1, 3]);
  assert.deepEqual(result.pageTexts, ["Hello layout", "Copy ink"]);
  for (const [index, row] of result.files.png.entries()) assert.ok(row.agreement[index] >= expected.minimumAgreement);

  await assert.rejects(validateSparsePageExports({ ...downloads, pdf: referencePdf([...expected.pageTexts].reverse()) }, expected), /Sparse PDF story/u);
  await assert.rejects(validateSparsePageExports({ ...downloads, svg: archive("svg", svg, [1, 0]) }, expected), /ZIP entries follow/u);
  await assert.rejects(validateSparsePageExports({ ...downloads, png: archive("png", [...png].reverse()) }, expected), /glyphs match/u);
  await assert.rejects(validateSparsePageExports({ ...downloads, png: archive("png", [png[0], await raster(svg[1])]) }, expected), /PNG page size and resolution/u);
});
