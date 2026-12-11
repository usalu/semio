/** 🖨️ Renders the browser-downloaded PDF with PDF.js and checks its page pixels. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
const require = createRequire(import.meta.url);
const canvas = require("@napi-rs/canvas");
for (const key of ["DOMMatrix", "ImageData", "Path2D"]) globalThis[key] ??= canvas[key];
const pdf = await import("pdfjs-dist/legacy/build/pdf.mjs");
pdf.GlobalWorkerOptions.workerSrc = pathToFileURL(require.resolve("pdfjs-dist/legacy/build/pdf.worker.mjs")).href;
const bytes = await readFile(process.argv[2]);
const doc = await pdf.getDocument({ data: new Uint8Array(bytes), disableFontFace: true, isEvalSupported: false, standardFontDataUrl: join(dirname(require.resolve("pdfjs-dist/package.json")), "standard_fonts") + "/" }).promise;
try {
  assert.equal(doc.numPages, 2);
  const page = await doc.getPage(1), viewport = page.getViewport({ scale: 1 });
  assert.equal(viewport.width, 400); assert.equal(viewport.height, 500);
  const surface = canvas.createCanvas(viewport.width, viewport.height), context = surface.getContext("2d");
  await page.render({ canvasContext: context, viewport }).promise;
  const pixels = context.getImageData(0, 0, viewport.width, viewport.height).data;
  let min = 255, max = 0, nonwhite = 0;
  for (let i = 0; i < pixels.length; i += 4) {
    for (let c = 0; c < 3; c++) { min = Math.min(min, pixels[i+c]); max = Math.max(max, pixels[i+c]); }
    if (pixels[i] < 240 || pixels[i+1] < 240 || pixels[i+2] < 240) nonwhite++;
  }
  assert.ok(max - min > 16 && nonwhite > 100, "PDF page renders nonuniform content");
  console.log(JSON.stringify({ pages: doc.numPages, width: viewport.width, height: viewport.height, min, max, nonwhite }));
} finally { await doc.destroy(); }
