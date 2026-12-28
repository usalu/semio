import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();await api.Init();
const read=async(name:string)=>{
 const model=api.OpenModel(await readFile(resolve(import.meta.dirname,"🗑️generated/"+name)));
 try{
  assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2");
  const ids=api.GetAllLines(model),rows=new Map<number,any>();
  for(let i=0;i<ids.size();i++){const id=ids.get(i);rows.set(id,api.GetRawLineData(model,id));}
  for(const row of rows.values()){const visit=(value:any):void=>{if(Array.isArray(value)){for(const item of value)visit(item);}else if(value&&typeof value==="object"){if(value.type===5)assert.ok(rows.has(value.value),"dangling #"+value.value);for(const item of Object.values(value))visit(item);}};visit(row.arguments);}
  if(name==="source-append-authored.ifc"){
   const wall=[...rows.values()].find(row=>row.type===web.IFCWALL);assert.ok(wall);
   assert.equal([...rows.values()].filter(row=>row.type===web.IFCPROJECT).length,1);
   const mesh=api.GetFlatMesh(model,wall.ID);assert.equal(mesh.geometries.size(),1);
   const geometry=api.GetGeometry(model,mesh.geometries.get(0).geometryExpressID);
   try{assert.equal(geometry.GetIndexDataSize(),36);}finally{geometry.delete();}
  }else if(name==="source-append-duplicate.ifc"){
   const walls=[...rows.values()].filter(row=>row.type===web.IFCWALL);
   assert.equal(walls.length,2);
   const relation=[...rows.values()].find(row=>row.type===web.IFCRELCONTAINEDINSPATIALSTRUCTURE);
   assert.deepEqual(relation.arguments[4].map((value:any)=>value.value),walls.map(row=>row.ID));
   for(const wall of walls){
    const mesh=api.GetFlatMesh(model,wall.ID);assert.equal(mesh.geometries.size(),1);
    const geometry=api.GetGeometry(model,mesh.geometries.get(0).geometryExpressID);
    try{assert.equal(geometry.GetIndexDataSize(),36);}finally{geometry.delete();}
   }
  }else{
   const set=[...rows.values()].find(row=>row.type===web.IFCPROPERTYSET);
   const relation=[...rows.values()].find(row=>row.type===web.IFCRELDEFINESBYPROPERTIES);
   assert.equal(set.arguments[2].value,"CustomAppend");
   const properties=set.arguments[4].map((value:any)=>rows.get(value.value));
   assert.deepEqual(properties.map((value:any)=>value.arguments[0].value),["First","Second"]);
   assert.deepEqual(relation.arguments[4].map((value:any)=>value.value),[16]);
   assert.equal(relation.arguments[5].value,set.ID);
  }
  console.log(JSON.stringify({file:name,records:rows.size,status:"pass"}));
 }finally{api.CloseModel(model);}
};
try{await read("source-append-authored.ifc");await read("source-append-properties.ifc");await read("source-append-duplicate.ifc");}finally{api.Dispose();}
