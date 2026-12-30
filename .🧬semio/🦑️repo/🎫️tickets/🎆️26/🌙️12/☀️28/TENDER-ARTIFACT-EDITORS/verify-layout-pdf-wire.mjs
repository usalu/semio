import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";
import {
  drainSegmentedMediaExport,
  segmentedDownloadSinkFactory,
  SEGMENTED_DOWNLOAD_MARKER_PREFIX,
} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📤️SegmentedDownload/🟦️.ts";
const tender = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/", import.meta.url);
const { readLayoutSnapshot } = await import(new URL("formats/pages.ts", tender));
const source = new URL("🗑️generated/",import.meta.url);
const json = new Uint8Array(await readFile(new URL("layout-en.json",source)));
async function browserDownload(name, original) {
  let at = 0;
  const operation = "9007199254740993";
  let delivered;
  await drainSegmentedMediaExport(name, "application/pdf", operation, SEGMENTED_DOWNLOAD_MARKER_PREFIX + "identity", async id => {
    assert.equal(id, BigInt(operation));
    if (at === original.length) return undefined;
    const bytes = original.slice(at, at + 4096);
    at += bytes.length;
    return bytes;
  }, {
    maximumBytes: original.length,
    sinkFactory: segmentedDownloadSinkFactory((filename, blob) => {
      assert.equal(filename, name);
      assert.equal(blob.type, "application/pdf");
      delivered = blob;
    }),
  });
  assert.ok(delivered);
  const restored = new Uint8Array(await delivered.arrayBuffer());
  assert.deepEqual(restored, original);
  return restored;
}

for (const include of [true,false]) {
  const name = include ? "layout-source-wire.pdf" : "layout-no-source-wire.pdf";
  const data = await browserDownload(name, new Uint8Array(await readFile(new URL(name,source))));
  const task = getDocument({data});
  try {
    const pdf = await task.promise;
    assert.equal(pdf.numPages,1);
    const files = await pdf.getAttachments();
    if (include) {
      const file = files["layout.layout.json"];
      assert.deepEqual(file.content,json);
      const reopened = readLayoutSnapshot(JSON.parse(new TextDecoder().decode(file.content)));
      assert.ok(reopened.document.items.some(row => row.kind === "item"));
    } else {
      assert.equal(files,null);
    }
  } finally { await task.destroy(); }
}
console.log("The browser’s segmented download preserved both PDFs. PDF.js recovered the exact editable Layout JSON and Tender reopened it.");
