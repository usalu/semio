/** 🧪 Checks bounded source preparation for independently authored native solids. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import vectors from "./ifc-distinct-solid-cases.json";
import {makeDistinctSolidFixture} from "./ifc-distinct-solid-fixture.ts";

const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const {addProvedAdvancedSolids}=await import(pathToFileURL(resolve(geometry,"certified-placed-preview.ts")).href);
const {addCertifiedIfcTypeSolids}=await import(pathToFileURL(resolve(geometry,"certified-type-solid.ts")).href);
const {previewIfc4x3Type}=await import(pathToFileURL(resolve(geometry,"../type-preview.ts")).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(geometry,"../step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(geometry,"../geometry.ts")).href);


test("unrelated certified IFC items share one preparation per source and proof family",async()=>{
 const source=await makeDistinctSolidFixture(),snapshot=await parseIfc4x3Step(source),baseline=await extractIfc4x3Triangles(snapshot);
 let passes=0;
 const actual=await addProvedAdvancedSolids(snapshot,baseline,{signal:new AbortController().signal,progress:(value:{phase:string;completed:number})=>{
  if(value.phase==="parse-source"&&value.completed===4096)passes++;
 }},{read:async()=>source});
 const meshes=vectors.owners.map(id=>actual.artifact?.find((row:{productId:bigint})=>row.productId===BigInt(id)));
 expect(meshes.map((mesh:{entityId:bigint}|undefined)=>Number(mesh?.entityId))).toEqual(vectors.items);
 expect(meshes.map((mesh:{indices:unknown[]}|undefined)=>mesh?.indices.length)).toEqual(vectors.triangleIndices);
 expect(meshes[0]?.faceRgba).toEqual(meshes[1]?.faceRgba);
 expect(passes).toBeLessThanOrEqual(vectors.maxSourcePasses);
});

test("the native type view prepares each proof family once across two representation maps",async()=>{
 const source=await makeDistinctSolidFixture(),snapshot=await parseIfc4x3Step(source),type=BigInt(vectors.type);
 const baseline=await previewIfc4x3Type(snapshot,type);
 let passes=0;
 const actual=await addCertifiedIfcTypeSolids(snapshot,type,source,baseline,{signal:new AbortController().signal,progress:(value:{phase:string;completed:number})=>{
  if(value.phase==="parse-source"&&value.completed===4096)passes++;
 }});
 const items=(actual.artifact??[]).map((mesh:{entityId:bigint})=>Number(mesh.entityId));
 expect(items).toEqual(vectors.items);
 expect(passes).toBeLessThanOrEqual(vectors.maxSourcePasses);
});

test("cancelled preparation never admits partial certified geometry",async()=>{
 const source=await makeDistinctSolidFixture(),snapshot=await parseIfc4x3Step(source),baseline=await extractIfc4x3Triangles(snapshot);
 const controller=new AbortController(),reason=Error("distinct solids cancelled");
 let passes=0;
 await expect(addProvedAdvancedSolids(snapshot,baseline,{signal:controller.signal,progress:(value:{phase:string;completed:number})=>{
  if(value.phase==="parse-source"&&value.completed===4096&&++passes===3)controller.abort(reason);
 }},{read:async()=>source})).rejects.toBe(reason);
 expect(passes).toBe(3);
});

test("WebIFC independently resolves each owner to a distinct authored solid",async()=>{
 const webRoot=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(webRoot,"package.json"))(resolve(webRoot,"web-ifc-api-node.js"));
 const api=new web.IfcAPI();
 await api.Init();
 const model=api.OpenModel(new TextEncoder().encode(await makeDistinctSolidFixture()));
 try{
  const items=vectors.mappedInstances.map(id=>{
   const map=api.GetLine(model,api.GetLine(model,id).MappingSource.value);
   return api.GetLine(model,map.MappedRepresentation.value).Items[0].value;
  });
  expect(items).toEqual(vectors.items);
 }finally{api.CloseModel(model);api.Dispose();}
});
