/** 🧪 Verifies one source admission and reused certificates across mapped IFC occurrences. */
import {expect,test} from "bun:test";
import {plugin} from "bun";
import {createRequire} from "node:module";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {readCapturedSolidSources} from "./ifc-r386-captured-sources.ts";
import {makeSharedSolidFixture} from "./ifc-batched-solid-fixture.ts";
import vector from "./ifc-batched-solid-cases.json";

const {updates}=await readCapturedSolidSources("r387"),io=resolve(dirname(appPath),"../🚪️io"),geometry=resolve(io,"geometry");
const selected=new Map([...updates].filter(([path])=>dirname(path)===geometry));
plugin({name:"batched-certified-solid-test",setup(builder){
 builder.onResolve({filter:/(^|\/)(?:authored-solid-world|certified-placed-preview|certified-solid-appearance|closed-solid-preview|planar-convex-solid|authored-closed-solid)[.]ts$/u},({path,importer})=>{
  const target=resolve(importer?dirname(importer):process.cwd(),path);
  if(selected.has(target))return {path:target};
 });
 for(const [path,contents] of selected)
  builder.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
}});
const {addProvedAdvancedSolids}=await import(pathToFileURL(resolve(geometry,"certified-placed-preview.ts")).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(io,"step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(io,"geometry.ts")).href);

test("two actual native occurrences share a certificate while retaining independent occurrence placement",async()=>{
 const source=await makeSharedSolidFixture(),snapshot=await parseIfc4x3Step(source),baseline=await extractIfc4x3Triangles(snapshot);
 const passes=new Map<string,number>(),signal=new AbortController().signal;
 const result=await addProvedAdvancedSolids(snapshot,baseline,{signal,progress:(value:{phase:string;completed:number})=>{
  if(value.completed===4096)passes.set(value.phase,(passes.get(value.phase)??0)+1);
 }},{read:async()=>source});
 const meshes=vector.owners.map(id=>result.artifact?.find((row:{productId:bigint})=>row.productId===BigInt(id)));
 expect(meshes.every(mesh=>mesh?.indices.length===18)).toBe(true);
 expect(meshes[0]?.faceRgba).toEqual(meshes[1]?.faceRgba);
 expect(meshes[0]?.indices).toEqual(meshes[1]?.indices);
 for(const [i,p] of meshes[0]!.positions.entries())for(let j=0;j<3;j++)
  expect(meshes[1]!.positions[i]![j]!-p[j]!).toBeCloseTo(vector.sourceOffset[j]!*vector.unitScale,12);
 expect(passes.get("parse-source")).toBeLessThanOrEqual(vector.maximumSourcePasses);
});

test("a changed file cannot obtain the shared geometry cache",async()=>{
 const source=await makeSharedSolidFixture(),snapshot=await parseIfc4x3Step(source),baseline=await extractIfc4x3Triangles(snapshot);
 const stale=source.replace("'Second textured panel'","'Previous revision'");
 expect(stale).not.toBe(source);
 let admitted=0;
 const actual=await addProvedAdvancedSolids(snapshot,baseline,{signal:new AbortController().signal,progress:(value:{phase:string})=>{
  if(value.phase==="certified-solid-map")admitted++;
 }},{read:async()=>stale});
 expect(actual).toBe(baseline);
 expect(admitted).toBe(0);
});

test("WebIFC independently retains the two authored mapped origins",async()=>{
 const dir=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(dir,"package.json"))(resolve(dir,"web-ifc-api-node.js"));
 expect((await Bun.file(resolve(dir,"package.json")).json()).version).toBe("0.0.81");
 const api=new web.IfcAPI();
 await api.Init();
 const model=api.OpenModel(new TextEncoder().encode(await makeSharedSolidFixture()));
 try{
  const coordinates=(at:number)=>api.GetLine(model,at).Coordinates.map((axis:{value:number})=>axis.value) as number[];
  const p=coordinates(4000),q=coordinates(5000);
  expect(q.map((value,i)=>value-p[i]!)).toEqual(vector.sourceOffset);
  expect(api.GetLine(model,2007).MappingSource.value).toBe(api.GetLine(model,5007).MappingSource.value);
 }finally{api.CloseModel(model);api.Dispose();}
});
