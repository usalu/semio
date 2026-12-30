/** 🔬 Checks the exact composite IFC2X3 browser export through WebIFC. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {join,resolve} from "node:path";

const require=createRequire(import.meta.url),library=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
assert.equal((await Bun.file(join(library,"package.json")).json()).version,"0.0.81");
const api=new (require(join(library,"web-ifc-api-node.js")).IfcAPI)();
const root=process.argv[2];
assert.ok(root);
await api.Init();
const read=async(name:string)=>{
  const model=api.OpenModel(await Bun.file(join(root,name)).bytes());
  try{
    const relation=api.GetLine(model,233,false),occurrence=api.GetLine(model,104,false),placed=api.GetFlatMesh(model,104).geometries;
    const hash=createHash("sha256");
    for(let i=0;i<placed.size();i++){
      const part=placed.get(i),geometry=api.GetGeometry(model,part.geometryExpressID);
      try{
        const indices=api.GetIndexArray(geometry.GetIndexData(),geometry.GetIndexDataSize());
        const vertices=api.GetVertexArray(geometry.GetVertexData(),geometry.GetVertexDataSize());
        hash.update(JSON.stringify(part.flatTransformation));hash.update(indices);hash.update(vertices);
      }finally{geometry.delete();}
    }
    return {schema:api.GetModelSchema(model),occurrence,geometry:hash.digest("hex"),count:placed.size(),related:relation.RelatedObjects.map((ref:{value:number})=>ref.value),material:relation.RelatingMaterial.value};
  }finally{api.CloseModel(model);}
};
try{
  const a=await read("composite-input.ifc"),b=await read("composite-edited.ifc");
  assert.equal(a.schema,"IFC2X3");
  assert.deepEqual(a.related,[104]);
  assert.equal(a.material,13);
  assert.ok(a.count>0);
  assert.deepEqual({...a,material:25},b);
  console.log(JSON.stringify({product:104,relation:233,originalMaterial:13,editedMaterial:25,meshCount:b.count,geometrySame:true,digest:b.geometry}));
}finally{api.Dispose();}
