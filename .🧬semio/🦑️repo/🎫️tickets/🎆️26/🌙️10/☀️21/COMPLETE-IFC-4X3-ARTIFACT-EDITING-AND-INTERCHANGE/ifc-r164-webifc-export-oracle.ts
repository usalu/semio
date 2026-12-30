import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {join} from "node:path";

const [source,download] = process.argv.slice(2);
assert.ok(source && download);
const root=join(import.meta.dirname,"🗑️generated","web-ifc-proof");
assert.equal(JSON.parse(await readFile(join(root,"package.json"),"utf8")).version,"0.0.81");
const web=createRequire(join(root,"package.json"))(join(root,"web-ifc-api-node.js"));
const api=new web.IfcAPI();
await api.Init();
const path=[source,download];
function inspect(model:number,entity:number){
  const row=api.GetLine(model,entity);
  const shapes=api.GetFlatMesh(model,entity).geometries;
  const geometry=[];
  for(let i=0;i<shapes.size();i++){
    const shape=shapes.get(i),data=api.GetGeometry(model,shape.geometryExpressID);
    try {
      const vertices=api.GetVertexArray(data.GetVertexData(),data.GetVertexDataSize());
      const indices=api.GetIndexArray(data.GetIndexData(),data.GetIndexDataSize());
      const hash=createHash("sha256");
      hash.update(new Uint8Array(vertices.buffer,vertices.byteOffset,vertices.byteLength));
      hash.update(new Uint8Array(indices.buffer,indices.byteOffset,indices.byteLength));
      hash.update(JSON.stringify(shape.flatTransformation));
      geometry.push({digest:hash.digest("hex"),triangles:indices.length/3});
    } finally { data.delete(); }
  }
  assert.ok(geometry.some(row=>row.triangles>0));
  return {row,geometry};
}
try {
  const values=[];
  for(const name of path){
    const model=api.OpenModel(new Uint8Array(await readFile(name)));
    try {
      assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2");
      values.push([inspect(model,70),inspect(model,9900)]);
    } finally { api.CloseModel(model); }
  }
  const [[base,other],[changed,otherAfter]]=values;
  assert.equal(changed.row.Name?.value,"R164 verified beam","The native download must contain the accepted Name");
  assert.notEqual(base.row.Name?.value,changed.row.Name.value);
  const {Name: _priorName,...baseFields}=base.row;
  const {Name: _newName,...changedFields}=changed.row;
  assert.deepEqual(changedFields,baseFields);
  assert.deepEqual(changed.geometry,base.geometry);
  assert.deepEqual(otherAfter,other);
  console.log(JSON.stringify({parser:"WebIFC 0.0.81",product:70,name:changed.row.Name.value,geometryUnchanged:true,neighbourUnchanged:true,geometry:changed.geometry}));
} finally { api.Dispose(); }
