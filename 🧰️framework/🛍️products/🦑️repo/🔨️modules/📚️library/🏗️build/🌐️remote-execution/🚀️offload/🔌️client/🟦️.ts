import {chmodSync,lstatSync,mkdirSync,mkdtempSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {basename,dirname,isAbsolute,join} from "node:path";
import {createHash,randomBytes} from "node:crypto";
import {decodeProtobufV1,REAPI_V1,type ProtobufMessageV1} from "../../📡️wire/📦️protobuf/🟦️.ts";
import {connectGrpcV1,GRPC_CODES_V1,GrpcErrorV1,type GrpcClientV1} from "../../📡️wire/🚪️grpc/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../🗄️content/🟦️.ts";
import {remoteExecutionPeakOfMetadataV1,remoteExecutionPhasesOfMetadataV1,remoteExecutionThreadsOfMetadataV1,type RemoteExecutionPhasesV1} from "../../🟦️.ts";
import {classifyOffloadStatusV1,OFFLOAD_PREPARATION_FULL_V1,offloadMissingBlobsV1,offloadPreparationOfStatusV1,offloadRefusalOfStatusV1,type OffloadFailurePhaseV1,type SchedulingRefusalV1} from "../🩺️failure/🟦️.ts";
import {OFFLOAD_POLICY_V1,offloadConnectMillisecondsV1,offloadQueueMillisecondsV1,type OffloadReasonV1} from "../📐️policy/🟦️.ts";
import {availableParallelism,loadavg} from "node:os";
import type {OffloadDigestV1} from "../📜️action/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const policy=OFFLOAD_POLICY_V1,timeouts=policy.timeouts,deadlines=policy.deadline,NAMESPACE="build.bazel.remote.execution.v2";
const STAGES=["UNKNOWN","CACHE_CHECK","QUEUED","EXECUTING","COMPLETED"] as const;
/** 📣️ The stage an offloaded action reached, for progress. */
export type OffloadStageV1=typeof STAGES[number];
/** 🏁️ How one remote execution ended: a result, or a reason to stay local. */
export type OffloadExecutionV1=Readonly<{kind:"done";actionResult:ProtobufMessageV1;cached:boolean;origin:string}>|Readonly<{kind:"declined";reason:OffloadReasonV1;detail:string;transient?:true;retryAfterMilliseconds?:number;phase?:OffloadFailurePhaseV1;refusal?:SchedulingRefusalV1;waitedOn?:readonly SchedulingRefusalV1[]}>;

/** ⏳️ How long the client waits for one action overall, from submitting to the answer: the time the action itself may run (`actionSeconds`) plus a small margin (`executeMarginMilliseconds`); the wait is derived from the action timeout and can never outlast it by more than the margin. */
export function offloadExecuteBudgetMillisecondsV1(actionSeconds:number=timeouts.actionSeconds):number{return actionSeconds*1000+timeouts.executeMarginMilliseconds;}

const declined=(reason:OffloadReasonV1,detail:string,transient=false,retryAfterMilliseconds?:number):OffloadExecutionV1=>({kind:"declined",reason,detail,...(transient?{transient:true as const}:{}),...(retryAfterMilliseconds===undefined?{}:{retryAfterMilliseconds})});
/** 🔌️ Submits an action once with `semio-offload=if-idle` semantics and waits for it under per-phase timeouts: connecting, being taken by an idle machine, running. A caller that states `waitingMilliseconds` bounds by it all the time the operation spends waiting for a machine, however often one takes it and gives it back (the requeue limit does not apply then). The wait for the answer never outlasts three limits: the overall wait (`executeMilliseconds`), the deadline of the unit (`deadlineMilliseconds`, counted from the moment it executes and never restarted when the scheduler hands it to another machine) and the requeue of the operation (its worker dropped it and no other machine took it within `requeueMilliseconds`, see the policy: the unit compiles here at once) and the silence of the server: the server repeats its operation every few seconds (`keepAliveSeconds`), so a stream that stays silent for `silenceMilliseconds` is closed and the client re-attaches to the operation by name (`WaitExecution`) on a new connection, as often as the server answers that attach and the other limits hold; a call the transport loses (the server restarts: connection refused or reset, the stream ends without an answer) is never the end of the wait: the client reconnects with jittered back-off and re-attaches to the same operation by name (`WaitExecution`), for as long as the outage lasts at most `rideThroughMilliseconds` (counted from the first lost call, reset by every row heard) and the three limits above hold; an operation the server does not know after it is back (up to three times in a row) is submitted again (the scheduler joins the identical action in flight, restores it from its journal, or answers a finished one from the action cache, so the unit never runs twice); an attach that stays silent ends the wait; a `FAILED_PRECONDITION` that names missing blobs (a blob the store collected between the existence check and the fetch) is answered by `repair`, which sends exactly those blobs again, and the same action runs once more, at most `repairRounds` times (`limits.repairRounds`), before the unit is declined as `incomplete-inputs`. A refusal for lack of an idle machine, a timeout, a lost operation or any fault is a decline the caller answers by compiling here; a cancelled `signal` closes the call, which cancels the remote action. */
export async function executeOffloadV1(input:Readonly<{endpoint:string;token:string|undefined;sign?:(method:string,content:string)=>Record<string,string>;instance:string;action:OffloadDigestV1;signal?:AbortSignal;onStage?:(stage:OffloadStageV1,refusals?:readonly SchedulingRefusalV1[])=>void;queueMilliseconds?:number;executeMilliseconds?:number;connectMilliseconds?:number;deadlineMilliseconds?:number;requeueMilliseconds?:number;waitingMilliseconds?:number;silenceMilliseconds?:number;reattachMilliseconds?:number;rideThroughMilliseconds?:number;retrySilentAttach?:boolean;submission?:"once";repair?:(missing:readonly OffloadDigestV1[],signal:AbortSignal)=>Promise<Readonly<{blobs:number;bytes:number}>|undefined>;repairRounds?:number;onRepair?:(row:Readonly<{round:number;named:number;blobs:number;bytes:number}>)=>void;pause?:(milliseconds:number,signal:AbortSignal)=>Promise<void>}>):Promise<OffloadExecutionV1>{
 const single=input.submission==="once";
 if(input.signal?.aborted)return declined("cancelled","");
 if(single&&(input.token!==undefined||input.sign===undefined))return declined("worker-policy","Authenticated fleet submitter required");
 const controller=new AbortController(),connect=():GrpcClientV1=>connectGrpcV1(input.endpoint,input.sign===undefined?{}:{sign:input.sign}),cancel=()=>controller.abort();
 let client=connect();
 input.signal?.addEventListener("abort",cancel,{once:true});
 let phase="connect" as "connect"|"queue"|"execute"|"requeue",fullSince:number|undefined,fullRounds=0,expired=false,deadlineAt:number|undefined,outageSince:number|undefined,outages=0,unknown=0,repairs=0,resent=0,waited=0,waitingSince:number|undefined,waitedOn:readonly SchedulingRefusalV1[]=[];
 const repairLimit=input.repairRounds??policy.limits.repairRounds,ride=input.rideThroughMilliseconds??timeouts.rideThroughMilliseconds,pause=input.pause??sleepUnlessAborted;
 const limits={connect:input.connectMilliseconds??offloadConnectMillisecondsV1(loadavg()[0]!/Math.max(1,availableParallelism())),queue:input.queueMilliseconds??offloadQueueMillisecondsV1(loadavg()[0]!/Math.max(1,availableParallelism())),execute:input.executeMilliseconds??offloadExecuteBudgetMillisecondsV1(),requeue:input.requeueMilliseconds??deadlines.requeueMilliseconds},submitted=Date.now(),silenceLimit=input.silenceMilliseconds??deadlines.silenceMilliseconds,reattachLimit=input.reattachMilliseconds??deadlines.reattachMilliseconds;
 let timer:ReturnType<typeof setTimeout>|undefined;
 const arm=(next:typeof phase):void=>{
  phase=next;if(timer)clearTimeout(timer);
  const queued=next==="queue"||next==="requeue";
  if(waitingSince!==undefined)waited+=Date.now()-waitingSince;
  waitingSince=queued?Date.now():undefined;
  let wait=Math.min(queued&&input.waitingMilliseconds!==undefined?input.waitingMilliseconds-waited:limits[next],submitted+limits.execute-Date.now());
  if(next==="execute")deadlineAt??=input.deadlineMilliseconds===undefined?undefined:Date.now()+input.deadlineMilliseconds;
  if((next==="execute"||next==="requeue")&&deadlineAt!==undefined)wait=Math.min(wait,deadlineAt-Date.now());
  timer=setTimeout(()=>{expired=true;controller.abort();},Math.max(1,wait));
 };
 arm("connect");
 const metadata:Record<string,string>=input.token?{authorization:`Bearer ${input.token}`}:{};
 try{
  let response:ProtobufMessageV1|undefined,name:string|undefined,seen:OffloadStageV1|undefined,lastSchedulerRow:Readonly<{stage:OffloadStageV1;at:number}>|undefined;
  for(;;){for(let round=0;response===undefined;round++){
   const resume=name!==undefined,attempt=new AbortController(),link=()=>attempt.abort(),silenceFor=resume?reattachLimit:silenceLimit;
   let lastRow=Date.now(),silent=false,heard=false,lost:string|undefined;
   controller.signal.addEventListener("abort",link,{once:true});
   const watchdog=setInterval(()=>{if(Date.now()-lastRow>silenceFor){silent=true;attempt.abort();}},Math.max(25,Math.floor(silenceFor/4)));
   try{
    const stream=resume?client.stream(`${NAMESPACE}.Execution/WaitExecution`,{name},{metadata,signal:attempt.signal}):client.stream(`${NAMESPACE}.Execution/Execute`,{instance_name:input.instance,action_digest:input.action,skip_cache_lookup:single},{metadata,signal:attempt.signal});
    for await(const row of stream){
     lastRow=Date.now();heard=true;outageSince=undefined;if(resume)unknown=0;
     if(typeof row.name==="string"&&row.name!==""){
       if(single&&name!==undefined&&row.name!==name)return declined("infrastructure","Accepted operation identity changed");
       name=row.name;
      }
     const progress=decodeProtobufV1(REAPI_V1.executeMetadata,row.metadata.value),stage=STAGES[progress.stage]??"UNKNOWN";lastSchedulerRow={stage,at:lastRow};
     const listed=(progress.partial_execution_metadata?.auxiliary_metadata??[]) as unknown[];
     if(listed.length>0)waitedOn=listed.flatMap(detail=>offloadRefusalOfStatusV1({details:[detail]})??[]);
     if(stage!==seen){
      seen=stage;input.onStage?.(stage,waitedOn);
      if(stage==="CACHE_CHECK"||stage==="QUEUED"){if(phase==="connect")arm("queue");else if(phase==="execute")arm("requeue");}
      else if(stage==="EXECUTING")arm("execute");
     }
     if(row.done)response=decodeProtobufV1(REAPI_V1.executeResponse,row.response.value);
    }
   }catch(error){
    if(controller.signal.aborted)throw error;
    if(silent){}
    else if(error instanceof GrpcErrorV1&&error.code===GRPC_CODES_V1.UNAVAILABLE)lost=`${error.code} ${error.message}`;
    else if(error instanceof GrpcErrorV1&&error.code===GRPC_CODES_V1.NOT_FOUND&&!single&&resume&&++unknown<=3){name=undefined;seen=undefined;}
    else throw error;
   }finally{clearInterval(watchdog);controller.signal.removeEventListener("abort",link);}
   if(response!==undefined)break;
   if(input.signal?.aborted)return declined("cancelled","");
   if(controller.signal.aborted)throw Error("aborted");
   if(single&&name===undefined)return declined("infrastructure","Submission outcome unproved");
    if(silent){
    if(name===undefined)return declined("infrastructure","silent");
    if(resume&&!heard){
     if(input.retrySilentAttach!==true)return declined("infrastructure",`silent after attach; last scheduler row ${lastSchedulerRow===undefined?"none":`${lastSchedulerRow.stage} ${Date.now()-lastSchedulerRow.at} ms ago`}; attach first-row deadline ${reattachLimit} ms; original client subscription held: no`);
     lost=`silent after attach for ${reattachLimit} ms`;
    }
   }else if(lost===undefined){
    if(name!==undefined||unknown===0)lost="stream ended without an answer";
   }
   if(lost!==undefined){
    outageSince??=Date.now();
    if(Date.now()-outageSince>ride)return declined("infrastructure",`the server stayed away for ${Math.round((Date.now()-outageSince)/1000)} s: ${lost}`);
    if(Date.now()>=submitted+limits.execute)return declined("infrastructure",`the action budget of ${limits.execute} ms is spent while the server stayed away: ${lost}`);
    const keepQueueDeadline=phase==="queue"||phase==="requeue";
    if(!keepQueueDeadline&&timer)clearTimeout(timer);
    await pause(Math.min(2000,250*2**Math.min(outages++,5))*(0.5+Math.random()),controller.signal);
    if(input.signal?.aborted)return declined("cancelled","");
    if(controller.signal.aborted)throw Error("aborted");
    if(!keepQueueDeadline)arm(phase);
   }
   client.close();client=connect();
  }
  if(input.signal?.aborted)return declined("cancelled","");
  if(!response)return declined("infrastructure","no response",true);
  if(!single&&response.status?.code===GRPC_CODES_V1.RESOURCE_EXHAUSTED&&String(response.status?.message??"")===OFFLOAD_PREPARATION_FULL_V1){
   fullSince??=Date.now();
   if(Date.now()-fullSince<timeouts.preparationWaitMilliseconds){
    if(timer)clearTimeout(timer);
    await pause(Math.min(1000,100*2**Math.min(fullRounds++,4))*(0.5+Math.random()),controller.signal);
    if(input.signal?.aborted)return declined("cancelled","");
    if(controller.signal.aborted)throw Error("aborted");
    client.close();client=connect();response=undefined;name=undefined;seen=undefined;lastSchedulerRow=undefined;unknown=0;outageSince=undefined;arm("connect");
    continue;
   }
  }
  const named=response.status?.code===GRPC_CODES_V1.FAILED_PRECONDITION?offloadMissingBlobsV1(response.status):[];
  if(single||named.length===0||input.repair===undefined)break;
  const first=`${named[0]!.hash}/${named[0]!.size_bytes}`;
  if(repairs>=repairLimit)return declined("incomplete-inputs",`${named.length} blobs missing after ${repairs} re-uploads (${resent} bytes sent again): ${first}`);
  if(timer)clearTimeout(timer);
  const sent=await input.repair(named,controller.signal);
  if(sent===undefined)return declined("incomplete-inputs",`${named.length} blobs missing that cannot be sent again: ${first}`);
  repairs++;resent+=sent.bytes;input.onRepair?.({round:repairs,named:named.length,blobs:sent.blobs,bytes:sent.bytes});
  response=undefined;name=undefined;seen=undefined;lastSchedulerRow=undefined;unknown=0;outageSince=undefined;arm("connect");
  }
  const code=response.status?.code??0;
  if(code!==0){
   const preparing=offloadPreparationOfStatusV1(response.status);
   if(preparing!==undefined)return {kind:"declined",reason:"infrastructure",...preparing};
   const message=String(response.status?.message??""),verdict=classifyOffloadStatusV1({code,message});
    const after=/^retry-after (\d{1,9})$/u.exec(String(response.message??""))?.[1];
    const refusal=verdict.reason==="no-idle-machine"?offloadRefusalOfStatusV1(response.status):undefined;
    return {...declined(verdict.reason,verdict.reason==="infrastructure"?`${code} ${message}`:message,false,after===undefined?undefined:Number(after)),...refusal===undefined?{}:{refusal}};}
  const result=response.result;
  if(!result)return declined("infrastructure","no result");
  const worker=/^executed by (.+)$/u.exec(String(response.message??""))?.[1]??"",cached=response.cached_result===true;
  return{kind:"done",actionResult:result,cached,origin:cached?`${worker||"fleet"} (cache)`:worker||"fleet"};
 }catch(error){
  if(input.signal?.aborted)return declined("cancelled","");
  if(expired){const late=(phase==="execute"||phase==="requeue")&&deadlineAt!==undefined&&Date.now()>=deadlineAt-50;return{...declined(phase==="execute"||late?"infrastructure":"queue-timeout",late?`deadline ${input.deadlineMilliseconds} ms`:phase),...waitedOn.length===0?{}:{waitedOn}};}
  if(error instanceof GrpcErrorV1){
   if(error.code===GRPC_CODES_V1.NOT_FOUND)return declined("infrastructure","operation lost");
   const verdict=classifyOffloadStatusV1({code:error.code,message:error.message});return declined(verdict.reason,`${error.code} ${error.message}`,verdict.transient);
  }
  return declined("infrastructure",String((error as Error)?.message??error),true);
 }finally{
  if(timer)clearTimeout(timer);
  input.signal?.removeEventListener("abort",cancel);
  controller.abort();
  client.close();
 }
}

const wired=(digest:{hash:string;size_bytes:number}):{hash:string;size:number}=>({hash:digest.hash,size:digest.size_bytes});
const verifiedOutputV1=async(content:RemoteExecutionContentV1,instance:string,digest:OffloadDigestV1,signal?:AbortSignal):Promise<Uint8Array>=>{
 const bytes=digest.size_bytes===0?new Uint8Array(0):await content.read(instance,wired(digest),signal);
 if(bytes===undefined||bytes.length!==digest.size_bytes||createHash("sha256").update(bytes).digest("hex")!==digest.hash)throw refuseBuildV1("invalid","remote-execution.output-blob-missing-or-digest-mismatch",{hash:String(digest.hash)});
 return bytes;
};
/** 📥️ What an action wrote: the files below one output directory by relative path, the content of single output files, and the compiler's streams. */
export type OffloadOutputsV1=Readonly<{directory:ReadonlyMap<string,Readonly<{digest:OffloadDigestV1;executable:boolean}>>;files:ReadonlyMap<string,Uint8Array>;stdout:Buffer;stderr:Buffer;exitCode:number;peakMegabytes?:number;threads?:number;phases?:RemoteExecutionPhasesV1}>;

/** 📚️ Reads an action result into memory-light descriptors: the tree of the output directory (directories are blobs of the store), small single files and both streams. */
export async function readOffloadOutputsV1(content:RemoteExecutionContentV1,instance:string,actionResult:ProtobufMessageV1,outputDirectory:string,singleFiles:readonly string[],signal?:AbortSignal):Promise<OffloadOutputsV1>{
 const directory=new Map<string,{digest:OffloadDigestV1;executable:boolean}>(),files=new Map<string,Uint8Array>();
 const walk=async(digest:OffloadDigestV1,prefix:string):Promise<void>=>{
  const bytes=await verifiedOutputV1(content,instance,digest,signal);
  const node=decodeProtobufV1(REAPI_V1.directory,bytes);
  for(const file of node.files as {name:string;digest:OffloadDigestV1;is_executable:boolean}[])directory.set(prefix+file.name,{digest:file.digest,executable:file.is_executable});
  for(const child of node.directories as {name:string;digest:OffloadDigestV1}[])await walk(child.digest,prefix+child.name+"/");
 };
 for(const row of actionResult.output_directories as {path:string;root_directory_digest:OffloadDigestV1}[])if(row.path===outputDirectory)await walk(row.root_directory_digest,"");
 for(const row of actionResult.output_files as {path:string;digest:OffloadDigestV1}[])if(singleFiles.includes(row.path))files.set(row.path,await verifiedOutputV1(content,instance,row.digest,signal));
 const stream=async(raw:Uint8Array,digest:OffloadDigestV1|undefined):Promise<Buffer>=>raw.length>0||!digest?Buffer.from(raw):Buffer.from(await verifiedOutputV1(content,instance,digest,signal));
 const phases=remoteExecutionPhasesOfMetadataV1(actionResult.execution_metadata as Readonly<Record<string,unknown>>|undefined),auxiliary=(actionResult.execution_metadata as {auxiliary_metadata?:{type_url:string;value:Uint8Array}[]}|undefined)?.auxiliary_metadata,peak=remoteExecutionPeakOfMetadataV1(auxiliary),threads=remoteExecutionThreadsOfMetadataV1(auxiliary);
 return{directory,files,stdout:await stream(actionResult.stdout_raw,actionResult.stdout_digest),stderr:await stream(actionResult.stderr_raw,actionResult.stderr_digest),exitCode:actionResult.exit_code,...(peak===undefined?{}:{peakMegabytes:peak}),...(threads===undefined?{}:{threads}),...(phases===undefined?{}:{phases})};
}

/** 💾️ Writes the output files into a directory the way a local compilation leaves them: atomically per file, executable bit kept. Each fetched blob is checked against its declared digest before it is written. */
/** 🚨️ An output transaction whose prior destination cannot be verified after rollback. */
export class OffloadOutputCustodyErrorV1 extends Error {}

/** 📥️ Stages all verified outputs, joins every fetch, and restores prior outputs before reporting a recoverable failure. */
export async function writeOffloadOutputsV1(content:RemoteExecutionContentV1,instance:string,outputs:OffloadOutputsV1,destination:string,transform:(name:string,bytes:Buffer)=>Buffer,signal?:AbortSignal,ports:Readonly<{rename?:(from:string,to:string)=>void}>={}):Promise<readonly string[]>{
 const rows=[...outputs.directory],names=rows.map(([name])=>name);
 if(names.some(name=>!name||isAbsolute(name)||name.includes("\\")||name.includes(":")||name.includes("\0")||name.split("/").some(part=>!part||part==="."||part===".."))||names.some((name,index)=>names.some((other,i)=>i!==index&&other.startsWith(name+"/"))))throw refuseBuildV1("failed","remote-execution.unsafe-remote-output-path");
 mkdirSync(destination,{recursive:true});
 const staging=mkdtempSync(join(destination,".o-")),rename=ports.rename??renameSync;let retain=false;
 const changed:{target:string;backup:string;had:boolean;installed:boolean}[]=[];
 const check=()=>{if(signal?.aborted)throw signal.reason??refuseBuildV1("failed","remote-execution.output-adoption-cancelled");};
 try{
  if(names.some(name=>name.split("/")[0]===basename(staging)))throw refuseBuildV1("invalid","remote-execution.remote-output-overlaps-private-staging");
  let next=0;
  const workers=Array.from({length:Math.min(8,rows.length)},async()=>{for(;;){check();const index=next++,row=rows[index];if(row===undefined)return;const [name,file]=row,bytes=Buffer.from(await verifiedOutputV1(content,instance,file.digest,signal));check();const staged=join(staging,"s"+index);writeFileSync(staged,transform(name,bytes));chmodSync(staged,file.executable?0o755:0o644);}});
  const settled=await Promise.allSettled(workers),failed=settled.find((row):row is PromiseRejectedResult=>row.status==="rejected");if(failed)throw failed.reason;check();
  for(let index=0;index<rows.length;index++){
   check();const name=rows[index]![0],parts=name.split("/"),target=join(destination,...parts);let parent=destination;
   for(const part of parts.slice(0,-1)){parent=join(parent,part);try{const stat=lstatSync(parent);if(!stat.isDirectory()||stat.isSymbolicLink())throw refuseBuildV1("failed","remote-execution.unsafe-remote-output-directory");}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;mkdirSync(parent);}}
   let had=false;try{const stat=lstatSync(target);if(!stat.isFile()||stat.isSymbolicLink())throw refuseBuildV1("failed","remote-execution.unsafe-remote-output-target");had=true;}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
   const row={target,backup:join(staging,"b"+index),had,installed:false};if(had)rename(target,row.backup);changed.push(row);rename(join(staging,"s"+index),target);row.installed=true;
  }
  check();return changed.map(row=>row.target).sort();
 }catch(error){
  try{for(const row of changed.reverse()){if(row.installed)rmSync(row.target);if(row.had)rename(row.backup,row.target);}}catch(rollback){retain=true;throw new OffloadOutputCustodyErrorV1("Remote output rollback failed; retained at "+staging,{cause:rollback});}throw error;
 }finally{if(!retain){try{rmSync(staging,{recursive:true,force:true});}catch(error){throw new OffloadOutputCustodyErrorV1("Remote output staging cleanup failed at "+staging,{cause:error});}}}
}

export {runBoundedOffloadPhaseV1} from "./⏱️phase/🟦️.ts";
