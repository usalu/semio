/** 📑️ Checks single-page cooperative PDF production against the existing independent PDF.js fixture. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost";
const { iconPdfPage, iconPdfPageCooperatively, writeIconPdf, writeIconPdfCooperatively } = await import(resolve(root, "📤️export/📕️pdf/🟦️.ts"));
const ownRequire = createRequire(resolve(root, "🧪️tests/📕️pdf/🟦️.ts"));
const { getDocument, OPS } = await import(ownRequire.resolve("pdfjs-dist/legacy/build/pdf.mjs"));
const { alpha, pages } = ownRequire("../🧫️fixtures/📕️pdf/🔣️.json");
for (const fixture of [...pages, alpha]) {
  const controller = new AbortController();
  let yields = 0;
  const control = { signal: controller.signal, yieldToHost: async () => { yields++; } };
  const page = await iconPdfPageCooperatively(fixture.svg, control);
  assert.deepEqual(page, iconPdfPage(fixture.svg));
  assert.ok(yields > 2);
  const bytes = await writeIconPdfCooperatively([page], control);
  assert.deepEqual(bytes, writeIconPdf([page]));
  const document = await getDocument({ data: bytes.slice(), isEvalSupported: false }).promise;
  try {
    assert.equal(document.numPages, 1);
    const decoded = await document.getPage(1);
    const operators = await decoded.getOperatorList();
    if (fixture === alpha) {
      const states = operators.fnArray.flatMap((opcode, index) => opcode === OPS.setGState ? [Object.fromEntries(operators.argsArray[index][0])] : []);
      assert.deepEqual(states.map(({ ca, CA }) => [ca, CA]), alpha.expected);
    } else {
      assert.ok(Math.abs(decoded.view[2] - fixture.millimetres[0] * 72 / 25.4) < 0.0005);
      assert.ok(Math.abs(decoded.view[3] - fixture.millimetres[1] * 72 / 25.4) < 0.0005);
    }
  } finally { await document.destroy(); }
}
const cancelled = new AbortController();
await assert.rejects(iconPdfPageCooperatively(alpha.svg, { signal: cancelled.signal, yieldToHost: async () => cancelled.abort() }), { name: "AbortError" });
console.log(`${pages.length + 1} vector pages match PDF.js and the cooperative scan cancels`);
