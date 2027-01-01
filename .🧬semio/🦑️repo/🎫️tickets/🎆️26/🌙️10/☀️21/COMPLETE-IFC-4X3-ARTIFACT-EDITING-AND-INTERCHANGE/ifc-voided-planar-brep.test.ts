/** 🧪 Verifies bounded native AdvancedBrep voids and their exact signed source volumes. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {makeVoidedPlanarBrepFixture} from "./ifc-voided-planar-brep-fixture.ts";
import fixture from "./ifc-voided-planar-brep-cases.json";

const dir=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {certifyIfcPreviewSolid}=await import(pathToFileURL(resolve(dir,"closed-solid-preview.ts")).href);
type Point=[number,number,number];
const volume=([a,b,c]:Point,[d,e,f]:Point,[g,h,i]:Point)=>(a*(e*i-f*h)+b*(f*g-d*i)+c*(d*h-e*g))/6;
async function prove(displacement=0,reverse=false,duplicate=false){
 return certifyIfcPreviewSolid(await makeVoidedPlanarBrepFixture(displacement,reverse,duplicate),BigInt(fixture.item),{});
}

test("an inward authored ClosedShell retains its native cavity",async()=>{
 const actual=await prove();
 expect(actual.faces.length).toBe(12);
 expect(actual.vertices.length).toBe(16);
 expect(actual.triangles.length).toBe(fixture.triangles);
 expect(actual.triangles.reduce((sum:number,[a,b,c]:Point)=>sum+volume(actual.vertices[a]!,actual.vertices[b]!,actual.vertices[c]!),0)).toBeCloseTo(fixture.outerVolume-fixture.voidVolume);
});

test("void shells must face into their native cavity",async()=>{
 await expect(prove(0,true)).rejects.toThrow("ifc.brep.planar-convex.inward");
});

test("voids must be strictly inside the outer shell",async()=>{
 for(const displacement of [fixture.misplaced.displacement,fixture.crossing.displacement])
  await expect(prove(displacement)).rejects.toThrow("ifc.brep.planar-convex.reentrant-intersection");
});

test("a void cannot repeat the same ClosedShell",async()=>{
 await expect(prove(0,false,true)).rejects.toThrow("ifc.brep.planar-convex.duplicate-shell");
});

const {addProvedAdvancedSolids}=await import(pathToFileURL(resolve(dir,"certified-placed-preview.ts")).href);
const {addCertifiedIfcTypeSolids}=await import(pathToFileURL(resolve(dir,"certified-type-solid.ts")).href);
const {previewIfc4x3Type}=await import(pathToFileURL(resolve(dir,"../type-preview.ts")).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(dir,"../step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(dir,"../geometry.ts")).href);

test("the native Model and Type routes retain the authored cavity triangles",async()=>{
 const source=await makeVoidedPlanarBrepFixture(),snapshot=await parseIfc4x3Step(source);
 const control={signal:new AbortController().signal,progress:()=>{}};
 const type=BigInt(fixture.type);
 expect(snapshot.entities.find((e:{id:bigint})=>e.id===type)?.name).toBe("IFCBOILERTYPE");
 const [model,types]=await Promise.all([
  addProvedAdvancedSolids(snapshot,await extractIfc4x3Triangles(snapshot),control,{read:async()=>source}),
  addCertifiedIfcTypeSolids(snapshot,type,source,await previewIfc4x3Type(snapshot,type),control),
 ]);
 for(const result of [model,types]){
  const mesh=result.artifact?.find((row:{entityId:bigint})=>row.entityId===BigInt(fixture.item));
  expect(mesh?.indices.length).toBe(fixture.triangles*3);
  expect(mesh?.positions.length).toBe(16);
 }
});

test("cancelled cavity validation cannot publish a partial mesh",async()=>{
 const source=await makeVoidedPlanarBrepFixture();
 const controller=new AbortController(),reason=Error("voided solid cancelled");
 await expect(certifyIfcPreviewSolid(source,BigInt(fixture.item),{signal:controller.signal,progress:(value:{phase:string})=>{
  if(value.phase==="certified-reentrant-solid")controller.abort(reason);
 }})).rejects.toBe(reason);
});

test("separate native cavities combine but nested void shells are refused",async()=>{
 const separate=await makeVoidedPlanarBrepFixture(0,false,false,fixture.second.separate);
 const actual=await certifyIfcPreviewSolid(separate,BigInt(fixture.item),{});
 expect(actual.faces.length).toBe(18);
 expect(actual.triangles.length).toBe(36);
 expect(actual.triangles.reduce((sum:number,[a,b,c]:Point)=>sum+volume(actual.vertices[a]!,actual.vertices[b]!,actual.vertices[c]!),0)).toBeCloseTo(fixture.outerVolume-fixture.voidVolume-fixture.second.separateVolume);
 const nested=await makeVoidedPlanarBrepFixture(0,false,false,fixture.second.nested);
 await expect(certifyIfcPreviewSolid(nested,BigInt(fixture.item),{})).rejects.toThrow("ifc.brep.planar-convex.reentrant-intersection");
});
