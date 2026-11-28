/** 🔬️ H146: type-checks a staged changeset on a fleet worker. The stage ships as one tarball in the replicated ticket folder; the worker builds the land overlay and checks every written script plus its importers in the overlay (staged) and in the live tree (baseline); only diagnostics absent from the baseline count. */
import {mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
const library="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const {landChangesetV1}=await import(library+"/🚉️land/🟦️.ts");
const {landBuildOverlayV1,landCheckedScriptsV1,landTypecheckPolicyV1}=await import(library+"/🚉️land/🔬️gates/🟦️.ts");
const {resolveTypecheckPathsV1,runTypecheckV1,typecheckCacheDirectoryV1,typecheckCompileV1}=await import(library+"/🔬️typecheck/🟦️.ts");
export type StageReportV1={stage:string;files:number;stagedSeconds:number;liveSeconds:number;stagedErrors:number;baselineErrors:number;importers:number;truncated:boolean;fresh:readonly string[]};
const wide=(policy:any,importers:number)=>({...policy,limits:{...policy.limits,maximumFiles:100000,maximumImporters:importers,maximumDiagnostics:100000}});
const key=(row:{file:string;code:string;message:string})=>`${row.file} ${row.code} ${row.message.slice(0,160)}`;
export async function checkStageV1(stage:string,live:string,importers:number=0,slice:readonly [number,number]|undefined=undefined):Promise<StageReportV1>{
 const work=mkdtempSync(join(tmpdir(),"h146-")),extracted=join(work,"stage");mkdirSync(extracted);
 const payload=join(import.meta.dir,"payload",stage+".tgz");
 const unpacked=spawnSync("tar",["-xzf",payload,"-C",extracted]);if(unpacked.status!==0)throw Error("tar failed "+unpacked.stderr);
 const changeset=landChangesetV1(extracted),overlay=join(work,"o");
 try{
  await landBuildOverlayV1(live,overlay,changeset,{});
  const all=landCheckedScriptsV1(overlay,changeset,join(work,"c")),scripts=slice===undefined?all:all.slice(slice[0],slice[1]),policy=wide(landTypecheckPolicyV1(overlay),importers);
  const run=async(root:string)=>{const t0=Date.now(),touched=resolveTypecheckPathsV1(root,root,scripts,policy);const result=await runTypecheckV1(root,touched,{paths:scripts,json:false,dryRun:false,noImporters:false,allErrors:false,declarations:false,language:"en"},"en",{cacheDirectory:typecheckCacheDirectoryV1(root),compile:(request:any)=>typecheckCompileV1({...request,heapMegabytes:Number(process.env.H146_HEAP??1800)})},policy);return {result,seconds:(Date.now()-t0)/1000};};
  const staged=await run(overlay),base=await run(live),known=new Set(base.result.diagnostics.map(key));
  const fresh=staged.result.diagnostics.filter((row:any)=>!known.has(key(row))).map((row:any)=>`${row.file}:${row.line} ${row.code} ${row.message}`);
  return {stage,files:scripts.length,stagedSeconds:staged.seconds,liveSeconds:base.seconds,stagedErrors:staged.result.errors,baselineErrors:base.result.errors,importers:staged.result.importers,truncated:staged.result.truncated,fresh};
 }finally{rmSync(work,{recursive:true,force:true});}
}
export function printReportV1(report:StageReportV1):void{
 console.log("H146REPORT "+JSON.stringify({...report,fresh:undefined}));
 for(const line of report.fresh.slice(0,150))console.log("H146FRESH "+line);
 console.log("H146END fresh="+report.fresh.length);
}
