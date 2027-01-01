/** 🧪 Exercises exact authored bodies beyond the old whole-document preview limit. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import vectors from "./ifc-distinct-solid-cases.json";
import {makeLargerSolidSourceFixture} from "./ifc-larger-solid-source-fixture.ts";

const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const from=(name:string)=>import(pathToFileURL(resolve(geometry,name)).href);
const {addProvedAdvancedSolids}=await from("certified-placed-preview.ts");
const {addCertifiedIfcTypeSolids}=await from("certified-type-solid.ts");
const {previewIfc4x3Type}=await from("../type-preview.ts");
const {parseIfc4x3Step}=await from("../step.ts");
const {extractIfc4x3Triangles}=await from("../geometry.ts");

test("Native Model and Type retain both authored solids after a larger STEP prefix",async()=>{
 const source=await makeLargerSolidSourceFixture(),snapshot=await parseIfc4x3Step(source),type=BigInt(vectors.type);
 expect(Buffer.byteLength(source)).toBeGreaterThan(250000);
 expect(snapshot.entities.length).toBeGreaterThan(4096);
 const passes=[0,0];
 const control=(i:number)=>({signal:new AbortController().signal,progress:(value:{phase:string;completed:number})=>{
  if(value.phase==="parse-source"&&value.completed===4096)passes[i]!++;
 }});
 const model=await addProvedAdvancedSolids(snapshot,await extractIfc4x3Triangles(snapshot),control(0),{read:async()=>source});
 const mapped=await addCertifiedIfcTypeSolids(snapshot,type,source,await previewIfc4x3Type(snapshot,type),control(1));
 for(const preview of [model,mapped]){
  expect(preview.artifact?.map((row:{entityId:bigint})=>Number(row.entityId))).toEqual(vectors.items);
  expect(preview.artifact?.map((row:{indices:number[]})=>row.indices.length)).toEqual(vectors.triangleIndices);
 }
 expect(passes).toEqual([1,1]);
},10000);
