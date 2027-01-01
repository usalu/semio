/** 🧪 Verifies the volume and orientation of a genuinely re-entrant native IFC shell. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeReentrantShellFixture} from "./ifc-reentrant-shell-fixture.ts";
import fixture from "./ifc-reentrant-shell-cases.json";

const dir=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {certifyIfcPreviewSolid}=await import(pathToFileURL(resolve(dir,"closed-solid-preview.ts")).href);
type Point=[number,number,number];
const volume=([a,b,c]:Point,[d,e,f]:Point,[g,h,i]:Point)=>(a*(e*i-f*h)+b*(f*g-d*i)+c*(d*h-e*g))/6;

test("reentrant planar shell retains the authored notch and exact enclosed volume",async()=>{
 const actual=await certifyIfcPreviewSolid(await makeReentrantShellFixture(),BigInt(fixture.item),{});
 expect(actual.faces.length).toBe(fixture.faces.length);
 expect(actual.vertices.length).toBe(fixture.points.length);
 expect(actual.triangles.length).toBe(fixture.triangles);
 expect(actual.triangles.reduce((sum:number,[a,b,c]:Point)=>sum+volume(actual.vertices[a]!,actual.vertices[b]!,actual.vertices[c]!),0)).toBeCloseTo(fixture.volume);
});

test("reentrant shell refuses a single authored face with reversed surface orientation",async()=>{
 await expect(certifyIfcPreviewSolid(await makeReentrantShellFixture(true),BigInt(fixture.item),{})).rejects.toThrow("ifc.brep.planar-convex.face-winding");
});

test("reentrant validation can cancel before accepting the mesh",async()=>{
 const source=await makeReentrantShellFixture(),controller=new AbortController(),reason=Error("reentrant certification cancelled");
 await expect(certifyIfcPreviewSolid(source,BigInt(fixture.item),{signal:controller.signal,progress:(value:{phase:string})=>{
  if(value.phase==="certified-reentrant-solid")controller.abort(reason);
 }})).rejects.toBe(reason);
});

test("WebIFC independently calculates the enclosed volume of the native reentrant shell",async()=>{
 const packages=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(packages,"package.json"))(resolve(packages,"web-ifc-api-node.js"));
 expect((await Bun.file(resolve(packages,"package.json")).json()).version).toBe("0.0.81");
 const api=new web.IfcAPI();
 await api.Init();
 const model=api.OpenModel(new TextEncoder().encode(await makeReentrantShellFixture()));
 try{
  expect(api.GetLine(model,2601).CfsFaces.length).toBe(fixture.faces.length);
  const values:number[]=[];
  api.StreamMeshes(model,[1001],(mesh:{geometries:{size():number;get(i:number):{geometryExpressID:number}}})=>{
   for(let i=0;i<mesh.geometries.size();i++){
    const g=api.GetGeometry(model,mesh.geometries.get(i).geometryExpressID);
    try{
     const positions=api.GetVertexArray(g.GetVertexData(),g.GetVertexDataSize()) as Float32Array;
     const indices=api.GetIndexArray(g.GetIndexData(),g.GetIndexDataSize()) as Uint32Array;
     const point=(index:number):Point=>[positions[6*index]!,positions[6*index+1]!,positions[6*index+2]!];
     let sum=0;
     for(let j=0;j<indices.length;j+=3)sum+=volume(point(indices[j]!),point(indices[j+1]!),point(indices[j+2]!));
     values.push(sum);
    }finally{g.delete();}
   }
  });
  expect(values).toHaveLength(1);
  expect(values[0]).toBeCloseTo(fixture.volume,8);
 }finally{api.CloseModel(model);api.Dispose();}
});
