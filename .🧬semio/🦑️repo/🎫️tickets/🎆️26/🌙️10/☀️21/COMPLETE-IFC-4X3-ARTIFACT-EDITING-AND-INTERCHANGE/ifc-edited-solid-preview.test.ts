/** 🛠️ Verifies edited source identity, native appearance and stale geometry refusal. */
import {expect,test} from "bun:test";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {editedSolidPreview} from "./ifc-edited-solid-preview.ts";
import {makeStyledSolidFixture} from "./ifc-styled-solid-fixture.ts";
import vectors from "./ifc-styled-solid-preview.json";

const {updates}=await editedSolidPreview(),io=resolve(dirname(appPath),"../🚪️io"),geometry=resolve(io,"geometry");
const selected=new Map([...updates].filter(([path])=>dirname(path)===geometry));
plugin({name:"edited-certified-ifc-test",setup(builder){
 const local=/(^|\/)(certified-placed-preview|authored-solid-world|closed-solid-preview|planar-convex-solid|authored-closed-solid)[.]ts$/u;
 builder.onResolve({filter:local},({path,importer})=>{
  const target=resolve(importer?dirname(importer):process.cwd(),path);
  if(selected.has(target))return {path:target};
 });
 for(const [path,contents] of selected){
  const filter=new RegExp("^"+path.replace(/[.*+?^$(){}|[\]\\]/g,"\\$&")+"$");
  builder.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}));
 }
}});
const {addProvedAdvancedSolids}=await import(pathToFileURL(resolve(geometry,"certified-placed-preview.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(io,"geometry.ts")).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(io,"step.ts")).href);

const options={signal:new AbortController().signal};
test("an edited native product retains its verified shell, color and corrected label",async()=>{
 const original=await makeStyledSolidFixture(),current=original.replace("'Textured panel'","'Inspected oblique panel'");
 expect(current).not.toBe(original);
 const snapshot=await parseIfc4x3Step(current),baseline=await extractIfc4x3Triangles(snapshot);
 expect(baseline.diagnostics.some((entry:{code:string})=>entry.code==="geometry.unsupported-item")).toBe(true);
 const changedRecords=new Set([1001n]);
 const rendered=await addProvedAdvancedSolids(snapshot,baseline,options,{changedRecords,read:async()=>current});
 const mesh=rendered.artifact?.find((item:{productId:bigint})=>item.productId===1001n);
 expect(mesh?.name).toBe("Inspected oblique panel");
 expect(mesh?.indices).toHaveLength(12);
 expect(mesh?.rgba).toEqual(vectors.style.expectedRgba);
 expect(rendered.diagnostics.some((entry:{code:string})=>entry.code==="geometry.style-unsupported")).toBe(false);
 const stale=await addProvedAdvancedSolids(snapshot,baseline,options,{changedRecords,read:async()=>original});
 expect(stale).toBe(baseline);
});

test("cancelled placement admits neither stale geometry nor an unnecessary source read",async()=>{
 const text=await makeStyledSolidFixture(),snapshot=await parseIfc4x3Step(text),baseline=await extractIfc4x3Triangles(snapshot);
 const controller=new AbortController();
 controller.abort();
 let reads=0;
 await expect(addProvedAdvancedSolids(snapshot,baseline,{signal:controller.signal},{read:async()=>{reads++;return text;}})).rejects.toThrow();
 expect(reads).toBe(0);
});

test("edited mapping placement republishes current geometry while rejecting the earlier STEP",async()=>{
 const initial=await makeStyledSolidFixture();
 const marker="#4000=IFCCARTESIANPOINT((10.,20.,30.));";
 expect(initial.split(marker)).toHaveLength(2);
 const current=initial.replace(marker,"#4000=IFCCARTESIANPOINT((14.,19.,42.));");
 const priorSnapshot=await parseIfc4x3Step(initial),currentSnapshot=await parseIfc4x3Step(current);
 const prior=await addProvedAdvancedSolids(priorSnapshot,await extractIfc4x3Triangles(priorSnapshot),options,{read:async()=>initial});
 const baseline=await extractIfc4x3Triangles(currentSnapshot);
 const changedRecords=new Set([4000n]);
 const fresh=await addProvedAdvancedSolids(currentSnapshot,baseline,options,{changedRecords,read:async()=>current});
 const pts=(result:typeof fresh)=>result.artifact?.find((item:{productId:bigint})=>item.productId===1001n)?.positions as number[][];
 expect(pts(fresh)).toHaveLength(4);
 expect(pts(prior)).toHaveLength(4);
 for(const [index,point] of pts(fresh).entries()){
  for(const [axis,value] of point.entries())expect(value-pts(prior)[index]![axis]!).toBeCloseTo([4,-1,12][axis]!*.0254,12);
 }
 expect(await addProvedAdvancedSolids(currentSnapshot,baseline,options,{changedRecords,read:async()=>initial})).toBe(baseline);
});
