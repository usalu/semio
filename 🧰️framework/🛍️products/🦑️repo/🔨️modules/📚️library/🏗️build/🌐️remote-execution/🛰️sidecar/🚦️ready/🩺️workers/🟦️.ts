import {lstatSync,readFileSync,readdirSync,statSync} from "node:fs";
import {opendir,open,lstat,stat} from "node:fs/promises";
import {storeGateV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {readyWorkerLivenessV1,type ReadyLivenessV1} from "../💔️silence/🟦️.ts";
import {readyWithheldOfV1} from "../🩹️degraded/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readNativeFleetV1,type FleetHeadReadingV1} from "../../../../🚢️fleet-status/📥️readers/🦀️native/🟦️.ts";
import type {FleetWorkerHostNameV1, FleetWorkerMappingV1} from "../../../../🚢️fleet-status/🟦️.ts";
import type {FleetWorkerDiskV1} from "../../../../🚢️fleet-status/💽️worker-disk/🟦️.ts";
import type {FleetCollectLastV1} from "../../../../🧺️fleet-collect/🟦️.ts";
import {READY_SERVING_POLICY_V1,readyServingOfV1,type ReadyServingVerdictV1} from "../🍽️serving/🟦️.ts";

const P=schema.definitions.Policy.const;

/** 🩺️ How long a machine may show no sign of life before the fleet reports it offline, in seconds. */
export const READY_OFFLINE_SECONDS_V1=P.offlineMilliseconds/1000;

/** 🩺️ One worker as a reader on another machine sees it: who it is, what its record claims, what its liveness really is and, while fresh, the serve verdict it publishes (`serving`, see `🍽️serving`). */
export type ReadyWorkerRowV1=Readonly<{origin:string;platform:string|null;liveness:ReadyLivenessV1["liveness"];recorded:string|null;stage:string|null;stageIndex:number;stageCount:number;attempts:number;recordAgeSeconds:number|null;recordUpdatedMs?:number;heartbeatAgeSeconds:number|null;refusal:Readonly<{code:string;en:string;de:string}>|null;fault:string|null;lastFault:string|null;degraded?:Readonly<{stage:string;capabilitiesWithheld:readonly string[]}>|null;serving?:ReadyServingVerdictV1;recent:ReadyRecentRunsV1|null}>;

/** 📜️ How the runs of the stage a worker is in ended during the last `hours` hours, from the `ready-timings.json` the worker publishes: `ok`, `failed` (the stage failed or could not start), `stalled` (stopped because nothing new showed for the stall window), `timedOut`, and the `seconds` they ran in all. A worker that sits at attempt 17 shows here whether those were failures or stalls. */
export type ReadyRecentRunsV1=Readonly<{hours:number;ok:number;failed:number;stalled:number;timedOut:number;seconds:number}>;

/** 📜️ The window of the recent runs of a stage, in hours. */
export const READY_RECENT_HOURS_V1=schema.definitions.WorkerReadPolicy.const.recentHours;
const {maximumTimingsBytes:timingsBytesV1,maximumStatusBytes:statusBytesV1}=schema.definitions.WorkerReadPolicy.const;

/** 📜️ Counts how the runs of `stage` that ended within `hours` hours before `nowMs` ended; `null` when the stage is unknown, the file is missing, oversized or not of the shape, or no run of the stage ended in the window. A pure function of the parsed file.
 * @see ./🧪️tests/🟦️.ts */
export function readyRecentRunsV1(timings:unknown,stage:string|null,nowMs:number,hours:number=READY_RECENT_HOURS_V1):ReadyRecentRunsV1|null{
 if(stage===null||timings===null||typeof timings!=="object")return null;
 const runs=(timings as {runs?:unknown}).runs;
 if(!Array.isArray(runs))return null;
 const since=nowMs-hours*3_600_000,counts={ok:0,failed:0,stalled:0,timedOut:0,seconds:0};let seen=0;
 for(const run of runs as Record<string,unknown>[]){
  if(run===null||typeof run!=="object"||run.stage!==stage||!Number.isFinite(run.endedMs)||(run.endedMs as number)<since)continue;
  seen++;counts.seconds+=Number.isFinite(run.seconds)?Math.max(0,run.seconds as number):0;
  if(run.outcome==="ok")counts.ok++;else if(run.outcome==="stalled")counts.stalled++;else if(run.outcome==="stage-timeout")counts.timedOut++;else counts.failed++;
 }
 return seen===0?null:Object.freeze({hours,...counts,seconds:Math.round(counts.seconds)});
}

const isWorkerOrigin=(name:string)=>/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u.test(name)&&!name.endsWith(P.serverSuffix);
function storedWorkerNames(base:string):string[]{
 return readdirSync(base,{withFileTypes:true}).filter(row=>row.isDirectory()&&isWorkerOrigin(row.name)).map(row=>row.name);
}

/** 📂️ Whether the store holds any worker directory when a named lookup finds no entry. */
export function hasStoredWorkersV1(store:string):boolean{
 if(!storeGateV1.open(store))return false;
 try{return storedWorkerNames(join(store,"v1","origins")).length>0;}catch{return false;}
}

/** 📂️ Checks worker presence through one bounded, cancellable observation of the admitted store. */
export async function hasStoredWorkersAsyncV1(store:string,signal:AbortSignal):Promise<boolean>{
 signal.throwIfAborted();
 if(!storeGateV1.open(store))return false;
 try{
  const directory=await opendir(join(store,"v1","origins"));
  try{
   for(let remaining=schema.definitions.WorkerReadPolicy.const.maximumEntries;remaining>0;remaining--){
    signal.throwIfAborted();
    const entry=await directory.read();
    signal.throwIfAborted();
    if(entry===null)return false;
    if(entry.isDirectory()&&isWorkerOrigin(entry.name))return true;
   }
   return false;
  }finally{
   await directory.close().catch(()=>undefined);
   signal.throwIfAborted();
  }
 }catch{
  signal.throwIfAborted();
  return false;
 }
}

/** 🩺️ Reads every worker origin of the fleet store (`<store>/v1/origins/<origin>`; the group server never runs a readiness loop and is no worker, so it has no row): its `ready.json` and the newest modification time of the heartbeat files its replica writes every few seconds, and judges each with {@link readyWorkerLivenessV1}, so a machine that went away is `offline` however `running` its last record says it was. An unreadable store gives no rows; an origin without a record is `absent`.
 * @see ./🧪️tests/🟦️.ts */
export function readReadyWorkersV1(input:Readonly<{store:string;nowMs:number;policy?:typeof P;origin?:string;onlyOrigin?:string;requireSidecarBeat?:true}>):readonly ReadyWorkerRowV1[]{
 const policy=input.policy??P,base=join(input.store,"v1","origins");
 if(!storeGateV1.open(input.store))return[];
 let names:string[];
 try{
  if(input.onlyOrigin!==undefined){
   const name=input.onlyOrigin;
   if(!isWorkerOrigin(name)||!lstatSync(join(base,name)).isDirectory())return [];
   names=[name];
  }else{
   names=storedWorkerNames(base).sort();
  }
 }catch{return [];}
 const servingOf=(directory:string,origin:string):ReadyServingVerdictV1|null=>{try{const file=join(directory,READY_SERVING_POLICY_V1.name);return statSync(file).size>READY_SERVING_POLICY_V1.maximumBytes?null:readyServingOfV1(JSON.parse(readFileSync(file,"utf8")),origin,input.nowMs);}catch{return null;}};
 const recentOf=(directory:string,stage:string|null,nowMs:number):ReadyRecentRunsV1|null=>{try{const file=join(directory,"ready-timings.json");return statSync(file).size>timingsBytesV1?null:readyRecentRunsV1(JSON.parse(readFileSync(file,"utf8")),stage,nowMs);}catch{return null;}};
 return names.map(origin=>{
  const directory=join(base,origin);
  let status:unknown=null,heartbeat:number|null=null;
  try{const file=join(directory,policy.statusName);if(statSync(file).size<=statusBytesV1)status=JSON.parse(readFileSync(file,"utf8"));}catch{}
  for(const name of policy.heartbeatNames)try{heartbeat=Math.max(heartbeat??0,Math.floor(statSync(join(directory,name)).mtimeMs));}catch{}
  return workerRowV1(input,origin,status,heartbeat,stage=>recentOf(directory,stage,input.nowMs),servingOf(directory,origin));
 });
}

type WorkerInput=Readonly<{store:string;nowMs:number;policy?:typeof P;origin?:string;onlyOrigin?:string;requireSidecarBeat?:true}>;
function workerRowV1(input:WorkerInput,origin:string,status:unknown,heartbeat:number|null,recentOf:(stage:string|null)=>ReadyRecentRunsV1|null,serving:ReadyServingVerdictV1|null):ReadyWorkerRowV1{
 const policy=input.policy??P;
  const verdict=readyWorkerLivenessV1({status,heartbeatMs:heartbeat,nowMs:input.nowMs,policy,...input.requireSidecarBeat===true?{requireSidecarBeat:true}: {}}),row=(status!==null&&typeof status==="object"?status:{}) as Record<string,unknown>;
  const recordUpdatedMs=row.version===1&&row.origin===origin&&typeof row.updatedMs==="number"&&Number.isSafeInteger(row.updatedMs)&&row.updatedMs>0?row.updatedMs:undefined;
  const degradedOf=(value:Record<string,unknown>)=>{const withheld=readyWithheldOfV1(value),stage=(value.degraded as {stage?:unknown}|null|undefined)?.stage;return typeof stage==="string"?{degraded:{stage,capabilitiesWithheld:withheld}}:{};};
 const lastFault=(value:unknown):string|null=>{const fault=value!==null&&typeof value==="object"?(value as {fault?:unknown}).fault:null;return typeof fault==="string"&&fault!==""?fault:null;};
  const text=(key:string):string|null=>typeof row[key]==="string"?row[key] as string:null,count=(key:string):number=>Number.isSafeInteger(row[key])&&(row[key] as number)>=0?row[key] as number:0,refusal=row.refusal as {code?:unknown;en?:unknown;de?:unknown}|null|undefined;
  return Object.freeze({origin,platform:text("platform"),liveness:verdict.liveness,recorded:verdict.liveness==="absent"?null:text("state"),stage:text("stage"),stageIndex:count("stageIndex"),stageCount:count("stageCount"),attempts:count("attempts"),recordAgeSeconds:verdict.ageMs===null?null:Math.floor(verdict.ageMs/1000),...recordUpdatedMs===undefined?{}:{recordUpdatedMs},heartbeatAgeSeconds:verdict.heartbeatAgeMs===null?null:Math.floor(verdict.heartbeatAgeMs/1000),refusal:refusal!==null&&refusal!==undefined&&typeof refusal.code==="string"&&typeof refusal.en==="string"&&typeof refusal.de==="string"?Object.freeze({code:refusal.code,en:refusal.en,de:refusal.de}):null,fault:text("fault")||null,lastFault:lastFault(row.lastFailure),...degradedOf(row),...serving===null?{}:{serving},recent:recentOf(text("stage"))});
}

type AsyncWorkerIO=Readonly<{names:(path:string)=>Promise<string[]>;directory:(path:string)=>Promise<boolean>;json:(path:string,maximum:number)=>Promise<unknown>;mtime:(path:string)=>Promise<number|null>}>;
const asyncWorkerIO:AsyncWorkerIO={
 async names(path){const dir=await opendir(path),names:string[]=[];try{for(let i=0;i<schema.definitions.WorkerReadPolicy.const.maximumEntries;i++){const row=await dir.read();if(row===null)return names;if(row.isDirectory()&&isWorkerOrigin(row.name))names.push(row.name);}throw Error("origin entry limit");}finally{await dir.close().catch(()=>undefined);}},
 async directory(path){return (await lstat(path)).isDirectory();},
 async json(path,maximum){const file=await open(path,"r");try{const bytes=Buffer.alloc(maximum+1);let used=0;while(used<bytes.length){const {bytesRead}=await file.read(bytes,used,bytes.length-used,used);if(bytesRead===0)break;used+=bytesRead;}if(used>maximum)return null;return JSON.parse(bytes.toString("utf8",0,used));}finally{await file.close();}},
 async mtime(path){return Math.floor((await stat(path)).mtimeMs);},
};
function cancellable<T>(signal:AbortSignal,task:Promise<T>):Promise<T>{
 signal.throwIfAborted();return new Promise((resolve,reject)=>{const abort=()=>reject(signal.reason??Error("cancelled"));signal.addEventListener("abort",abort,{once:true});task.then(resolve,reject).finally(()=>signal.removeEventListener("abort",abort));});
}
/** 🌊️ Reads a bounded worker census without blocking sibling observations. */
export async function readReadyWorkersAsyncV1(input:WorkerInput&Readonly<{signal:AbortSignal}>,io:AsyncWorkerIO=asyncWorkerIO):Promise<readonly ReadyWorkerRowV1[]>{
 const {signal}=input,policy=input.policy??P,base=join(input.store,"v1","origins");signal.throwIfAborted();if(!storeGateV1.open(input.store))return[];
 const safe=async<T>(run:()=>Promise<T>,fallback:T):Promise<T>=>{try{return await cancellable(signal,run());}catch(error){signal.throwIfAborted();return fallback;}};
 const names=input.onlyOrigin===undefined?await safe(()=>io.names(base),[]):isWorkerOrigin(input.onlyOrigin)&&await safe(()=>io.directory(join(base,input.onlyOrigin!)),false)?[input.onlyOrigin]:[];
 if(names.length>schema.definitions.WorkerReadPolicy.const.maximumOrigins)throw Error("origin limit");
 const selected=names.filter(isWorkerOrigin).sort(),rows:ReadyWorkerRowV1[]=new Array(selected.length);let next=0;
 await Promise.all(Array.from({length:Math.min(selected.length,schema.definitions.WorkerReadPolicy.const.parallelism)},async()=>{for(;;){const index=next++;if(index>=selected.length)return;signal.throwIfAborted();const origin=selected[index]!,directory=join(base,origin);
  const [status,times]=await Promise.all([safe(()=>io.json(join(directory,policy.statusName),statusBytesV1),null),Promise.all(policy.heartbeatNames.map(name=>safe(()=>io.mtime(join(directory,name)),null)))]);
  const heartbeat=times.reduce<number|null>((a,b)=>b===null?a:Math.max(a??0,b),null),stage=status!==null&&typeof status==="object"&&typeof (status as {stage?:unknown}).stage==="string"?(status as {stage:string}).stage:null;
  const recent=input.origin===undefined||origin===input.origin?readyRecentRunsV1(await safe(()=>io.json(join(directory,"ready-timings.json"),timingsBytesV1),null),stage,input.nowMs):null;
  const serving=readyServingOfV1(await safe(()=>io.json(join(directory,READY_SERVING_POLICY_V1.name),READY_SERVING_POLICY_V1.maximumBytes),null),origin,input.nowMs);
  rows[index]=workerRowV1(input,origin,status,heartbeat,()=>recent,serving);
 }}));signal.throwIfAborted();return rows;
}

/** 🪪️ The descriptive records physically observed alongside native readiness. */
export type WorkerEnrichmentV1=Readonly<{hostName?:FleetWorkerHostNameV1;disk?:FleetWorkerDiskV1;access?:"waiting-for-consent"|"denied";mapping?:FleetWorkerMappingV1;collect?:FleetCollectLastV1}>;
type WorkerReading=Readonly<{type:"row";row:ReadyWorkerRowV1}|{type:"recent";origin:string;recent:ReadyRecentRunsV1|null}|{type:"enrichment";origin:string;details:WorkerEnrichmentV1}|{type:"readiness"|"complete";complete:boolean}>;

/** 🎯️ Associates an ordered native receipt with one exact requested origin. */
export function namedWorkerReceiptV1(origin:string){
 let row:ReadyWorkerRowV1|undefined,readiness=false,recent=false,terminal=false;
 return {
  accept(frame:WorkerReading):boolean{
   if(terminal)return false;
   switch(frame.type){
    case "row":if(row||readiness||frame.row.origin!==origin||frame.row.recent!==null)return false;row=frame.row;return true;
    case "readiness":if(!row||readiness||!frame.complete)return false;readiness=true;return true;
    case "recent":if(!readiness||recent||frame.origin!==origin)return false;recent=true;return true;
    case "complete":if(!readiness||!frame.complete)return false;terminal=true;return true;
    default:return false;
   }
  },
  held:(complete:boolean)=>complete&&terminal?row:undefined,
 };
}

/** 📡️ Requires the exact ordered evidence and a successful native child exit. */
export async function readNamedReadyWorkerV1(input:Readonly<{store:string;nowMs:number;executable:string;origin:string;signal:AbortSignal}>):Promise<ReadyWorkerRowV1|undefined>{
 input.signal.throwIfAborted();
 const {default:fleet}=await import("../../../../🚢️fleet-status/🧬️schema/🔣️.json",{with:{type:"json"}});
 input.signal.throwIfAborted();
 const receipt=namedWorkerReceiptV1(input.origin);
 const complete=await readNativeFleetV1<WorkerReading>({...input,section:"workers",onlyOrigin:input.origin,validate(message){
  return !validateJsonSchemaSubset(fleet.definitions.WorkerReadMessage,message,fleet).length&&receipt.accept(message as WorkerReading);
 }},()=>{});
 input.signal.throwIfAborted();
 return receipt.held(complete);
}

/** 🧰️ Runs the repository-owned filesystem reader and publishes each completed worker before enrichment. */
export async function collectReadyWorkersV1(input:Readonly<{store:string;nowMs:number;executable?:string;origin?:string;onlyOrigin?:string;signal?:AbortSignal;requireSidecarBeat?:true;ready?:(rows:readonly ReadyWorkerRowV1[],complete:boolean)=>void;enrich?:(origin:string,details:WorkerEnrichmentV1)=>void;publishedHeads?:Readonly<{request:AsyncIterable<Uint8Array>;receive:(frame:FleetHeadReadingV1)=>void}>;publish:(rows:readonly ReadyWorkerRowV1[])=>void}>):Promise<readonly ReadyWorkerRowV1[]|undefined>{
 if(input.signal?.aborted)return [];
 if(input.executable===undefined){
  const rows=await readReadyWorkersAsyncV1({...input,signal:input.signal??new AbortController().signal});
  if(rows.length>0)input.publish(rows);
  if(!input.signal?.aborted)input.ready?.(rows,true);
  return rows;
 }
 const rows=new Map<string,ReadyWorkerRowV1>();
 const snapshot=()=>[...rows.values()].sort((a,b)=>a.origin<b.origin?-1:a.origin>b.origin?1:0);
 const complete=await readNativeFleetV1<WorkerReading|FleetHeadReadingV1>({...input,section:"workers",details:input.enrich!==undefined,executable:input.executable,input:input.publishedHeads?.request},message=>{
   if(message.type==="heads"||message.type==="declined"){input.publishedHeads?.receive(message);return;}
   if(message.type==="readiness")input.ready?.(snapshot(),message.complete);
   if(message.type==="enrichment"&&rows.has(message.origin))input.enrich?.(message.origin,message.details);
   if(message.type==="row")rows.set(message.row.origin,message.row);
   if(message.type==="recent"){
    const row=rows.get(message.origin);
    if(row!==undefined)rows.set(message.origin,{...row,recent:message.recent});
   }
   if((message.type==="row"||message.type==="recent")&&rows.size>0)input.publish(snapshot());
 });
 return complete?snapshot():undefined;
}
