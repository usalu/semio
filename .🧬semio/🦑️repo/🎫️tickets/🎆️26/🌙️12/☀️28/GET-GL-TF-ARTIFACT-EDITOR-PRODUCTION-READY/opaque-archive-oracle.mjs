import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import assert from "node:assert/strict";
const require = createRequire("/Users/ueli/Documents/semio/package.json");
const validator = require("gltf-validator"), { unzipSync } = require("fflate");
const fixture = JSON.parse(await readFile("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎞️retained-import/archive-opaque-fixture.json", "utf8"));
for (const row of fixture.cases) {
  const root = Buffer.from(row.rootBase64, "base64");
  const selected = Buffer.from(row.payload.split(",")[1], "base64");
  if (row.route === "archive") assert.deepEqual(Buffer.from(unzipSync(selected)["nested/scene.glb"]), root);
  else assert.deepEqual(selected, root);
  const report = await validator.validateBytes(new Uint8Array(root), { uri: "scene.glb", externalResourceFunction: async () => new Uint8Array(root) });
  assert.equal(report.issues.numErrors, 0, JSON.stringify({case:row.name, issues:report.issues}));
  let at=12, count=0, bin;
  while(at<root.length) { const len=root.readUInt32LE(at), type=root.toString("latin1",at+4,at+8); if(type === "BIN\0")bin=[...root.subarray(at+8,at+8+len)].slice(0,3);else if(type!=="JSON")count++; at+=8+len; }
  assert.deepEqual(bin,row.buffer); assert.equal(count>0,row.omittedOpaqueGlbChunks); assert.equal(at,root.length);
}
console.log("Khronos validator and independent ZIP/chunk reader accepted all four cases.");
