/** 📐️ Validates fractional A4 dimensions in the browser's physical export readers. */
import assert from "node:assert/strict";
import { PDFDocument } from "@napi-rs/canvas";
import { validateMedia } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/media-oracles.mjs";
import journey from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/browser-journey.json" with { type: "json" };
import { pdfPageWitness } from "./layout-pdf-page-witness.mjs";

const [width, height] = journey.blankTrimMillimetres.map(value => value * 72 / 25.4);
const expected = { width, height, pointTolerance: 0.000001 };
const svg = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width.toFixed(7)}pt" height="${height.toFixed(7)}pt"><rect width="40" height="40" fill="#334d3d"/></svg>`);
await validateMedia("svg", svg, 1, { ...expected, pointUnits: true });
await assert.rejects(validateMedia("svg", svg, 1, { width: 595, height: 842, pointUnits: true }));

const bytes = pdfPageWitness(`/MediaBox [0 0 ${width} ${height}]`,
  `0.2 0.3019607843 0.2392156863 rg 0 ${height - 40} 40 40 re f\n`);
await validateMedia("pdf", bytes, 1, {
  ...expected, text: "", sample: { x: 20, y: 20, rgb: [51, 77, 61], tolerance: 2 },
});
const document = new PDFDocument();
const page = document.beginPage(width, height);
page.fillStyle = "#334d3d";
page.fillRect(0, 0, 40, 40);
document.endPage();
const rounded = Buffer.from(document.close());
await assert.rejects(validateMedia("pdf", rounded, 1, { ...expected, text: "" }), /PDF page width/u);
console.log("The SVG and PDF readers accept exact A4 point dimensions and reject the rounded dimensions.");
