import {execFile} from "node:child_process";
import {join} from "node:path";
import {verifyRecoveryStageScopeV1,type RecoveryCheckpointV1} from "./recovery-checkpoint.ts";
import {inspectJournalEventInclusion} from "./journal-event-inclusion.ts";

type State = {operation:"delete"}|{operation:"put";sha256:string;bytes:number;executable:boolean}|{operation:"link";target:string};
type Event = {hlc:string;state:State};
type Result = {decision:"stage-only"|"defer";reason:string};
type Input = {checkpoint:RecoveryCheckpointV1;snapshot:string;store:string;maximumSnapshotBytes:number;path:string;protectedPaths:readonly string[];protectedPin:string;candidate:Event;expectedPreimage:State|null;scratchRoot:string;signal:AbortSignal;indexedEvent:{origin:string;segment:number;offset:number;lineSha256:string;line:string}};

/** 🧪 Diagnose one signed scratch handoff without producing an apply authority. */
export async function inspectStageHandoff(input:Input):Promise<Result>{
 const defer=(reason:string):Result=>({decision:"defer",reason});
 try{
  if(input.signal.aborted||JSON.stringify(input.candidate).length>65536||JSON.stringify(input.expectedPreimage).length>65536)return defer("invalid-input");
  if(!input.indexedEvent||Object.keys(input.indexedEvent).sort().join(",")!=="line,lineSha256,offset,origin,segment")return defer("event-inclusion-unverified");
  const {origin,segment,offset,lineSha256,line}=input.indexedEvent;
  const inclusion=await inspectJournalEventInclusion({checkpoint:input.checkpoint,snapshot:input.snapshot,store:input.store,maximumSnapshotBytes:input.maximumSnapshotBytes,path:input.path,protectedPaths:input.protectedPaths,protectedPin:input.protectedPin,signal:input.signal,origin,segment,offset,lineSha256,line});
  if(!inclusion.included||input.signal.aborted)return defer("event-inclusion-unverified");
  const rows=await verifyRecoveryStageScopeV1(input.checkpoint,input.snapshot,input.store,input.maximumSnapshotBytes,[input.path],input.protectedPaths,input.protectedPin,input.signal);
  if(!rows||input.signal.aborted)return defer("unverified-scope");
  const row=rows[input.path];
  if(!row)return defer("no-signed-winner");
  const {hlc,...state}=row;
  const message=JSON.stringify({root:input.scratchRoot,path:input.path,event:input.candidate,winner:{path:input.path,hlc,state},expectedPreimage:input.expectedPreimage,cut:input.checkpoint.snapshot.sha256,owner:input.checkpoint.ownerGeneration});
  if(Buffer.byteLength(message)>65536)return defer("input-limit");
  return await new Promise(resolve=>{
   const child=execFile("repo",["tools","exec","--light","python","--",join(import.meta.dir,"stage-handoff-preimage.py")],{timeout:10000,maxBuffer:16384,signal:input.signal},(error,stdout)=>{
    if(error||input.signal.aborted)return resolve(defer("preimage-unavailable"));
    try{
     const parsed=JSON.parse(stdout);
     if(!parsed||!['defer','stage-only'].includes(parsed.decision)||typeof parsed.reason!=="string")return resolve(defer("invalid-result"));
     resolve({decision:parsed.decision,reason:parsed.reason});
    }catch{resolve(defer("invalid-result"));}
   });
   child.stdin?.on("error",()=>{}); child.stdin?.end(message);
  });
 }catch{return defer("invalid-input");}
}
