import {execFile} from "node:child_process";
import {readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {verifyRecoveryStageScopeV1,type RecoveryCheckpointV1} from "./recovery-checkpoint.ts";

const {validateJsonSchemaSubset}=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
const contractPath=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🧬️schema/🔣️.json");
type Input={checkpoint:RecoveryCheckpointV1;snapshot:string;store:string;maximumSnapshotBytes:number;path:string;protectedPaths:readonly string[];protectedPin:string;origin:string;segment:number;offset:number;lineSha256:string;line:string;signal:AbortSignal};

/** 📍 Verify one exact line in an authenticated catch-up window, with no apply authority. */
export async function inspectJournalEventInclusion(input:Input):Promise<{included:boolean;reason:string}>{
 const no=(reason:string)=>({included:false,reason});
 try{
  if(input.signal.aborted||Buffer.byteLength(input.line)>65536)return no("input");
  const scope=()=>verifyRecoveryStageScopeV1(input.checkpoint,input.snapshot,input.store,input.maximumSnapshotBytes,[input.path],input.protectedPaths,input.protectedPin,input.signal);
  const before=await scope(); if(!before||!before[input.path])return no("unverified-scope");
  const request=JSON.stringify({document:input.checkpoint,origin:input.origin,segment:input.segment,offset:input.offset,lineSha256:input.lineSha256,line:input.line});
  if(Buffer.byteLength(request)>384*1024)return no("input");
  const result=await new Promise<any>(resolveResult=>{
   const child=execFile("repo",["tools","exec","--light","python","--",join(import.meta.dir,"journal-event-inclusion.py"),input.store],{timeout:25000,maxBuffer:131072,signal:input.signal},(error,stdout)=>{
    if(error)return resolveResult(undefined);
    try{resolveResult(JSON.parse(stdout));}catch{resolveResult(undefined);}
   });
   child.stdin?.on("error",()=>{}); child.stdin?.end(request);
  });
  if(!result?.included||input.signal.aborted)return no("inclusion-unverified");
  const contract=JSON.parse(await readFile(contractPath,"utf8"));
  if(validateJsonSchemaSubset(contract.definitions.Event,result.event,contract).length)return no("invalid-event");
  const event=result.event,row=before[input.path];
  if(event.path!==input.path||event.hlc!==row.hlc||event.operation!==row.operation)return no("winner-mismatch");
  if(row.operation==="put"&&(event.sha256!==row.sha256||event.bytes!==row.bytes||event.executable!==row.executable))return no("winner-mismatch");
  if(row.operation==="link"&&event.target!==row.target)return no("winner-mismatch");
  const after=await scope();
  if(!after||JSON.stringify(after[input.path])!==JSON.stringify(row)||input.signal.aborted)return no("scope-changed");
  return {included:true,reason:"signed-window-line"};
 }catch{return no("input");}
}
