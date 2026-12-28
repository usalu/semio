import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
const {IfcAPI}=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const {parseIfc4x3Step,writeIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {applyIfcDiff}=await import(pathToFileURL(resolve(root,"🧬️schema/🔺️diff/🟦️.ts")).href);
const {createIfc4x3WallDiff}=await import(pathToFileURL(resolve(root,"🧬️schema/🏗️authoring/wall.ts")).href);
const {duplicateIfc4x3WallDiff}=await import(pathToFileURL(resolve(root,"🧪️prototype/duplicate-wall.ts")).href);
const wallCases=JSON.parse(await readFile(resolve(root,"🧬️schema/🏗️authoring/wall-cases.json"),"utf8"));
const blank=await parseIfc4x3Step(await readFile(resolve(root,"✏️editor/blank.ifc"),"utf8"));
const original=applyIfcDiff(blank,createIfc4x3WallDiff(blank,{...wallCases,firstId:BigInt(wallCases.firstId)}));
const wall=original.entities.find((e:any)=>e.name==="IFCWALL"),change=await duplicateIfc4x3WallDiff(original,{wallId:wall.id,guid:"0ZZZZZZZZZZZZZZZZZZZZZ",offset:{x:2,y:1}});
const copied=applyIfcDiff(original,change),duplicate=change.entities.added.find((e:any)=>e.entity.name==="IFCWALL").entity;
const api=new IfcAPI();await api.Init();const model=api.OpenModel(Buffer.from(await writeIfc4x3Step(copied)));
try {
 assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2");
 const bounds=(id:number)=>{
  const flat=api.GetFlatMesh(model,id);assert.equal(flat.geometries.size(),1);const placed=flat.geometries.get(0),matrix=placed.flatTransformation,geometry=api.GetGeometry(model,placed.geometryExpressID);
  try{
   assert.equal(geometry.GetIndexDataSize(),36);
   const coords=api.GetVertexArray(geometry.GetVertexData(),geometry.GetVertexDataSize()),min=[Infinity,Infinity,Infinity],max=[-Infinity,-Infinity,-Infinity];
   for(let i=0;i<coords.length;i+=6){const axes=[0,1,2].map(k=>matrix[12+k]+coords[i]*matrix[k]+coords[i+1]*matrix[4+k]+coords[i+2]*matrix[8+k]);const point=[axes[0],-axes[2],axes[1]];for(let k=0;k<3;k++){min[k]=Math.min(min[k],point[k]);max[k]=Math.max(max[k],point[k]);}}
   return{min,max};
  }finally{geometry.delete();}
 };
 const first=bounds(Number(wall.id)),second=bounds(Number(duplicate.id));
 for(const k of [0,1,2]){const shift=[2,1,0][k];assert.ok(Math.abs((second.min[k]-first.min[k])-shift)<1e-5);assert.ok(Math.abs((second.max[k]-first.max[k])-shift)<1e-5);}
 const newWall=api.GetLine(model,Number(duplicate.id)),oldWall=api.GetLine(model,Number(wall.id));
 assert.notEqual(newWall.ObjectPlacement.value,oldWall.ObjectPlacement.value);assert.notEqual(newWall.Representation.value,oldWall.Representation.value);
 const containment=api.GetLine(model,Number(change.entities.modified[0].id));
 assert.deepEqual(containment.RelatedElements.map((item:any)=>item.value),[Number(wall.id),Number(duplicate.id)]);
 console.log(JSON.stringify({schema:api.GetModelSchema(model),walls:[Number(wall.id),Number(duplicate.id)],first,second,triangles:12,status:"pass"}));
}finally{api.CloseModel(model);api.Dispose();}
