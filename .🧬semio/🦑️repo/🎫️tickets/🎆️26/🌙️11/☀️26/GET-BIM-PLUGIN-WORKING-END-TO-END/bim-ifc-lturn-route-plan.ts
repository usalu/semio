import assert from "node:assert/strict";
import {lstat,readFile} from "node:fs/promises";
import {join,isAbsolute} from "node:path";
import Ajv from "ajv";
import {runBimSourceHandoffV1} from "./bim-candidate-source-run.ts";
import {establishedNativeFollowups} from "./bim-release-successor.ts";
import {repairedSuccessorSourceLayersV1} from "./bim-repaired-release-layers.ts";
import { bimCombinedScheduleReviewNameV1, bimCombinedScheduleReviewPathsV1, bimCombinedScheduleReviewPinV1 } from "./bim-final-source.ts";

const digest=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex"),decode=(bytes:Uint8Array)=>JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
export const lturnRoutePlanV1=Object.freeze({
 parent:"a40ad4caaac7f3a36cb4c3fec855811c0e4cb60b9deead08b1affd193c322f09",
 review:"5a6ca2777def51351f383296cdfb613d4e170d5a6d3969baac9f5021219087ee",
 selection:"1c997d5584cae6b1dba4ab624fbbd070bc60ff55de9c256c044de04dbc0a70ce",
 anchor:"6f733090ecfaac5e3da21aeb6ecb79dfd030d2ddbdd480d51d8a706bdc547eaf",
 report:"63bc94f44fbc4bfd00362ec7bbbe5a543ea514594992e1daf962565fa567035a",
 inventory:"f798f3a0fbe288014e0e2a422db3cff93ed65a205c8d045b582696cebc412f5a",
 runner:"d0d58902896b393bcaffd5acc85fef2f0276619b9ae5b966c7770d945c59e0ac",
 selector:"31eed471804fe9f1abf67580d1fdc069ea65ca2d92a8f7dbf60d2ae41aa1c10b",
 schema:"f213544f6eadbd4510e0708e50e6620a5b702cedf13118c5a8dc3e5481d9a536",
 resolver:"20261231T160934492Z-52946-eoa579",
 reviewName:"bim-route-lturn-5a6ca2777def51351f38.json",
 parentName:"bim-unselected-lturn-storey-a40ad4caaac7f3a36cb4.json",
 outline:"bim-candidate-source-lturn-route-outline.json",
 final:"bim-candidate-source-lturn-route-release.json",
});
export const schedulePlanV1=Object.freeze({
 reviewName:bimCombinedScheduleReviewNameV1,
 review:bimCombinedScheduleReviewPinV1,
 outline:"bim-candidate-source-lturn-route-schedule-outline.json",
 final:"bim-candidate-source-lturn-route-schedule-release.json",
 profile:"schedule-outline" as const,
 mountedHelper:"d8da0303ed9e2ffa522d5e6f9de1f49d3588b5d327badf2042a7f72e13a65ca1",
 gapsBefore:"6c3c527dc11c22fd39ad0c5e3926d211b82dae2303c8beaaa5cdb98db7e2e2d2",
 gapsAfter:"6b41105868c0a411ed6a9679b50e5115d0b239cc27b4be4a360c8187a02852bd",
});
type Read=(path:string)=>Promise<Uint8Array|undefined>;
class Pending extends Error {constructor(readonly output:string){super("source receipt pending")}}
/** 🔎 Validates the exact isolated source plan without writing or acquiring a lease. */
export async function inspectLturnRoutePlanV1(folder:string,workspace:string,read:Read,signal:AbortSignal,variant:"route"|"schedule"="route"){
 assert.ok(isAbsolute(folder)&&isAbsolute(workspace));signal.throwIfAborted();
 const root=join(folder,"🗑️generated"),p=lturnRoutePlanV1;
 const pinned=async(path:string,pin:string)=>{signal.throwIfAborted();const b=await read(path);assert.ok(b&&digest(b)===pin,"Unexpected plan input: "+path);return b};
 const selection=decode(await pinned(join(root,"bim-release-selection-r09.json"),p.selection));
 assert.equal(selection.anchorPin,p.anchor);assert.equal(selection.revision,"r09");
 await pinned(join(folder,"bim-candidate-source-run.ts"),p.runner);await pinned(join(folder,"bim-repaired-release-layers.ts"),p.selector);
 const schema=decode(await pinned(join(folder,"bim-source-layer-review.schema.json"),p.schema)),valid=new Ajv().compile(schema);
 const parent=decode(await pinned(join(root,p.parentName),p.parent)),review=decode(await pinned(join(root,p.reviewName),p.review));
 assert.ok(valid(parent)&&valid(review));assert.equal(parent.changes.length,117);assert.equal(review.changes.length,123);
 assert.deepEqual(review.changes.slice(0,117),parent.changes);
 const extra=review.changes.slice(117);assert.equal(new Set(extra.map((row:any)=>row.path)).size,6);
 for(const row of review.changes){assert.equal(row.source,"object");await pinned(join(root,"sheet-objects",row.after),row.after)}
 const run=await read(join(workspace,".cache","f","runs",p.resolver,"run.json"));assert.ok(run,"Native resolver missing");
 const native=decode(run);assert.ok(native.id===p.resolver&&native.state==="finished"&&native.exitCode===0);
 const reportPath=join(root,"bim-lock-verification-frozen-anw-pre-landing.json"),report=decode(await pinned(reportPath,p.report));
 assert.equal(report.nativeCustody?.id,p.resolver);
 const sourceLayers=repairedSuccessorSourceLayersV1(folder,selection.reviewPin),prior=sourceLayers.slice(0,5);
 const selected=variant==="schedule"?schedulePlanV1:p;
 const profile=variant==="schedule"?schedulePlanV1.profile:"standard" as const;
 if(variant==="schedule"){
  const combined=decode(await pinned(join(root,schedulePlanV1.reviewName),schedulePlanV1.review));
  assert.ok(valid(combined));assert.equal(combined.changes.length,bimCombinedScheduleReviewPathsV1);
  assert.equal(new Set(combined.changes.map((row:any)=>row.path)).size,bimCombinedScheduleReviewPathsV1);
  for(const row of combined.changes){assert.equal(row.source,"object");await pinned(join(root,"sheet-objects",row.after),row.after)}
 }
 const outline=join(root,selected.outline),final=join(root,selected.final);
 const layers=[...prior,{review:join(root,selected.reviewName),reviewPin:selected.review,output:outline},{...sourceLayers[6]!,output:final}];
 try{
  const result=await runBimSourceHandoffV1({root,anchorPath:join(root,"anw-source.json"),anchorPin:p.anchor,reportPath,reportPin:p.report,reviewPin:p.inventory,followups:establishedNativeFollowups,layers,signal},{
   read,execute:async(script,args)=>{throw new Pending(script==="bim-candidate-assembly.ts"?join(root,"bim-candidate-source.json"):args[4]!);}
  });
  assert.equal(result.path,final);
  return {status:"source-ready" as const,sourcePin:result.pin,sourcePath:final,final,profile,canRunRelease:false as const};
 }catch(error){
  if(!(error instanceof Pending))throw error;
  const future=error.output===outline||error.output===final;
  return {status:future?"source-stage-ready" as const:"waiting-ancestry" as const,pending:error.output,outline,final,profile,canRunRelease:false as const};
 }
}
if(import.meta.main){
 const signal=new AbortController().signal;
 const read:Read=async path=>{try{assert.ok((await lstat(path)).isFile());return await readFile(path)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw e}};
 console.log(JSON.stringify(await inspectLturnRoutePlanV1(import.meta.dirname,process.cwd(),read,signal,process.argv.includes("--schedule")?"schedule":"route")));
}
