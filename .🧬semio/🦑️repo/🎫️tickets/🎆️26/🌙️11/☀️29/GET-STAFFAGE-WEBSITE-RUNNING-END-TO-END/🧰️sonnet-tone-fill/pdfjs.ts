/** [DEBUG] Renders the aligned PDFs (screen and explicit dots) with pdf.js on a napi canvas at 20 px/mm and prints the 1 mm block differences. */
import { createCanvas } from "@napi-rs/canvas";
import * as pdfjs from "pdfjs-dist/legacy/build/pdf.mjs";
import { readFileSync } from "node:fs";
const d = process.env.DUMP!;
const render = async (name: string) => {
  const doc = await pdfjs.getDocument({ data: new Uint8Array(readFileSync(`${d}/${name}.pdf`)), useSystemFonts: false, isEvalSupported: false }).promise;
  const page = await doc.getPage(1);
  const scale = 20 * 25.4 / 72;
  const viewport = page.getViewport({ scale });
  const canvas = createCanvas(Math.round(viewport.width), Math.round(viewport.height));
  const context = canvas.getContext("2d");
  context.fillStyle = "#fff"; context.fillRect(0, 0, canvas.width, canvas.height);
  await page.render({ canvasContext: context as never, viewport, canvas: canvas as never }).promise;
  return { width: canvas.width, height: canvas.height, data: context.getImageData(0, 0, canvas.width, canvas.height).data };
};
const [a, b] = [await render("a-screen"), await render("a-dots")];
let worst = 0, total = 0;
const grey = (i: { data: Uint8ClampedArray; width: number }, x: number, y: number) => (i.data[(y * i.width + x) * 4]! + i.data[(y * i.width + x) * 4 + 1]! + i.data[(y * i.width + x) * 4 + 2]!) / 765;
for (let y0 = 0; y0 + 20 <= a.height; y0 += 20) for (let x0 = 0; x0 + 20 <= a.width; x0 += 20) { let s = 0; for (let y = y0; y < y0 + 20; y++) for (let x = x0; x < x0 + 20; x++) s += grey(a, x, y) - grey(b, x, y); total += s; worst = Math.max(worst, Math.abs(s / 400)); }
console.log(JSON.stringify({ w: a.width, h: a.height, worstBlockGrey: worst, meanGrey: Math.abs(total / (a.width * a.height)) }));
