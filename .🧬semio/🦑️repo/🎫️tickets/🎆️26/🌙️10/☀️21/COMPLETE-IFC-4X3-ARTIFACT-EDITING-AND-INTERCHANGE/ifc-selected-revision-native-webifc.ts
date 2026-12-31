/** 🔬 Checks edited native model custody and geometry against WebIFC. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {join,resolve} from "node:path";
import contract from "./ifc-selected-revision-native-cases.json";

const local=createRequire(import.meta.url);
const packageDirectory=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
assert.equal((await Bun.file(join(packageDirectory,"package.json")).json()).version,"0.0.81");
const web=local(join(packageDirectory,"web-ifc-api-node.js"));
const api=new web.IfcAPI();
const captures=process.argv[2];
assert.ok(captures);
const original=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc/🔥️energy");
await api.Init();
const read=async(directory,file,product)=>{
  const model=api.OpenModel(await Bun.file(join(directory,file)).bytes());
  try{
    const line=api.GetLine(model,product,false);
    const meshes=api.GetFlatMesh(model,product).geometries;
    const geometry=[];
    for(let i=0;i<meshes.size();i++){
      const placed=meshes.get(i),raw=api.GetGeometry(model,placed.geometryExpressID);
      try{
        const indices=api.GetIndexArray(raw.GetIndexData(),raw.GetIndexDataSize());
        const vertices=api.GetVertexArray(raw.GetVertexData(),raw.GetVertexDataSize());
        geometry.push({matrix:placed.flatTransformation,indices:[...indices],vertices:[...vertices]});
      }finally{raw.delete();}
    }
    return {name:line.Name.value,globalId:line.GlobalId.value,schema:api.GetModelSchema(model),geometry};
  }finally{api.CloseModel(model);}
};
try{
  for(const witness of contract.cases){
    const {file,edition,product,name,triangles}=witness;
    const before=await read(original,file,product),after=await read(captures,file,product);
    if (process.argv.includes("--unchanged")) {
      assert.deepEqual(before, after);
    } else {
      assert.deepEqual({ ...before, name }, after);
      assert.notEqual(before.name, name);
    }
    assert.equal(after.schema,edition);
    assert.equal(after.geometry.reduce((sum,mesh)=>sum+mesh.indices.length/3,0),triangles);
    console.log(JSON.stringify({file,edition,product,name:after.name,triangles,geometryExact:true}));
  }
}finally{api.Dispose();}
