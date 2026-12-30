// 🔎️ pdf.js renders page 1 of a PDF on its own Node canvas and prints which 6 point cells of the content area (top edge 150..770) hold ink, as one string of 0 and 1.
// usage: node dense-reference.mjs <pdf> <png>   (from the repository root, where pdfjs-dist resolves)
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const require = createRequire(join(process.cwd(), "package.json"));
const { getDocument } = await import(pathToFileURL(require.resolve("pdfjs-dist/legacy/build/pdf.mjs")).href);
const document = await getDocument({ data: new Uint8Array(readFileSync(process.argv[2])), standardFontDataUrl: join(require.resolve("pdfjs-dist/package.json"), "..", "standard_fonts") + "/", verbosity: 0 }).promise;
const page = await document.getPage(1);
const viewport = page.getViewport({ scale: 1 });
const { canvas, context } = document.canvasFactory.create(Math.ceil(viewport.width), Math.ceil(viewport.height));
context.fillStyle = "#fff";
context.fillRect(0, 0, canvas.width, canvas.height);
await page.render({ canvas, canvasContext: context, viewport, annotationMode: 1 }).promise;
writeFileSync(process.argv[3], canvas.toBuffer("image/png"));
const { data, width } = context.getImageData(0, 0, canvas.width, canvas.height);
let cells = "";
for (let top = 150; top < 768; top += 6) for (let left = 36; left < 576; left += 6) {
  let ink = 0;
  for (let y = top; y < top + 6 && !ink; y++) for (let x = left; x < left + 6; x++) {
    const at = (y * width + x) * 4;
    if (data[at] < 235 || data[at + 1] < 235 || data[at + 2] < 235) { ink = 1; break; }
  }
  cells += ink;
}
console.log(cells);
