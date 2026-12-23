// 🔮️ Renders the card host's PDF and SVG with pdf.js and sharp and compares them with the reference SVG of the card laws.
// Usage: node card-export-oracle.mjs <folder written by card-host-tests.sh or the engine export `cards` test>
// With the latter's cards.json it also renders export.png and reports every card's own difference.
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import path from "node:path";

const require = createRequire(import.meta.url);
const sharp = require("sharp");
const { createCanvas, Path2D, DOMMatrix, ImageData } = createRequire(require.resolve("pdfjs-dist/package.json"))("@napi-rs/canvas");
Object.assign(globalThis, { Path2D, DOMMatrix, ImageData });
const pdfjs = await import("pdfjs-dist/legacy/build/pdf.mjs");

const folder = process.argv[2];
const svg = async (name) => sharp(path.join(folder, name)).flatten({ background: "#ffffff" }).removeAlpha().raw().toBuffer({ resolveWithObject: true });

const pdf = async (name, width, height) => {
  const document = await pdfjs.getDocument({ data: new Uint8Array(await readFile(path.join(folder, name))) }).promise;
  const page = await document.getPage(1);
  const canvas = createCanvas(width, height);
  const context = canvas.getContext("2d");
  context.fillStyle = "#ffffff";
  context.fillRect(0, 0, width, height);
  await page.render({ canvasContext: context, canvas, viewport: page.getViewport({ scale: 1 }) }).promise;
  const rgba = context.getImageData(0, 0, width, height).data;
  return Buffer.from(rgba.filter((_, index) => index % 4 !== 3));
};

const reference = await svg("host-reference.svg");
const { width, height } = reference.info;
const difference = (pixels) => {
  if (pixels.length !== reference.data.length) throw new Error(`size ${pixels.length} != ${reference.data.length}`);
  return pixels.reduce((sum, value, index) => sum + Math.abs(value - reference.data[index]), 0) / pixels.length / 255;
};

const cardsFile = path.join(folder, "cards.json");
const cards = existsSync(cardsFile) ? JSON.parse(await readFile(cardsFile, "utf8")) : [];
const boxed = (pixels, [left, top, right, bottom]) => {
  let sum = 0;
  let count = 0;
  for (let y = top; y < Math.min(bottom, height); y += 1) {
    for (let index = (y * width + left) * 3; index < (y * width + Math.min(right, width)) * 3; index += 1) {
      sum += Math.abs(pixels[index] - reference.data[index]);
      count += 1;
    }
  }
  return sum / count / 255;
};

const renders = [
  ["host.svg", (await svg("host.svg")).data],
  ["host-outlined.svg", (await svg("host-outlined.svg")).data],
  ["host.pdf", await pdf("host.pdf", width, height)],
];
if (existsSync(path.join(folder, "export.png"))) renders.push(["export.png", (await svg("export.png")).data]);

let failed = false;
for (const [name, pixels] of renders) {
  const value = difference(pixels);
  console.log(`${name}: mean difference ${value.toFixed(5)}`);
  for (const card of cards) console.log(`  ${card.id} (${card.kind}): ${boxed(pixels, card.box).toFixed(5)}`);
  failed ||= value > 0.01;
}
process.exit(failed ? 1 : 0);
