import {runBoundedOffloadPhaseV1} from "../🚀️offload/🔌️client/⏱️phase/🟦️.ts";
import {resolveRemoteExecutionEndpointV1,resolveRemoteExecutionSchedulerV1} from "../🧭️endpoint/🟦️.ts";
import {readRemoteExecutionPolicyV1,requireRemoteExecutionShapeV1,type RemoteExecutionDemandReportV1} from "../🟦️.ts";
import fleetStatusSchema from "../../🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};
import type {FleetRetentionFactV1} from "../../🚢️fleet-status/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {readFileSync} from "node:fs";
import {profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import cacheStatusSchema from "../../🌐️remote-cache/🖥️server/🧬️schema/🔣️.json" with {type:"json"};
import {readKeyComparisonV1,readKeySampleBodyV1,type KeyComparisonV1,type KeySamplesRefV1} from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🔑️key-samples/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🚢️ One machine of the fleet as `repo fleet status` shows it. */
export type RemoteExecutionFleetMachineV1=Readonly<{origin:string;platform:string;pressure:"normal"|"warn"|"critical";load:number|null;cores:number;running:number;queued:number;headroom:boolean;ageSeconds:number;code?:string;worker:"absent"|"idle"|"busy"|"refusing";why?:Readonly<{code:string;en:string;de:string}>;offloadedIn:number;offloadedOut:number;refused:number;cacheHit:number;cacheMiss:number;cacheSkipped?:number;cacheSkipReasons?:Readonly<Record<string,number>>;width?:Readonly<{count:number;limit:"memory"|"cpu"|"slots";perFileMegabytes:number;memory:number;cpu:number;slots:number}>;}>;

/** 🌍️ The fleet as the scheduler sees it, plus what the cache server counts: the facts `repo fleet status` aggregates. `cache` and `claims` are absent while the cache server does not answer or does not count them yet. */
export type RemoteExecutionFleetFactV1=Readonly<{scheduler:string;expireSeconds:number;treeCode?:string;machines:readonly RemoteExecutionFleetMachineV1[];queued:number;executing:number;offloadRejected:number;refused:number;retried:number;refusals?:readonly Readonly<{cause:string;count:number}>[];cache?:Readonly<{hits:number;misses:number;puts:number}>;claims?:Readonly<{active:number;waiting:number;oldestSeconds:number}>;keys?:KeyComparisonV1;retention?:FleetRetentionFactV1}>;

const whole=(value:unknown):number=>typeof value==="number"&&Number.isFinite(value)&&value>=0?Math.floor(value):0;

export type FleetCacheFaultV1=Readonly<{kind:"unavailable"|"malformed"}|{kind:"http";status:number}>;
type FleetCacheFactsV1=Pick<RemoteExecutionFleetFactV1,"cache"|"claims"|"retention">;

/** 🗄️ Reads the signed cache projection and keeps transport faults distinct from observed counters. */
export async function readFleetCacheFactsV1(request:()=>Promise<Response>):Promise<Readonly<{facts:FleetCacheFactsV1;fault?:FleetCacheFaultV1}>>{
 let status:Response;
 try{status=await request();}catch{return {facts:{},fault:{kind:"unavailable"}};}
 if(!status.ok){await status.body?.cancel().catch(()=>{});return {facts:{},fault:{kind:"http",status:status.status}};}
 try{
  const body=await status.json() as {counters?:Record<string,{hits?:number;misses?:number;puts?:number}>;claims?:{active?:number;waiting?:number;oldestSeconds?:number};retention?:unknown};
  if(body?.counters===undefined||body.counters===null||typeof body.counters!=="object"||Array.isArray(body.counters))return {facts:{},fault:{kind:"malformed"}};
  const counters=Object.values(body.counters);
  return {facts:{
   cache:{hits:counters.reduce((sum,row)=>sum+whole(row.hits),0),misses:counters.reduce((sum,row)=>sum+whole(row.misses),0),puts:counters.reduce((sum,row)=>sum+whole(row.puts),0)},
   ...body.claims===undefined?{}:{claims:{active:whole(body.claims.active),waiting:whole(body.claims.waiting),oldestSeconds:whole(body.claims.oldestSeconds)}},
   ...body.retention===undefined||validateJsonSchemaSubset(fleetStatusSchema.definitions.RetentionFact as never,body.retention,fleetStatusSchema as never).length!==0?{}:{retention:body.retention as FleetRetentionFactV1},
  }};
 }catch{return {facts:{},fault:{kind:"malformed"}};}
}

/** 📣️ Reports one closed demand observation through the existing scheduler submit credential. */
export async function reportRemoteExecutionDemandV1(context:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;signal?:AbortSignal;timeoutMilliseconds?:number}>,report:RemoteExecutionDemandReportV1,fetcher:typeof fetch=fetch):Promise<void>{
 const signal=AbortSignal.any([AbortSignal.timeout(context.timeoutMilliseconds??3000),...(context.signal?[context.signal]:[])]);
 signal.throwIfAborted();
 requireRemoteExecutionShapeV1("DemandReport",report,"Closed demand report required");
 const endpoint=resolveRemoteExecutionEndpointV1(context)?.endpoint;
 if(endpoint===undefined)return;
 const scheduler=(await resolveRemoteExecutionSchedulerV1(context,endpoint))?.url;
 signal.throwIfAborted();
 if(scheduler===undefined)throw refuseBuildV1("invalid","remote-execution.the-scheduler-endpoint-is-not-a-url",{endpoint});
 const {remoteCacheFetchV1}=await import("../../🌐️remote-cache/🛰️fleet/🟦️.ts");
 const environment={...context.environment,SEMIO_WORKSPACE_ROOT:context.root};
 const workerToken=environment[readRemoteExecutionPolicyV1().environment.workerToken];
 const headers=new Headers({"content-type":"application/json"});
 if(workerToken)headers.set("authorization",`Bearer ${workerToken}`);
 const submit=remoteCacheFetchV1(environment,{root:context.root,base:fetcher,audience:"execution",roleOf:()=>"submit",retryRefused:false,maximumResponseBytes:1024});
 signal.throwIfAborted();
 const response=await submit(`${scheduler.replace(/\/+$/u,"")}/v1/fleet/demand`,{method:"POST",headers,body:JSON.stringify(report),signal});
 void response.body?.cancel().catch(()=>{});
 signal.throwIfAborted();
 if(!response.ok)throw refuseBuildV1("failed","remote-execution.the-scheduler-answered",{status:String(response.status)});
}

/** 📡️ Reads only the signed and validated scheduler load table. */
export async function readRemoteExecutionFleetLoadV1(context:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;signal?:AbortSignal;timeoutMilliseconds?:number}>,fetcher:typeof fetch=fetch){
 const cancelled=context.signal??new AbortController().signal;
 const phase=await runBoundedOffloadPhaseV1(async signal=>{
  const policy=readRemoteExecutionPolicyV1(),endpoint=resolveRemoteExecutionEndpointV1(context)?.endpoint;
  if(endpoint===undefined)return undefined;
  const {remoteCacheFetchV1}=await import("../../🌐️remote-cache/🛰️fleet/🟦️.ts");
  const environment={...context.environment,SEMIO_WORKSPACE_ROOT:context.root},workerToken=context.environment[policy.environment.workerToken];
  const scheduler=(await resolveRemoteExecutionSchedulerV1(context,endpoint))?.url;
  signal.throwIfAborted();
  if(scheduler===undefined)throw refuseBuildV1("invalid","remote-execution.the-scheduler-endpoint-is-not-a-url",{endpoint:String(endpoint)});
  const headers:Record<string,string>=workerToken?{authorization:`Bearer ${workerToken}`}:{},schedulerCall=remoteCacheFetchV1(environment,{root:context.root,base:fetcher,audience:"execution",roleOf:()=>"submit"});
  const response=await schedulerCall(`${scheduler.replace(/\/+$/u,"")}/v1/fleet/load`,{signal,headers});
  if(signal.aborted){
   void response.body?.cancel().catch(()=>{});
   signal.throwIfAborted();
  }
  if(!response.ok){await response.body?.cancel();throw refuseBuildV1("failed","remote-execution.the-scheduler-answered",{status:String(response.status)});}
  const table=await response.json() as {expireSeconds:number;machines:readonly {origin:string;platform:{key:string};capacity:{cores:number};pressure:RemoteExecutionFleetMachineV1["pressure"];freeMegabytes:number;availableMegabytes?:number;load:number|null;running:number;queued:number;headroom:boolean;ageSeconds:number;code?:string;claim?:{width?:NonNullable<RemoteExecutionFleetMachineV1["width"]>};worker:{state:RemoteExecutionFleetMachineV1["worker"];why?:{code:string;en:string;de:string}};offloadedIn:number;offloadedOut:number;refused:number;counters:{unit:{localHit:number;remoteHit:number;miss:number;skipped?:number};skipReasons?:Record<string,number>;keySamples?:{blob:string;count:number;atMs:number}}}[];queued:number;executing:number;refusals?:readonly {cause:string;count:number}[];counters:{offloadRejected:number;refused:number;retried:number}};
  signal.throwIfAborted();
  requireRemoteExecutionShapeV1("FleetLoad",table,"Closed fleet load required");
  return {scheduler,table};
 },{cancelled,milliseconds:context.timeoutMilliseconds??3000});
 cancelled.throwIfAborted();
 if(phase.kind!=="done")throw new DOMException("The scheduler load observation timed out","TimeoutError");
 return phase.value;
}

/** 📣️ Tells the scheduler that an operation of this machine found no room (`POST /v1/fleet/demand`, `DemandReport` of the schema), so the workers that could have taken it stop holding room for their own background work; best effort, bounded by `timeoutMilliseconds`, `false` when no scheduler answered. */
export async function reportRemoteExecutionDemandV1(context:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;signal?:AbortSignal;timeoutMilliseconds?:number}>,report:RemoteExecutionDemandReportV1,fetcher:typeof fetch=fetch):Promise<boolean>{
 requireRemoteExecutionShapeV1("DemandReport",report,"Closed demand report required");
 const cancelled=context.signal??new AbortController().signal;
 try{
  const phase=await runBoundedOffloadPhaseV1(async signal=>{
   const policy=readRemoteExecutionPolicyV1(),endpoint=resolveRemoteExecutionEndpointV1(context)?.endpoint;
   if(endpoint===undefined)return false;
   const {remoteCacheFetchV1}=await import("../../🌐️remote-cache/🛰️fleet/🟦️.ts");
   const environment={...context.environment,SEMIO_WORKSPACE_ROOT:context.root},workerToken=context.environment[policy.environment.workerToken];
   const scheduler=(await resolveRemoteExecutionSchedulerV1(context,endpoint))?.url;
   if(scheduler===undefined)return false;
   const headers:Record<string,string>={"content-type":"application/json",...workerToken?{authorization:`Bearer ${workerToken}`}:{}},schedulerCall=remoteCacheFetchV1(environment,{root:context.root,base:fetcher,audience:"execution",roleOf:()=>"submit"});
   const response=await schedulerCall(`${scheduler.replace(/\/+$/u,"")}/v1/fleet/demand`,{method:"POST",signal,headers,body:JSON.stringify(report)});
   await response.body?.cancel().catch(()=>{});
   return response.ok;
  },{cancelled,milliseconds:context.timeoutMilliseconds??1500});
  return phase.kind==="done"&&phase.value===true;
 }catch{return false;}
}

/** 📊️ Asks the scheduler of the fleet for its live table (`GET /v1/fleet/load`) and the cache server for its counters and claim table (`GET /status`), both with the fleet credential and a timeout; `undefined` when no scheduler is published, an error when the scheduler does not answer. */
export async function readRemoteExecutionFleetFactsV1(context:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;signal?:AbortSignal;timeoutMilliseconds?:number;cacheFault?:(fault:FleetCacheFaultV1)=>void}>,fetcher:typeof fetch=fetch):Promise<RemoteExecutionFleetFactV1|undefined>{
 const load=await profilePhaseV1("tool.fleet.fleet.scheduler",()=>readRemoteExecutionFleetLoadV1(context,fetcher));
 if(load===undefined)return undefined;
 const {scheduler,table}=load,{remoteCacheFetchV1,resolveRemoteCacheV1}=await import("../../🌐️remote-cache/🛰️fleet/🟦️.ts"),environment={...context.environment,SEMIO_WORKSPACE_ROOT:context.root},resolution=resolveRemoteCacheV1(environment,{root:context.root}),cacheCall=remoteCacheFetchV1(environment,{root:context.root,base:fetcher}),timeout=context.timeoutMilliseconds??3000,signal=():AbortSignal=>AbortSignal.any([...context.signal?[context.signal]:[],AbortSignal.timeout(timeout)]);
 const [cacheFacts,keys,treeCode]=await Promise.all([
  profilePhaseV1("tool.fleet.fleet.cache",async():Promise<FleetCacheFactsV1>=>{
   if(resolution===undefined)return {};
   const request=cacheStatusSchema.definitions.FleetStatusRequest.const;
   const endpoint=resolution.contract.endpoint.replace(/\/+$/u,"")+request.path+"?"+new URLSearchParams({[request.parameter]:request.value});
   const observed=await readFleetCacheFactsV1(()=>cacheCall(endpoint,{signal:signal()}));
   if(observed.fault!==undefined)context.cacheFault?.(observed.fault);
   return observed.facts;
  }),
  profilePhaseV1("tool.fleet.fleet.keys",async()=>{
   if(resolution===undefined)return undefined;
   const base=`${resolution.contract.endpoint.replace(/\/+$/u,"")}/${resolution.contract.instance}/cas/`,refs:Record<string,KeySamplesRefV1>=Object.create(null);
   for(const row of table.machines)if(row.counters.keySamples!==undefined)refs[row.origin]=row.counters.keySamples;
   const deadline=signal();
   const get=async(blob:string)=>{
    try{
     deadline.throwIfAborted();
     return await readKeySampleBodyV1(await cacheCall(base+blob,{signal:deadline}),deadline);
    }catch{return undefined;}
   };
   const executable=context.environment.SEMIO_FLEET_NATIVE_READER;
   const nativeKeys=context.environment.SEMIO_FLEET_NATIVE_KEYS;
   if(executable===undefined||(nativeKeys!=="1"&&nativeKeys!=="adaptive"))return readKeyComparisonV1(refs,get);
   const {readNativeKeyComparisonV1}=await import("../../🚢️fleet-status/📝️worker-report/🔑️keys/🟦️.ts");
   const control=context.signal??AbortSignal.timeout(fleetStatusSchema.definitions.Policy.const.readers.timeoutMilliseconds);
   return profilePhaseV1("tool.fleet.fleet.key-dispatch",()=>readNativeKeyComparisonV1({executable,root:context.root,nowMs:Date.now(),signal:control,adaptive:nativeKeys==="adaptive"},refs,get));
  }),
  profilePhaseV1("tool.fleet.fleet.tree",async()=>{
   try{
    const file=machinePathV1(context.root,".cache","f","fleet-sidecar-closure.json");
    const memory={read:()=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}}};
    return (await import("../🛰️sidecar/🟦️.ts")).remoteExecutionSidecarWatchV1("agent",memory).baseline.slice(0,16);
   }catch{return undefined;}
  }),
 ]);
 return {scheduler,expireSeconds:whole((table as unknown as {expireSeconds:number}).expireSeconds),machines:table.machines.map(row=>({origin:row.origin,platform:row.platform.key,pressure:row.pressure,load:row.load,cores:row.capacity.cores,running:row.running,queued:row.queued,headroom:row.headroom,ageSeconds:row.ageSeconds,...row.code===undefined?{}:{code:row.code},worker:row.worker.state,...row.worker.why===undefined?{}:{why:row.worker.why},offloadedIn:row.offloadedIn,offloadedOut:row.offloadedOut,refused:row.refused,...row.claim?.width===undefined?{}:{width:row.claim.width},cacheHit:row.counters.unit.localHit+row.counters.unit.remoteHit,cacheMiss:row.counters.unit.miss,cacheSkipped:row.counters.unit.skipped??0,cacheSkipReasons:Object.fromEntries(Object.entries(row.counters.skipReasons??{}).map(([name,value])=>[name,whole(value)]).filter(([,value])=>(value as number)>0))})),queued:table.queued,executing:table.executing,offloadRejected:table.counters.offloadRejected,refused:table.counters.refused,retried:table.counters.retried,...table.refusals===undefined||table.refusals.length===0?{}:{refusals:table.refusals},...cacheFacts,...keys===undefined?{}:{keys},...treeCode===undefined?{}:{treeCode}};
}
