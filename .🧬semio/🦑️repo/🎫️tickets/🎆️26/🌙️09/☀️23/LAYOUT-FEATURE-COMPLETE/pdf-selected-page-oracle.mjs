import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createCanvas, DOMMatrix, ImageData, Path2D } from "@napi-rs/canvas";

Object.assign(globalThis, { DOMMatrix, ImageData, Path2D });
const { getDocument, OPS } = await import("pdfjs-dist/legacy/build/pdf.mjs");
const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
const { pages, forms, sample } = fixture;
const range = [...new Set(fixture.selection.split(",").map(Number))].sort((a, b) => a - b);
assert.deepEqual(range, pages.map(page => page.documentPage));
const owners = forms.map(form => pages.find(page => form.source >= page.firstItem && form.source - page.firstItem < page.items));
const stream = (dict, data) => `<< ${dict} /Length ${data.length} >>\nstream\n${data}\nendstream`;
const formId = 3 + pages.length * 2;
const form = stream("/Type /XObject /Subtype /Form /BBox [0 0 10 10] /Resources << >> /Group << /S /Transparency /I true /K false >>", "1 0 0 rg 0 0 10 10 re f");
const objects = [
  "<< /Type /Catalog /Pages 2 0 R >>",
  `<< /Type /Pages /Kids [${pages.map((_, i) => `${3 + 2 * i} 0 R`).join(" ")}] /Count ${pages.length} >>`,
  ...pages.flatMap((page, i) => {
    const content = owners.includes(page) ? `q 1 0 0 1 0 ${page.height - 10} cm /Artwork Do Q` : "";
    const xobjects = content ? `/XObject << /Artwork ${formId} 0 R >>` : "";
    return [
      `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${page.width} ${page.height}] /Resources << ${xobjects} >> /Contents ${4 + 2 * i} 0 R >>`,
      stream("", content),
    ];
  }),
  form,
];
let pdf = "%PDF-1.7\n";
const offsets = objects.map((object, i) => {
  const offset = pdf.length;
  pdf += `${i + 1} 0 obj\n${object}\nendobj\n`;
  return `${String(offset).padStart(10, "0")} 00000 n \n`;
});
const xref = pdf.length;
pdf += `xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${offsets.join("")}trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`;
const document = await getDocument({ data: new TextEncoder().encode(pdf), stopAtErrors: true }).promise;
try {
  assert.equal(document.numPages, range.length);
  for (const [i, expected] of pages.entries()) {
    const page = await document.getPage(i + 1);
    assert.deepEqual(page.view, [0, 0, expected.width, expected.height]);
    const operators = await page.getOperatorList();
    const hasForm = operators.fnArray.includes(OPS.paintFormXObjectBegin) || operators.fnArray.includes(OPS.beginGroup);
    assert.equal(hasForm, owners.includes(expected));
    const canvas = createCanvas(expected.width, expected.height);
    const context = canvas.getContext("2d");
    await page.render({ canvasContext: context, viewport: page.getViewport({ scale: 1 }) }).promise;
    assert.ok(sample.every(value => value < expected.margin));
    assert.deepEqual([...context.getImageData(...sample, 1, 1).data], hasForm ? fixture.withForm : fixture.withoutForm);
  }
  assert.deepEqual(owners.map(page => page.documentPage), fixture.cases.filter(case_ => case_.section === "FormBegin").map(case_ => case_.documentPage));
  console.log("PDF.js checked both physical page boxes and found the transparency group on document page 4, including painted artwork inside its margin.");
} finally {
  await document.destroy();
}
