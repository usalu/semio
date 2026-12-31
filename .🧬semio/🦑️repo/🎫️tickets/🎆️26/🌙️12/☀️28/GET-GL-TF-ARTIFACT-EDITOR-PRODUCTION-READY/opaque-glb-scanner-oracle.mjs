import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import assert from "node:assert/strict";
const require = createRequire("/Users/ueli/Documents/semio/package.json");
const validator = require("gltf-validator");
const fixture = JSON.parse(await readFile("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/📦️package/🪟️glb-layout/root-layout-fixture.json", "utf8"));
function scan(bytes) {
  const b = Buffer.from(bytes);
  if (b.length < 12) throw new Error("HeaderTruncated");
  if (b.toString("ascii", 0, 4) !== "glTF") throw new Error("BadMagic");
  if (b.readUInt32LE(4) !== 2) throw new Error("UnsupportedVersion");
  if (b.readUInt32LE(8) !== b.length) throw new Error("LengthMismatch");
  let at = 12, json, bin, opaqueCount = 0;
  while (at < b.length) {
    if (b.length - at < 8) throw new Error("ChunkHeaderTruncated");
    const len = b.readUInt32LE(at), kind = b.toString("latin1", at + 4, at + 8), start = at + 8;
    if (len % 4) throw new Error("UnalignedChunk");
    if (!json && kind !== "JSON") throw new Error("JsonNotFirst");
    if (len > b.length - start) throw new Error("ChunkOverrun");
    if (kind === "JSON") { if (json) throw new Error("DuplicateJson"); json = [start, start + len]; }
    else if (kind === "BIN\0") { if (bin) throw new Error("DuplicateBin"); if (!json || json[1] !== at) throw new Error("BinNotSecond"); bin = [start, start + len]; }
    else opaqueCount++;
    at = start + len;
  }
  if (!json) throw new Error("MissingJson");
  return { json, bin: bin ?? null, opaqueCount };
}
for (const row of fixture.cases) {
  if (row.error) assert.throws(() => scan(row.bytes), { message: row.error });
  else {
    assert.deepEqual(scan(row.bytes), { json: row.json, bin: row.bin, opaqueCount: row.opaqueCount });
    const report = await validator.validateBytes(new Uint8Array(row.bytes), { uri: "scene.glb" });
    assert.equal(report.issues.numErrors, 0, JSON.stringify({name: row.name, issues: report.issues}));
  }
}
console.log(`Independent scanner matched ${fixture.cases.length} cases; Khronos validator accepted all valid fixtures.`);
