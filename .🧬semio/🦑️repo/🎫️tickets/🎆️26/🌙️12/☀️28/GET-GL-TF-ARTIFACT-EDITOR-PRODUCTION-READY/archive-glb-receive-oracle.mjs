import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { unzipSync } from "fflate";
import { NodeIO } from "@gltf-transform/core";
import { validateBytes } from "gltf-validator";
const root="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any";
const law=JSON.parse(await readFile(root+"/✏️editor/🎞️retained-import/🧾️wire-receive/🧪️tests/archive-glb.json","utf8"));
const glbs=JSON.parse(await readFile(root+"/🚪️io/🎬️scene-assembly/📦️package/🪟️glb-layout/root-layout-fixture.json","utf8"));
const original=Uint8Array.from(glbs.cases.find(test=>test.name==="json-bin").bytes);
for(const test of law.cases){
 const entries=unzipSync(Uint8Array.from(test.archive));
 assert.deepEqual(Object.keys(entries),["nested/spare.gltf","root.glb"]);
 const bytes=entries["root.glb"];assert.deepEqual(bytes,original);
 const json=JSON.parse(new TextDecoder().decode(bytes.subarray(...law.json)));
 assert.equal(json.asset.version,"2.0");assert.equal(json.buffers[0].byteLength,3);
 assert.deepEqual(Array.from(bytes.subarray(...law.bin)),[1,2,3,0]);
 const report=await validateBytes(bytes,{format:"glb"});assert.equal(report.issues.numErrors,0,JSON.stringify(report.issues.messages));
 const io=new NodeIO();const unpacked=await io.binaryToJSON(bytes);
 assert.equal(unpacked.json.buffers[0].byteLength,3);
 assert.deepEqual(Array.from(unpacked.resources["@glb.bin"]),[1,2,3,0]);
 assert.deepEqual(Array.from(unpacked.resources["@glb.bin"].subarray(0,unpacked.json.buffers[0].byteLength)),[1,2,3]);
 const document=await io.readBinary(bytes);
 assert.equal(document.getRoot().getAsset().version,"2.0");
}
console.log("fflate, glTF Transform and Khronos accept both ZIP-contained original GLBs and agree on JSON/BIN extents.");
