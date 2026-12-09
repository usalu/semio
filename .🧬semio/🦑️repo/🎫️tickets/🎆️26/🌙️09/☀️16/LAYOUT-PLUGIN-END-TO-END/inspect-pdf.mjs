import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const canvas = require("@napi-rs/canvas");
for (const key of ["DOMMatrix", "ImageData", "Path2D"]) globalThis[key] ??= canvas[key];
const pdf = await import("pdfjs-dist/legacy/build/pdf.mjs");
const doc = await pdf.getDocument({ data: new Uint8Array(readFileSync(process.argv[2])), disableFontFace: true, isEvalSupported: false }).promise;
for (let i = 1; i <= doc.numPages; i++) console.log(JSON.stringify({ page: i, items: (await (await doc.getPage(i)).getTextContent()).items.map(x => x.str) }));
await doc.destroy();
