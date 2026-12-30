import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {NodeIO} from "@gltf-transform/core";
import {KHRDracoMeshCompression} from "@gltf-transform/extensions";
import draco3d from "draco3d";
import validator from "gltf-validator";
const root="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🐉️draco/🧪️tests/🧫️fixtures/draco.json";
const law=JSON.parse(readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures/draco-render-key.json","utf8"));
const fixture=JSON.parse(readFileSync(root,"utf8")).cases.find(row=>row.name===law.source);
const bytes=Buffer.from(fixture.draco,"base64");
const decoder=await draco3d.createDecoderModule();
const io=new NodeIO().registerExtensions([KHRDracoMeshCompression]).registerDependencies({"draco3d.decoder":decoder});
const values=[];
for(const {id,min,max} of law.cases){
  const uri=`data:application/octet-stream;base64,${fixture.draco}`;
  const doc={asset:{version:"2.0"},extensionsUsed:["KHR_draco_mesh_compression"],extensionsRequired:["KHR_draco_mesh_compression"],buffers:[{byteLength:bytes.length,uri}],bufferViews:[{buffer:0,byteLength:bytes.length}],accessors:[{componentType:5126,count:fixture.points,type:"VEC3",min,max},{componentType:5125,count:fixture.triangles*3,type:"SCALAR"}],meshes:[{primitives:[{attributes:{POSITION:0},indices:1,extensions:{KHR_draco_mesh_compression:{bufferView:0,attributes:{POSITION:id}}}}]}],nodes:[{mesh:0}],scenes:[{nodes:[0]}],scene:0};
  const report=await validator.validateString(JSON.stringify(doc));
  assert.equal(report.issues.numErrors,0,JSON.stringify(report.issues.messages));
  const got=await io.readJSON({json:doc,resources:{[uri]:new Uint8Array(bytes)}});
  const actual=[...got.getRoot().listMeshes()[0].listPrimitives()[0].getAttribute("POSITION").getArray()];
  assert.deepEqual(min,[0,1,2].map(axis=>Math.min(...actual.filter((_,index)=>index%3===axis))));
  assert.deepEqual(max,[0,1,2].map(axis=>Math.max(...actual.filter((_,index)=>index%3===axis))));
  const exact=await validator.validateString(JSON.stringify(doc));
  assert.equal(exact.issues.numErrors,0,JSON.stringify(exact.issues.messages));
  console.log(`ID ${id} bounds ${JSON.stringify([doc.accessors[0].min,doc.accessors[0].max])}`);
  values.push(actual);
}
assert.notDeepEqual(values[0],values[1]);
console.log(`Khronos accepted both Draco mappings; glTF Transform and Draco decoded distinct POSITION arrays (${values[0].length} values) from identical bytes`);
