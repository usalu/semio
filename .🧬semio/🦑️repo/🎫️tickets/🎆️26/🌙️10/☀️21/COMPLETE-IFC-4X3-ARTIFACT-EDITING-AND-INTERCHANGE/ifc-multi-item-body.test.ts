/** 🧪 Verifies atomic native preview admission for a body with two authored BRep items. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeMultiItemBodyFixture} from "./ifc-multi-item-body-fixture.ts";
import fixture from "./ifc-multi-item-body-cases.json";

const dir=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {addProvedAdvancedSolids}=await import(pathToFileURL(resolve(dir,"certified-placed-preview.ts")).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(dir,"../step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(dir,"../geometry.ts")).href);
const owner=BigInt(fixture.owner),itemKeys=fixture.items.map(String);
type Mesh={entityId:bigint;productId?:bigint;positions:[number,number,number][];indices:number[]};

async function preview(openSecond=false,maxValues?:number){
 const source=await makeMultiItemBodyFixture(openSecond),snapshot=await parseIfc4x3Step(source);
 const base=await extractIfc4x3Triangles(snapshot);
 if(maxValues!==undefined){
  const reserved=maxValues-fixture.oneItemValueBudget;
  base.artifact=[...(base.artifact??[]),{entityId:9999n,productId:9998n,name:"Existing preview",positions:[[0,0,0],[1,0,0],[0,1,0]],indices:Array.from({length:reserved-9},(_,i)=>i%3)}];
 }
 return addProvedAdvancedSolids(snapshot,base,{signal:new AbortController().signal,progress:()=>{},maxValues},{read:async()=>source});
}

test("one direct native Body renders both source-proved solids at their authored positions",async()=>{
 const actual=await preview();
 const meshes=(actual.artifact??[]).filter((mesh:Mesh)=>mesh.productId===owner);
 expect(meshes.map((mesh:Mesh)=>String(mesh.entityId))).toEqual(itemKeys);
 expect(meshes.map((mesh:Mesh)=>Math.min(...mesh.positions.map(point=>point[0])))).toEqual(fixture.minimumX);
 expect(meshes.map((mesh:Mesh)=>mesh.indices.length)).toEqual(fixture.triangleIndices);
 expect(actual.diagnostics.some((issue:{entityIds:bigint[]})=>issue.entityIds[0]===owner)).toBe(false);
});

test("an open sibling cannot publish a misleading partial Body",async()=>{
 const actual=await preview(true);
 expect((actual.artifact??[]).filter((mesh:Mesh)=>mesh.productId===owner)).toEqual([]);
 expect(actual.diagnostics.filter((issue:{entityIds:bigint[]})=>issue.entityIds[0]===owner).length).toBeGreaterThanOrEqual(2);
});

test("a Body that exceeds the mesh grant publishes neither sibling",async()=>{
 const actual=await preview(false,10_000);
 expect((actual.artifact??[]).filter((mesh:Mesh)=>mesh.productId===owner)).toEqual([]);
});

test("WebIFC independently resolves two solid items for the same direct product",async()=>{
 const root=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
 expect((await Bun.file(resolve(root,"package.json")).json()).version).toBe("0.0.81");
 const web=createRequire(resolve(root,"package.json"))(resolve(root,"web-ifc-api-node.js"));
 const api=new web.IfcAPI();
 await api.Init();
 const model=api.OpenModel(new TextEncoder().encode(await makeMultiItemBodyFixture()));
 try{
  const owner=api.GetLine(model,fixture.owner),shape=api.GetLine(model,owner.Representation.value);
  const representation=api.GetLine(model,shape.Representations[0].value);
  expect(representation.Items.map((item:{value:number})=>item.value)).toEqual(fixture.items);
  const meshes=api.GetFlatMesh(model,fixture.owner).geometries;
  expect(meshes.size()).toBe(2);
  const mins:number[]=[];
  for(let i=0;i<meshes.size();i++){
   const entry=meshes.get(i),geometry=api.GetGeometry(model,entry.geometryExpressID);
   try{
    const points=api.GetVertexArray(geometry.GetVertexData(),geometry.GetVertexDataSize()) as Float32Array;
    const m=entry.flatTransformation;
    let x=Infinity;
    for(let i=0;i<points.length;i+=6)x=Math.min(x,m[0]*points[i]!+m[4]*points[i+1]!+m[8]*points[i+2]!+m[12]);
    mins.push(x);
   }finally{geometry.delete();}
  }
  expect(mins.toSorted()[0]).toBeCloseTo(fixture.minimumX[0]!,6);
  expect(mins.toSorted()[1]).toBeCloseTo(fixture.minimumX[1]!,6);
 }finally{api.CloseModel(model);api.Dispose();}
});
