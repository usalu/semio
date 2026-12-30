import assert from "node:assert/strict";
import Ajv from "ajv";
import fixture from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🧪️tests/🔬️unit/🧫️source-name-admission.json" with {type:"json"};
const validate=new Ajv().compile({type:"integer",minimum:0,maximum:fixture.limit});
for(const row of fixture.cases){
 const text=(row.prefix ?? "")+row.unit.repeat(row.repeat);
 const document={
  nodes:Array.from({length:row.nodes},()=>({name:text})),
  images:Array.from({length:row.images ?? 0},()=>({uri:text})),
  buffers:Array.from({length:row.buffers ?? 0},()=>({uri:text})),
 };
 const bytes=new TextEncoder().encode(text).length * (document.nodes.length+document.images.length+document.buffers.length);
 assert.equal(validate(bytes),row.admitted,row.name);
 const source=JSON.stringify({document},null,2);
 const encodedBytes=Buffer.byteLength(source,"utf8");
 assert.ok(encodedBytes>=bytes,row.name);
 assert.equal(validate(encodedBytes),row.editable,row.name);
 console.log(row.name,bytes,row.admitted,encodedBytes,row.editable);
}
