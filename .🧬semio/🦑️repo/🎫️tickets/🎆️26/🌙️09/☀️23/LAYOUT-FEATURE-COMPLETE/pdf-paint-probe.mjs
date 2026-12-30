import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { PDFDocument } from "@napi-rs/canvas";
import { validateMedia } from "../../☀️16/LAYOUT-PLUGIN-END-TO-END/media-oracles.mjs";

const fixture = JSON.parse(await readFile(new URL("./pdf-paint.json", import.meta.url), "utf8"));
const pdf = new PDFDocument();
const ctx = pdf.beginPage(fixture.width, fixture.height);
ctx.fillStyle = fixture.color;
ctx.fillRect(...fixture.rect);
pdf.endPage();
const bytes = Buffer.from(pdf.close());
const expected = { width: fixture.width, height: fixture.height, text: "" };
await validateMedia("pdf", bytes, 1, { ...expected, sample: fixture.inside });
await assert.rejects(validateMedia("pdf", bytes, 1, { ...expected, sample: fixture.outside }), /PDF paints the authored frame/);
console.log("PDF.js agreed with the Skia paint fixture and rejected the unpainted sample");
