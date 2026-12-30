import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { validateMedia } from "./media-oracles.mjs";

const print = JSON.parse(readFileSync(new URL("./preview-pdf-crop.json", import.meta.url), "utf8"));
const expected = { width: 436, height: 536, text: print.firstPageText, print };

function referencePdf({ marks = print.marks, trimBox = print.trimBox } = {}) {
  const lines = marks.map(({ from, to }) => `${from.join(" ")} m ${to.join(" ")} l`).join("\n");
  const stream = `BT /F1 14 Tf 50 250 Td (${print.firstPageText}) Tj ET\n0 G .25 w\n${lines}\nS\n`;
  const objects = [
    "<< /Type /Catalog /Pages 2 0 R >>",
    "<< /Type /Pages /Count 1 /Kids [3 0 R] >>",
    `<< /Type /Page /Parent 2 0 R /MediaBox [${print.mediaBox.join(" ")}] /TrimBox [${trimBox.join(" ")}] /BleedBox [${print.bleedBox.join(" ")}] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>`,
    `<< /Length ${stream.length} >>\nstream\n${stream}endstream`,
    "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
  ];
  let contents = "%PDF-1.4\n";
  const offsets = objects.map((body, index) => {
    const offset = contents.length;
    contents += `${index + 1} 0 obj\n${body}\nendobj\n`;
    return String(offset).padStart(10, "0") + " 00000 n \n";
  });
  const xref = contents.length;
  contents += `xref\n0 6\n0000000000 65535 f \n${offsets.join("")}trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`;
  return Buffer.from(contents, "ascii");
}

test("PDF.js renders eight detached crop marks around the first-page trim", async () => {
  const pdf = await validateMedia("pdf", referencePdf(), print.pageCount, expected);
  assert.deepEqual(pdf.print, { mediaBox: print.mediaBox, trimBox: print.trimBox, bleedBox: print.bleedBox, cropMarks: 8 });
  await assert.rejects(validateMedia("pdf", referencePdf({ marks: print.marks.slice(1) }), print.pageCount, expected), /paints the crop mark/u);
  await assert.rejects(validateMedia("pdf", referencePdf({ trimBox: print.mediaBox }), print.pageCount, expected), /PDF TrimBox in points/u);

  const [first, ...others] = print.marks;
  const touching = { ...first, to: [18, 18] };
  await assert.rejects(validateMedia("pdf", referencePdf({ marks: [touching, ...others] }), print.pageCount, expected), /clear gap/u);
});
