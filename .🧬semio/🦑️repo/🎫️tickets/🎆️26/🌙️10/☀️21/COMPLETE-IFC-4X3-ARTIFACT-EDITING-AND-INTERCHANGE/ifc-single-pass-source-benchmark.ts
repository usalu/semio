/** 🏎️ Measures normal native preview preparation on a fixed, padded authored IFC source. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import vectors from "./ifc-distinct-solid-cases.json";
import {makeDistinctSolidFixture} from "./ifc-distinct-solid-fixture.ts";

const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const from=(name:string)=>import(pathToFileURL(resolve(geometry,name)).href);
const {addProvedAdvancedSolids}=await from("certified-placed-preview.ts");
const {addCertifiedIfcTypeSolids}=await from("certified-type-solid.ts");
const {previewIfc4x3Type}=await from("../type-preview.ts");
const {parseIfc4x3Step}=await from("../step.ts");
const {extractIfc4x3Triangles}=await from("../geometry.ts");

const initial=await makeDistinctSolidFixture(),end=initial.lastIndexOf("ENDSEC;");
const filler=Array.from({length:2000},(_,i)=>"#"+(30_000+i)+"=IFCCARTESIANPOINT(("+i+".,-1.,2.));").join("\n");
const source=initial.slice(0,end)+filler+"\n"+initial.slice(end),snapshot=await parseIfc4x3Step(source),type=BigInt(vectors.type);
const placed=await extractIfc4x3Triangles(snapshot),mapped=await previewIfc4x3Type(snapshot,type);
const timings:number[][]=[[],[]],passes:number[][]=[[],[]];
for(let round=0;round<12;round++){
 for(const mode of [round%2,1-round%2]){
  let scans=0;
  const control={signal:new AbortController().signal,progress:(value:{phase:string;completed:number})=>{
   if(value.phase==="parse-source"&&value.completed===4096)scans++;
  }};
  const start=performance.now();
  const result=mode===0?await addProvedAdvancedSolids(snapshot,placed,control,{read:async()=>source}):
   await addCertifiedIfcTypeSolids(snapshot,type,source,mapped,control);
  const duration=performance.now()-start;
  assert.deepEqual(result.artifact?.map((row:{entityId:bigint})=>Number(row.entityId)),vectors.items);
  if(round>=3){timings[mode]!.push(duration);passes[mode]!.push(scans);}
 }
}
console.log(JSON.stringify({bytes:Buffer.byteLength(source),entities:snapshot.entities.length,samples:timings[0]!.length,
 modelMedianMs:timings[0]!.toSorted((a,b)=>a-b)[4],typeMedianMs:timings[1]!.toSorted((a,b)=>a-b)[4],
 modelScans:[...new Set(passes[0])],typeScans:[...new Set(passes[1])]}));
