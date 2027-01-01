/** 🧪 Checks one exact STEP graph parse across certificate ownership in both preview routes. */
import {expect,test} from "bun:test";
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

test("Model and Type each reuse one exact topology parse and one literal pass",async()=>{
 const source=await makeDistinctSolidFixture(),snapshot=await parseIfc4x3Step(source),type=BigInt(vectors.type);
 const passes=[0,0];
 const control=(i:number)=>({signal:new AbortController().signal,progress:(value:{phase:string;completed:number})=>{
  if(value.phase==="parse-source"&&value.completed===4096)passes[i]!++;
 }});
 const model=await addProvedAdvancedSolids(snapshot,await extractIfc4x3Triangles(snapshot),control(0),{read:async()=>source});
 const mapped=await addCertifiedIfcTypeSolids(snapshot,type,source,await previewIfc4x3Type(snapshot,type),control(1));
 for(const preview of [model,mapped]){
  expect(preview.artifact?.map((row:{entityId:bigint})=>Number(row.entityId))).toEqual(vectors.items);
 }
 expect(passes).toEqual([2,2]);
});
