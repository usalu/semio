/** 🔮️ pdf.js reads the PDF import fixture and states the same text and paths the Rust importer is expected to keep. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { getDocument, OPS } from "pdfjs-dist/legacy/build/pdf.mjs";
import expected from "../../🧫️fixtures/🔣️expected.json" with { type: "json" };

export async function testDrawingPdfImportOracle(): Promise<number> {
  const data = new Uint8Array(readFileSync(new URL("../../🧫️fixtures/📖️paths-and-text.pdf", import.meta.url)));
  const page = await (await getDocument({ data }).promise).getPage(1);
  const nodes = expected.pdf.layers[0]!.nodes;
  const texts = (await page.getTextContent()).items.flatMap(item => ("str" in item && item.str ? [item] : []));
  const wanted = nodes.filter(node => node.kind === "text");
  assert.deepEqual(texts.map(item => item.str), wanted.map(node => (node as { content: string }).content));
  const [, height] = page.view.slice(2);
  for (const [index, item] of texts.entries()) {
    const node = wanted[index] as { x: number; y: number; size: number };
    assert.equal(item.transform[4], node.x);
    assert.equal(height! - item.transform[5] - node.size, node.y);
    assert.equal(item.height, node.size);
  }
  const painted = (await page.getOperatorList()).fnArray.filter(fn => fn === OPS.constructPath).length;
  assert.equal(painted, nodes.filter(node => node.kind === "path").length);
  return texts.length + painted;
}

if (import.meta.main) console.log(`Drawing PDF import oracle checks=${await testDrawingPdfImportOracle()}`);
