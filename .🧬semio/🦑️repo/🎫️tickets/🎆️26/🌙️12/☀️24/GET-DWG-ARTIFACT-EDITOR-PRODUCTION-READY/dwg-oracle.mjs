import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const root = new URL("./🗑️generated/dwg-oracle/node_modules/@mlightcad/libredwg-web/", import.meta.url);
const { LibreDwg, Dwg_File_Type } = await import(new URL("dist/libredwg-web.js", root));
const input = await readFile(process.argv[2]);
const reader = await LibreDwg.create(fileURLToPath(new URL("wasm/", root)));
const ptr = reader.dwg_read_data(input.buffer.slice(input.byteOffset, input.byteOffset + input.byteLength), Dwg_File_Type.DWG);
if (!ptr) throw new Error("DWG read failed");
try {
  const db = reader.convert(ptr);
  const model = db.tables.BLOCK_RECORD.entries.find((x) => x.name === "*Model_Space");
  if (!model) throw new Error("Missing model space");
  const counts = {};
  for (const entity of model.entities) counts[entity.type] = (counts[entity.type] ?? 0) + 1;
  const lines = model.entities.filter((x) => x.type === "LINE");
  const length = lines.reduce((sum, { startPoint: a, endPoint: b }) => sum + Math.hypot(b.x - a.x, b.y - a.y, b.z - a.z), 0);
  const sample = lines.find((x) => x.handle === "1F35");
  const result = { sha256: createHash("sha256").update(input).digest("hex"), signature: input.subarray(0, 6).toString(), modelEntityCount: model.entities.length, modelEntityTypes: Object.fromEntries(Object.entries(counts).sort()), lineLengthSum: length, sampleLine: sample && { handle: sample.handle, start: sample.startPoint, end: sample.endPoint } };
  if (result.sha256 === "52d14a7bdb946099d3cf16fd276d19bd8924348fd02b2ddd0003cd4f6b34cce7") {
    assert.equal(result.signature, "AC1024");
    assert.equal(result.modelEntityCount, 48);
    assert.deepEqual(result.modelEntityTypes, { DIMENSION: 14, INSERT: 12, LINE: 22 });
    assert.ok(Math.abs(result.lineLengthSum - 7044) < 1e-8);
    assert.ok(sample && Math.abs(sample.startPoint.y - sample.endPoint.y - 600) < 1e-8);
  }
  if (result.sha256 === "e72d5e86d5d36d64b08822fb25a46079f592fd895a6157b1b8d9b07775e06108") {
    assert.equal(result.signature, "AC1018");
    assert.equal(result.modelEntityCount, 66);
    assert.equal(result.modelEntityTypes.LINE, 8);
    assert.ok(Math.abs(result.lineLengthSum - 4451.930155487123) < 1e-8);
  }
  console.log(JSON.stringify(result, null, 2));
} finally {
  reader.dwg_free(ptr);
}
