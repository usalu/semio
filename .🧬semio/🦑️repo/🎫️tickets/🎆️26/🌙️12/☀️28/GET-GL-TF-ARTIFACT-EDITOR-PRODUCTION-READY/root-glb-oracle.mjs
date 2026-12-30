import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {NodeIO} from "@gltf-transform/core";
import {validateBytes} from "gltf-validator";
const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/📦️package/🪟️glb-layout/root-layout-fixture.json";
const law=JSON.parse(await readFile(path,"utf8"));const io=new NodeIO();
for(const test of law.cases){
 const bytes=Uint8Array.from(test.bytes);
 const report=await validateBytes(bytes,{format:"glb"});
 if(test.error){assert.ok(report.issues.numErrors>0,test.name);continue;}
 assert.equal(report.issues.numErrors,0,JSON.stringify(report.issues.messages));
 const document=await io.readBinary(bytes);assert.equal(document.getRoot().getAsset().version,"2.0");
 const view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);
 const start=20,end=start+view.getUint32(12,true);
 assert.deepEqual([start,end],test.json);
 assert.equal(JSON.parse(new TextDecoder().decode(bytes.subarray(start,end))).asset.version,"2.0");
 if(test.bin){assert.deepEqual(test.bin,[end+8,bytes.length]);assert.deepEqual(Array.from(bytes.subarray(...test.bin)),[1,2,3,0]);}
}
console.log(`glTF Transform and Khronos accept both valid cases; Khronos refuses all ${law.cases.filter(test=>test.error).length} malformed GLBs.`);
