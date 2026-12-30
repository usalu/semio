import {casStoredV1} from "../🗜️packed/🟦️.ts";
import {createHash} from "node:crypto";
import {readLastCasGuardDiagnosticV1,recordCasGuardDiagnosticV1} from "./📋️diagnostics/🟦️.ts";
import {lstat,stat} from "node:fs/promises";
import {homedir} from "node:os";
import {join,resolve} from "node:path";
import {isDiskFullV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/💽️disk-full/🟦️.ts";
import {refuseLowSpaceV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/💽️disk/🟦️.ts";
import {casHostAreasV1} from "../📂️areas/🟦️.ts";
import {CAS_ADMISSION_V1,casAdmitVerdictV1,casControlWriteV1,casEvictableBytesV1,casUsageStaleV1,casWriteReserveBytesV1} from "../⚖️budget/🟦️.ts";
import {collectCasSlicesV1} from "../✂️slice/🟦️.ts";
import {casSettledWithinV1} from "../🪩️settled/🟦️.ts";
import {collectCasV1,readCasCensusV1,readCasUsageHintV1,recordCasMeasurementV1,type CasCensusV1,type CasAreaSourceV1,type CasCollectionV1,type CasUsageHintV1} from "../🧹️collector/🟦️.ts";
import {casPartitionNeedBytesV1,casPartitionPolicyForV1,casProportionalCapBytesV1,casRefusalCapBytesV1,casReserveBytesV1,casPartitionUsedFractionV1,casRoleHolderV1,decideCasEnforcementV1,measureCasPartitionV1,type CasEnforcementDecisionV1,type CasPartitionV1} from "../🌡️partition/🟦️.ts";
import {CAS_POLICY_V1,requireCasPolicyV1,type CasPolicyV1} from "../🧬️schema/🟦️.ts";
import {casPinnedBytesSinceV1,compactCasTransientsV1,stampCasTransientsV1} from "../📌️pins/🟦️.ts";
import {casUsageV1} from "../🗃️store/📏️usage/🟦️.ts";
import type {CasMeasuredV1} from "../📏️space/🟦️.ts";
import {casTextV1} from "../🧬️schema/🟦️.ts";
import {casNextSweepStepV1} from "../🪜️sweep-step/🟦️.ts";
import {createCasWatermarkSlotV1,createCasWatermarkV1,type CasWatermarkFactsV1,type CasWatermarkSlotV1,type CasWatermarkV1} from "../🔔️watermark/🟦️.ts";
import {casRestAfterPassV1,casRestsV1,type CasRestFactsV1,type CasRestV1} from "../💤️fruitless-rest/🟦️.ts";

/** 🔌️ What a guard touches, replaceable by tests: the clock, the partition measurement (`undefined` is "not measurable"), the collection and the scan of the store. */
export type CasGuardPortsV1=Readonly<{
 now?():number;home?:string;refuseOverCap?:boolean;sweeper?:typeof collectCasV1;
 report?(facts:Readonly<{partition:string;usedFraction:number}>):void;
 partition?(root:string):CasPartitionV1|undefined;
 collect?(request:Readonly<{root:string;policy:CasPolicyV1;partition:CasPartitionV1|undefined;usedBytes?:number;incomingBytes?:number;signal?:AbortSignal}>):Promise<CasCollectionV1>;
 usage?(root:string):Promise<number|CasMeasuredV1>;
 relieve?(request:Readonly<{root:string;targetFreeBytes:number;freeBytes:number;signal?:AbortSignal}>):Promise<void>;
 evicting?(line:string):void;
 pinnedSince?:typeof casPinnedBytesSinceV1;
 offload?(request:CasHostCollectionRequestV1,completedAutomatic:(hint:CasUsageHintV1)=>void):Promise<CasCollectionV1>;
}>;
/** 🧹️ What one collection of the host store is told: the root, the home whose declared areas are collected with it, the policy and the partition it is judged by, whether it is the incremental background pass (`guard-background`) or the one a write waits for (`guard-admission`), the bytes about to arrive that it was called for (they count towards the marks), and the signal that ends it. Plain data, so it crosses into a maintenance child (`🌐️remote-execution/🛰️sidecar/🗄️cache/🧒️maintenance`). */
export type CasHostCollectionRequestV1=Readonly<{root:string;home:string;policy:CasPolicyV1;partition:CasPartitionV1|undefined;automatic:boolean;usedBytes?:number;incomingBytes?:number;signal?:AbortSignal}>;

/** 🧹️ Runs one collection of the host store in this process (an automatic one of the cache host, which takes 10 to 20 GB an hour from the fleet, is a run of short slices from a cursor, `collectCasSlicesV1`; every other is one walk): the host areas of the home are collected with the store, an automatic pass that finished a scan of its scope reports the usage hint through `completedAutomatic`. The guard calls it itself, or a maintenance child calls it for the guard (`offload`), so the walk never runs on the event loop of a server. */
export async function casCollectHostV1(request:CasHostCollectionRequestV1&Readonly<{now?():number}>,completedAutomatic:(hint:CasUsageHintV1)=>void=()=>undefined):Promise<CasCollectionV1>{
 if(request.automatic&&request.partition?.role==="cache-host"&&request.policy.sliceMilliseconds>0)return collectCasSlicesV1({root:request.root,policy:request.policy,...request.incomingBytes===undefined?{}:{incomingBytes:request.incomingBytes},...request.usedBytes===undefined?{}:{usedBytes:request.usedBytes},...request.partition===undefined?{}:{partition:request.partition},...request.signal===undefined?{}:{signal:request.signal},...request.now===undefined?{}:{now:request.now}});
 const {areas,known}=await hostAreasV1(request.home);
 return collectCasV1({root:request.root,policy:request.policy,incremental:request.automatic,role:request.automatic?"guard-background":"guard-admission",areas,partition:request.partition,incomingBytes:request.incomingBytes,signal:request.signal,now:request.now,
  ...request.automatic&&known&&request.policy.minAgeMs>0?{automaticScope:()=>automaticScopeV1(request.root,request.policy,request.partition,areas),completedAutomatic}:{}});
}

/** 🧯️ A write refused because the store stays over its cap after the bounded synchronous collection; the caller carries on without the cache. */
export class CasCapRefusalV1 extends Error{
 readonly usedBytes:number;readonly capBytes:number;readonly reserve?:Readonly<{role:string;reserveBytes:number;freeBytes:number}>;
 constructor(usedBytes:number,capBytes:number,reserve?:Readonly<{role:string;reserveBytes:number;freeBytes:number}>){
  const gib=(bytes:number):number=>Math.round(bytes/1073741824*100)/100,values={usedGib:gib(usedBytes),capGib:gib(capBytes),...reserve?{role:reserve.role,reserveGib:gib(reserve.reserveBytes),freeGib:gib(reserve.freeBytes)}:{}},key=reserve?"reserveRefused":"capRefused";
  super(casTextV1(key,"en",values)+" / "+casTextV1(key,"de",values));
  this.name="CasCapRefusalV1";this.usedBytes=usedBytes;this.capBytes=capBytes;if(reserve)this.reserve=reserve;
 }
}
/** ♻️ A collection a successor takes up: why (the last recorded one was cut short, or a mark is passed) and the running collection. */
export type CasTakeUpV1=Readonly<{reason:"cut-short"|"mark";usedBytes:number|undefined;incomingBytes:number;collection:Promise<CasCollectionV1|undefined>}>;
/** 🚦️ The admission of one store root: judges a write or an adoption before it adds to the partition, counts what this process added, and runs the collection that keeps the cap and the partition watermarks, telling it the bytes about to arrive. `takeUp` is the one question of a process that takes over: it starts a collection, with the bytes it was called for, when the last recorded one was cut short, or when a mark is passed, unless this process already collects or collected. */
export type CasGuardV1=Readonly<{
 settle():Promise<void>;
 admit(incomingBytes:number,signal?:AbortSignal,transient?:boolean,besideBytes?:number):Promise<CasEnforcementDecisionV1>;
 admitSync(incomingBytes:number):CasEnforcementDecisionV1;
 account(bytes:number):void;
 remeasure(signal?:AbortSignal):Promise<void>;
 relieve(error:unknown):void;
 enforce(signal?:AbortSignal):Promise<CasCollectionV1|undefined>;
 sweep(signal?:AbortSignal,stepBytes?:number):Promise<CasCollectionV1|undefined>;
 watermark:CasWatermarkV1;
 takeUp(signal?:AbortSignal):Promise<CasTakeUpV1|undefined>;
}>;

type FlightV1={owner:object;scope:string;automatic:boolean;task:Promise<CasCollectionV1|undefined>};
type StateV1={freedSeen?:number;base?:number;admitted:number;hintAt?:number;checkedAt?:number;hint?:CasUsageHintV1;checking?:Promise<void>;scope?:{key:string;task:Promise<string|undefined>};critical?:CasUsageHintV1;running?:FlightV1;direct?:FlightV1;measuring?:Promise<CasMeasuredV1>;sweptAtMs?:number;evictingToldMs?:number;background?:Promise<void>;criticalBackground?:Promise<void>;collected?:boolean;sweeping?:Promise<CasCollectionV1|undefined>;sweep?:Promise<CasCollectionV1|undefined>;watermark?:CasWatermarkSlotV1;pinned?:PinnedV1};
/** 📌️ The one measurement of the bytes pinned since a census that every write of a root shares: the figure (`bytes`, counted at most up to `limit`), the census it belongs to, when it was taken and the walk that replaces it. */
type PinnedV1={census:number;atMs:number;limit:number;bytes?:number;flight?:Readonly<{startedMs:number;task:Promise<void>}>};
const nativeCollector={};
const states=new Map<string,StateV1>();
const stateOf=(root:string):StateV1=>{let state=states.get(root);if(!state){state={admitted:0};states.set(root,state);}return state;};

const partitionScopeV1=(policy:CasPolicyV1,partition:CasPartitionV1|undefined):readonly unknown[]=>partition===undefined?[]:[partition.partition,partition.totalBytes,casPartitionNeedBytesV1(partition,policy)>0,casPartitionUsedFractionV1(partition)>=policy.partition.criticalUsedFraction];
const policyScopeV1=(policy:CasPolicyV1):readonly unknown[]=>[policy.version,policy.capBytes,policy.highWatermark,policy.lowWatermark,policy.minAgeMs,policy.fanOutHexLength,policy.partition.highUsedFraction,policy.partition.lowUsedFraction,policy.partition.criticalUsedFraction,policy.leaseMaxMs,policy.touchGranularityMs,policy.temporaryMaxAgeMs,policy.ledgerQuietMs,policy.lockStaleMs,policy.progressMs,policy.checkEvery,policy.areas.map(row=>[row.id,row.capBytes,row.maxAgeMs])];
const directoryScopeV1=async(path:string):Promise<readonly string[]|null|undefined>=>{
 try{const info=await stat(path,{bigint:true});return info.isDirectory()&&info.ino!==0n?[String(info.dev),String(info.ino)]:undefined;}
 catch(error){return ["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException)?.code??"")?null:undefined;}
};
const hostAreasV1=async(home:string):Promise<{areas:readonly CasAreaSourceV1[];known:boolean}>=>{
 let known=true;const areas=await casHostAreasV1(home,()=>{known=false;});return{areas,known};
};
async function automaticScopeV1(root:string,policy:CasPolicyV1,partition:CasPartitionV1|undefined,areas:readonly CasAreaSourceV1[]):Promise<string|undefined>{
 const owner=await directoryScopeV1(root);if(!owner)return undefined;
 const digest=createHash("sha256").update(JSON.stringify(["cas-automatic-v1",resolve(root),owner,policyScopeV1(policy),partitionScopeV1(policy,partition)]));
 for(const area of areas){
  const identity=await directoryScopeV1(area.directory);if(identity===undefined)return undefined;
  digest.update(JSON.stringify([area.id,resolve(area.directory),identity,area.skip?.source??null,area.skip?.flags??null]));
 }
 return digest.digest("hex");
}

/** ⏱️ A timer that can be stopped without keeping the process alive. */
const delay=(milliseconds:number):{done:Promise<undefined>;stop():void}=>{
 let timer:ReturnType<typeof setTimeout>|undefined;
 const done=new Promise<undefined>(accept=>{timer=setTimeout(()=>accept(undefined),milliseconds);timer.unref?.();});
 return{done,stop:()=>clearTimeout(timer)};
};

/** ⏳️ Lets a writer stop waiting when its own signal fires while the shared collection it waited for goes on: a collection of a large store takes longer than one write may wait, and a scan cancelled by every timed-out write would never finish. */
const within=<T>(task:Promise<T>,signal?:AbortSignal):Promise<T>=>signal===undefined?task:new Promise<T>((accept,reject)=>{
 if(signal.aborted){reject(signal.reason);return;}
 const stop=()=>reject(signal.reason);
 signal.addEventListener("abort",stop,{once:true});
 task.then(value=>{signal.removeEventListener("abort",stop);accept(value);},error=>{signal.removeEventListener("abort",stop);reject(error);});
});

/** 🧑‍🏭️ The living cache host of a store when it is another process: it alone cleans up, by the rules it runs, so a process that kept older rules removes nothing from the store of a running cache. */
export function casForeignHostV1(root:string,now:number=Date.now()):Readonly<{pid:number}>|undefined{
 const holder=casRoleHolderV1(root,"cache-host",now);
 return holder===undefined||holder.pid===process.pid?undefined:{pid:holder.pid};
}

const HOST_RELIEF_POLL=1000;
const NOTHING_COLLECTED=Object.freeze({partial:false,dryRun:false,scanned:0,evicted:0,freedBytes:0,busy:0,skipped:0,totals:Object.freeze({totalBytes:0,protectedBytes:0,candidateBytes:0,plannedBytes:0,keptBytes:0,shortfallBytes:0,capShortfallBytes:0,partitionShortfallBytes:0,needBytes:0}),byReason:Object.freeze({age:0,area:0,host:0})});

/** 🚦️ Guards writes and shares one running collection per store root. While another living process plays the cache host of the store (`casForeignHostV1`) it collects and sweeps nothing itself: a write that waits for relief gives the host `lockWaitMs` to bring it. A host that lives but brings none in that time while the partition stays critical counts as hanging, and the process collects itself, so a stalled cache never stalls the writers. Only completed scans of the relevant scope give cooldown credit. A critical write waits for relief or receives the low-space refusal. High watermarks start background work. Reserve rule: a write that would leave less than the hard free-space reserve of the partition, transient inputs included (they see it `transientReserveBytes` lower, and that line holds for them whatever the store itself holds), is admitted only after the shared unreferenced sweep (expired inputs and data nobody references; never a held, pinned, leased or linked object) freed enough to keep the reserve, else it is refused: below the reserve the store never grows and never evicts a held entry to make room. @see ../🌡️partition/🟦️.ts */
export function createCasGuardV1(options:Readonly<{root:string;policy?:CasPolicyV1}&CasGuardPortsV1>):CasGuardV1{
 const root=options.root,policy=requireCasPolicyV1(options.policy??CAS_POLICY_V1),now=options.now??Date.now,home=options.home??homedir(),state=stateOf(root);
 const measure=options.partition??measureCasPartitionV1,usage=options.usage??casUsageV1;
 const owner=options.collect===undefined?nativeCollector:{};
 let customCompletion:{scope:string;atMs:number}|undefined;
 const fresh=(atMs:number,at=now()):boolean=>atMs<=at&&at-atMs<policy.minAgeMs;
 const quoteScope=(quote:ReturnType<typeof decide>):string=>JSON.stringify([home,policyScopeV1(quote.effective),partitionScopeV1(quote.effective,quote.partition),quote.decision.reason]);
 const collect=async(request:Parameters<NonNullable<CasGuardPortsV1["collect"]>>[0],automatic:boolean,completedAutomatic:(hint:CasUsageHintV1)=>void)=>{
  if(options.collect!==undefined)return options.collect(request);
  const foreign=casForeignHostV1(root);
  if(foreign!==undefined){
   const until=Date.now()+policy.lockWaitMs,critical=():boolean=>{const partition=measure(root);return partition!==undefined&&decideCasEnforcementV1({policy:request.policy,storeBytes:request.usedBytes,incomingBytes:request.incomingBytes??0,partition,collected:false}).reason==="partition-critical";};
   while(Date.now()<until&&request.signal?.aborted!==true&&critical()){const pause=delay(Math.min(HOST_RELIEF_POLL,until-Date.now()));try{await pause.done;}finally{pause.stop();}}
   if(request.signal?.aborted===true||!critical())return{status:"locked" as const,...NOTHING_COLLECTED,lockedBy:{pid:foreign.pid,beatMs:0,role:"cache-host"}};
  }
  const host:CasHostCollectionRequestV1={root,home,policy:request.policy,partition:request.partition,automatic,...request.usedBytes===undefined?{}:{usedBytes:request.usedBytes},...request.incomingBytes===undefined?{}:{incomingBytes:request.incomingBytes},...request.signal===undefined?{}:{signal:request.signal}};
  return options.offload===undefined?casCollectHostV1({...host,now},completedAutomatic):options.offload(host,completedAutomatic);
 };
 const run=(quote:ReturnType<typeof decide>,signal?:AbortSignal,automatic=true):FlightV1=>{
  if(state.running!==undefined)return state.running;
  const scope=quoteScope(quote),critical=quote.decision.reason==="partition-critical";
  const task=Promise.resolve().then(async()=>{
   let stamp:CasUsageHintV1|undefined;
   const record=(result?:CasCollectionV1,error?:unknown)=>{try{recordCasGuardDiagnosticV1(root,{...error===undefined?{}:{cause:String((error as Error)?.message??error)},atMs:now(),trigger:quote.decision.reason,action:quote.decision.action,role:quote.partition?.role??(quote.partition?policy.sizing.defaultRole:null),incomingBytes:quote.incomingBytes,usedBytes:quote.storeBytesNow??null,capBytes:quote.effective.capBytes,proportionalCapBytes:quote.partition?casProportionalCapBytesV1(policy,quote.partition,quote.storeBytesNow):null,freeBytes:quote.partition?.freeBytes??null,reserveBytes:quote.partition?casReserveBytesV1(policy,quote.partition):null,targetBytes:result?.status==="collected"?result.totals.needBytes:null,automatic,status:result?.status??"failed",freedBytes:result?.freedBytes??null,evictedEntries:result?.holders?.evictedEntries??null});}catch{}};
   let result:CasCollectionV1;try{result=await collect({root,policy:quote.effective,partition:quote.partition,...quote.storeBytesNow===undefined?{}:{usedBytes:quote.storeBytesNow},...quote.incomingBytes>0?{incomingBytes:quote.incomingBytes}:{},signal},automatic,hint=>{stamp=hint;});}catch(error){record(undefined,error);throw error;}
   record(result);
   if(result.status!=="locked")state.collected=true;
   if(result.status!=="locked"&&!result.partial&&!result.dryRun&&!result.lockless&&!signal?.aborted){
    state.checkedAt=undefined;
    if(automatic){
     if(options.collect!==undefined)customCompletion={scope,atMs:now()};
     else if(critical&&stamp!==undefined)state.critical=stamp;
    }
   }
   return result;
  }).catch(()=>undefined).finally(()=>{state.running=undefined;});
  return state.running={owner,scope,automatic,task};
 };
 const matches=(flight:FlightV1,scope:string):boolean=>flight.owner===owner&&flight.scope===scope;
 const direct=(signal?:AbortSignal):Promise<CasCollectionV1|undefined>=>{
  try{
   signal?.throwIfAborted();
   const quote=decide(bytes(),0),running=state.running;
   if(running===undefined)return run(quote,signal,false).task;
   const scope=quoteScope(quote);
   if(matches(running,scope))return running.task;
   if(state.direct!==undefined)return matches(state.direct,scope)?state.direct.task:Promise.resolve(undefined);
   const task=running.task.then(()=>{
    signal?.throwIfAborted();
    const current=decide(bytes(),0),next=state.running;
    if(next!==undefined&&!matches(next,quoteScope(current)))return undefined;
    return run(current,signal,false).task;
   }).catch(()=>undefined).finally(()=>{state.direct=undefined;});
   state.direct={owner,scope,automatic:false,task};
   return task;
  }catch{return Promise.resolve(undefined);}
 };
 const walk=():Promise<CasMeasuredV1>=>state.measuring??=usage(root).then(found=>{const measured=typeof found==="number"?{bytes:found}:found;state.base=measured.bytes;state.admitted=0;state.freedSeen=0;state.hintAt=now();return measured;}).finally(()=>{state.measuring=undefined;});
 const measureStore=():void=>{void walk().catch(()=>undefined);};
 const bytes=()=>state.base===undefined?undefined:state.base+state.admitted;
 const storeBytes=async():Promise<number|undefined>=>{
  const at=now();
  if(state.checking===undefined&&(state.checkedAt===undefined||at<state.checkedAt||at-state.checkedAt>=policy.touchGranularityMs)){
   state.checkedAt=at;state.scope=undefined;
   state.checking=readCasUsageHintV1(root).then(hint=>{
    const previous=state.hint;state.hint=hint;
    if(hint===undefined)return;
    const measuredAt=Math.min(hint.atMs,now());
    const freed=hint.freedBytes??0;
    if(state.hintAt===undefined||measuredAt>state.hintAt||measuredAt===state.hintAt&&previous?.atMs===hint.atMs&&previous.bytes+(previous.freedBytes??0)!==hint.bytes+freed){state.hintAt=measuredAt;state.base=hint.bytes;state.admitted=0;state.freedSeen=freed;}
    else if(measuredAt===state.hintAt&&freed>(state.freedSeen??0)&&state.base!==undefined){state.base=Math.max(0,state.base-(freed-(state.freedSeen??0)));state.freedSeen=freed;}
   }).finally(()=>{state.checking=undefined;});
  }
  if(state.checking!==undefined)await state.checking;
  return bytes();
 };
 const decide=(storeBytesNow:number|undefined,incomingBytes:number,besideBytes:number=0)=>{
  const measured=measure(root),effective=casPartitionPolicyForV1(policy,measured,storeBytesNow),partition=measured===undefined||besideBytes<=0?measured:{...measured,freeBytes:Math.max(0,measured.freeBytes-besideBytes)};
  return{partition,measured,effective,storeBytesNow,incomingBytes,besideBytes,decision:decideCasEnforcementV1({policy:effective,storeBytes:storeBytesNow,incomingBytes,partition,collected:false})};
 };
 const usableCompletion=(quote:ReturnType<typeof decide>,hint:CasUsageHintV1|undefined,at=now()):hint is CasUsageHintV1&{automaticScope:string}=>{
  if(!hint?.automaticScope||!fresh(hint.atMs,at))return false;
  switch(quote.decision.reason){
   case "cap-exceeded":return hint.bytes>quote.effective.capBytes;
   case "cap-high":return (bytes()??0)-hint.bytes<quote.effective.incrementBytes/2;
   case "partition-high":return casPartitionNeedBytesV1(quote.partition,quote.effective)>0;
   case "partition-critical":return state.critical?.atMs===hint.atMs&&state.critical.automaticScope===hint.automaticScope;
   default:return false;
  }
 };
 const locallyCovered=(quote:ReturnType<typeof decide>):boolean=>customCompletion!==undefined&&fresh(customCompletion.atMs)&&customCompletion.scope===quoteScope(quote);
 const verifyCompletion=async(quote:ReturnType<typeof decide>,incomingBytes:number,signal?:AbortSignal)=>{
  if(locallyCovered(quote))return {quote,covered:true};
  const hint=state.hint;if(!usableCompletion(quote,hint))return {quote,covered:false};
  const partitionKey=JSON.stringify(partitionScopeV1(quote.effective,quote.partition)),key=JSON.stringify([hint.automaticScope,home,policyScopeV1(quote.effective),partitionKey]);
  if(state.scope?.key!==key)state.scope={key,task:hostAreasV1(home).then(({areas,known})=>known?automaticScopeV1(root,quote.effective,quote.partition,areas):undefined)};
  const match=await state.scope.task===hint.automaticScope;
  signal?.throwIfAborted();
  const current=decide(bytes(),incomingBytes,quote.besideBytes);
  const covered=match&&state.hint===hint&&usableCompletion(quote,hint)&&current.decision.reason===quote.decision.reason&&JSON.stringify(partitionScopeV1(current.effective,current.partition))===partitionKey;
  return {quote:current,covered};
 };
 const refuse=(partition:CasPartitionV1|undefined):never=>{throw refuseLowSpaceV1({partition:partition?.partition??root,freeBytes:partition?.freeBytes??0,totalBytes:partition?.totalBytes??1,limitFraction:casPartitionPolicyForV1(policy,partition,undefined).partition.criticalUsedFraction});};
 const afterCollection=(quote:ReturnType<typeof decide>,incomingBytes:number)=>decideCasEnforcementV1({
  policy:quote.effective,storeBytes:bytes(),incomingBytes,partition:quote.partition,collected:true
 });
 const factsOf=(storeBytesNow:number|undefined):CasWatermarkFactsV1=>{
  const partition=measure(root),effective=casPartitionPolicyForV1(policy,partition,storeBytesNow);
  return{...storeBytesNow===undefined?{}:{storeBytes:storeBytesNow},capBytes:effective.capBytes,highWatermark:effective.highWatermark,...partition===undefined?{}:{freeBytes:partition.freeBytes,reserveBytes:casReserveBytesV1(policy,partition)}};
 };
 const knownBytes=():number|undefined=>casUsageStaleV1(state.hintAt,now())?undefined:bytes();
 const watermark=createCasWatermarkV1({policy,slot:state.watermark??=createCasWatermarkSlotV1(),ports:{
  now,peek:()=>factsOf(knownBytes()),
  facts:async()=>{await storeBytes();return factsOf(knownBytes());},
  sweep:async(signal,_need)=>{
   const result=await guard.sweep(signal,Number.POSITIVE_INFINITY),freed=result?.status==="collected"?result.freedBytes:0;
   state.checkedAt=undefined;if(state.base!==undefined&&freed>0)state.base=Math.max(0,state.base-freed);
   return freed;
  },
  collect:async signal=>{await direct(signal);},
  measure:()=>guard.remeasure()
 }});
 const pinnedSince=async(census:CasCensusV1,offered:number,signal?:AbortSignal):Promise<number>=>{
  const figure=state.pinned??={census:Number.NaN,atMs:0,limit:0},at=now();
  if(figure.flight===undefined&&(figure.census!==census.atMs||at-figure.atMs>=CAS_ADMISSION_V1.pinnedRefreshMilliseconds)){
   const known=new Set(census.holders.filter(holder=>holder.kind==="pin").map(holder=>holder.holder));
   const task=Promise.resolve().then(()=>(options.pinnedSince??casPinnedBytesSinceV1)(root,policy,census.atMs,known,at,offered)).catch(()=>offered).then(bytes=>{Object.assign(figure,{bytes,census:census.atMs,limit:offered,atMs:now()});delete figure.flight;});
   figure.flight={startedMs:at,task};
  }
  if(figure.bytes===undefined&&figure.flight!==undefined){
   const wait=delay(Math.max(0,figure.flight.startedMs+CAS_ADMISSION_V1.evictWaitMilliseconds-at));
   try{await within(casSettledWithinV1(figure.flight.task,wait.done),signal);}finally{wait.stop();}
  }
  return figure.bytes===undefined||figure.bytes>=figure.limit?offered:figure.bytes;
 };
 const admitting=async(incomingBytes:number,signal:AbortSignal|undefined,transient:boolean,besideBytes:number):Promise<CasEnforcementDecisionV1>=>{
   let triedCap=false,triedCritical=false,waitedForOtherScope=false,fullTried=false,attempts=0;const admitted=now(),left=():number=>Math.max(0,admitted+policy.admissionBudgetMs-now());
   for(;;){
    signal?.throwIfAborted();
    let quote=decide(await storeBytes(),incomingBytes,besideBytes),covered=false;
    signal?.throwIfAborted();
    if(quote.decision.action==="collect-now"&&!(quote.decision.reason==="partition-critical"?triedCritical:triedCap))
     ({quote,covered}=await verifyCompletion(quote,incomingBytes,signal));
    const {decision,partition}=quote;
    const reserveBytes=partition===undefined?0:casWriteReserveBytesV1(casReserveBytesV1(policy,partition),transient),intoReserve=partition!==undefined&&partition.freeBytes-incomingBytes<reserveBytes;
    const ceilingBytes=partition===undefined?quote.effective.capBytes:casRefusalCapBytesV1(policy,partition,quote.storeBytesNow),overCeiling=decision.reason==="cap-exceeded"&&(quote.storeBytesNow??0)+incomingBytes>ceilingBytes;
    if(options.refuseOverCap===true&&(overCeiling&&(!transient||intoReserve)||intoReserve&&(transient||decision.reason==="partition-high"))){
     if(options.collect===undefined&&partition!==undefined&&casControlWriteV1({freeBytes:partition.freeBytes,reserveBytes,incomingBytes})){
      state.sweeping??=guard.sweep(undefined,Number.POSITIVE_INFINITY).finally(()=>{state.sweeping=undefined;state.sweptAtMs=now();});
      return Object.freeze({action:"collect-background" as const,reason:decision.reason});
     }
     if(options.collect===undefined&&partition!==undefined){
      const census=await readCasCensusV1(root).catch(()=>undefined),usedBytes=bytes()??0,offered=casEvictableBytesV1(census,now(),state.sweptAtMs),pinned=offered>0&&census!==undefined?await pinnedSince(census,offered,signal):0,verdict=casAdmitVerdictV1({freeBytes:partition.freeBytes,reserveBytes,usedBytes,capBytes:ceilingBytes,incomingBytes,evictableBytes:Math.max(0,offered-pinned)});
      if(verdict.action==="admit-evict"){
       const sweeping=state.sweeping??=guard.sweep(undefined,Number.POSITIVE_INFINITY).finally(()=>{state.sweeping=undefined;state.sweptAtMs=now();});
       if(options.evicting!==undefined&&(state.evictingToldMs===undefined||now()-state.evictingToldMs>=60000)){
        state.evictingToldMs=now();const gib=(value:number):number=>Math.round(value/1073741824*100)/100,values={shortfallGib:gib(verdict.needBytes),usedGib:gib(usedBytes),capGib:gib(ceilingBytes),freeGib:gib(partition.freeBytes),reserveGib:gib(reserveBytes),evictableGib:gib(casEvictableBytesV1(census,now(),undefined))};
        options.evicting(casTextV1("admittedEvicting","en",values)+" / "+casTextV1("admittedEvicting","de",values));
       }
       const wait=delay(Math.min(left(),CAS_ADMISSION_V1.evictWaitMilliseconds));
       try{await within(casSettledWithinV1(sweeping,wait.done),signal);}finally{wait.stop();}
       return Object.freeze({action:"collect-background" as const,reason:decision.reason});
      }
     }
     if(fullTried||attempts>=3||left()===0||usableCompletion(quote,state.hint))throw new CasCapRefusalV1((bytes()??0)+incomingBytes,ceilingBytes,intoReserve?{role:partition!.role??policy.sizing.defaultRole,reserveBytes,freeBytes:partition!.freeBytes}:undefined);
     triedCap=true;attempts++;
     if(intoReserve&&options.collect===undefined){
      const sweeping=state.sweeping??=guard.sweep(undefined,Number.POSITIVE_INFINITY).finally(()=>{state.sweeping=undefined;}),budget=delay(left());
      try{fullTried=await within(casSettledWithinV1(sweeping,budget.done),signal);}finally{budget.stop();}
      continue;
     }
     const flight=run(quote,undefined,false);fullTried=!flight.automatic;
     const task=flight.task,budget=delay(left());
     try{await within(casSettledWithinV1(task,budget.done),signal);}finally{budget.stop();}
     continue;
    }
    if(decision.action==="collect-now"){
     const critical=decision.reason==="partition-critical";
     if((critical?triedCritical:triedCap)||covered)
      return critical?refuse(quote.measured):afterCollection(quote,incomingBytes);
     const running=state.running;
     if(running!==undefined&&(!running.automatic||!matches(running,quoteScope(quote)))){
      if(waitedForOtherScope)return critical?refuse(quote.measured):afterCollection(quote,incomingBytes);
      waitedForOtherScope=true;{const budget=delay(left());try{await within(casSettledWithinV1(running.task,budget.done),signal);}finally{budget.stop();}}continue;
     }
     if(critical)triedCritical=true;else triedCap=true;
     if(partition&&running===undefined)options.report?.({partition:partition.partition,usedFraction:casPartitionUsedFractionV1(partition,incomingBytes)});
     {const budget=delay(left());try{await within(casSettledWithinV1(run(quote).task,budget.done),signal);}finally{budget.stop();}}continue;
    }
    if(decision.action==="collect-background"){
     if(triedCap||triedCritical||locallyCovered(quote))return afterCollection(quote,incomingBytes);
     if(decision.reason==="cap-exceeded"&&usableCompletion(quote,state.hint)){const checked=await verifyCompletion(quote,incomingBytes,signal);if(checked.covered)return afterCollection(checked.quote,incomingBytes);if(checked.quote.decision.reason!=="cap-exceeded"){quote=checked.quote;continue;}}
     if(!usableCompletion(quote,state.hint))void run(quote);
     else state.background??=verifyCompletion(quote,incomingBytes).then(async next=>{
      if(!next.covered&&!signal?.aborted&&(next.quote.decision.action==="collect-now"||next.quote.decision.action==="collect-background"))await run(next.quote).task;
     }).finally(()=>{state.background=undefined;});
    }
    if(decision.action==="measure")measureStore();
    return decision;
   }
 };
 const guard:CasGuardV1={
  admit(incomingBytes,signal,transient=false,besideBytes=0){
   const admitted=admitting(incomingBytes,signal,transient,besideBytes);admitted.catch(()=>undefined);
   return within(admitted,signal);
  },
  admitSync(incomingBytes){
   const{decision,partition}=decide(bytes(),incomingBytes);
   if(decision.action==="collect-now"&&decision.reason==="partition-critical"){
    state.criticalBackground??=guard.admit(incomingBytes).then(()=>undefined,()=>undefined).finally(()=>{state.criticalBackground=undefined;});
    return refuse(partition);
   }
   if(decision.action==="collect-now"||decision.action==="collect-background"||decision.action==="measure"){
    state.background??=storeBytes().then(async bytesNow=>{
     const {quote,covered}=await verifyCompletion(decide(bytesNow,incomingBytes),incomingBytes);
     if(quote.decision.action==="measure")measureStore();
     else if(!covered&&(quote.decision.action==="collect-now"||quote.decision.action==="collect-background"))await run(quote).task;
    }).finally(()=>{state.background=undefined;});
   }
   return decision;
  },
  async settle(){await state.criticalBackground;await state.background;await state.direct?.task;await state.running?.task;await state.measuring;},
  account(bytes){state.admitted+=bytes;watermark.note(bytes);},
  remeasure:signal=>within(walk().then(async measured=>{state.checkedAt=now();await recordCasMeasurementV1(root,measured,now());}),signal),
  relieve(error){if(isDiskFullV1(error))void direct();},
  enforce:direct,
  watermark,
  async takeUp(signal){
   const usedBytes=await storeBytes(),last=await readLastCasGuardDiagnosticV1(root);
   signal?.throwIfAborted();
   if(state.running!==undefined||state.collected===true)return undefined;
   const cut=last?.status==="failed"?last:undefined,incomingBytes=cut?.incomingBytes??0,quote=decide(usedBytes,incomingBytes);
   if(!cut&&(quote.decision.reason==="fits"||quote.decision.reason==="unknown-usage"))return undefined;
   return Object.freeze({reason:cut?"cut-short" as const:"mark" as const,usedBytes,incomingBytes,collection:run(quote,signal).task});
  },
  sweep(signal,stepBytes=policy.sweepStepBytes){
   if(options.collect!==undefined||casForeignHostV1(root)!==undefined)return Promise.resolve(undefined);
   const flight=state.sweep??=Promise.resolve().then(()=>{
    const partition=measure(root),effective=casPartitionPolicyForV1(policy,partition,bytes());
    return (options.sweeper??collectCasV1)({root,policy:effective,role:"guard-sweep",areas:[],unreferencedOnly:true,unreferencedStepBytes:stepBytes,signal,now}).then(result=>{
     if(result.status==="collected"&&result.freedBytes>0)recordCasGuardDiagnosticV1(root,{atMs:now(),trigger:"unreferenced",action:"sweep",role:partition?.role??(partition?policy.sizing.defaultRole:null),incomingBytes:0,usedBytes:bytes()??null,capBytes:effective.capBytes,proportionalCapBytes:partition?casProportionalCapBytesV1(policy,partition,bytes()):null,freeBytes:partition?.freeBytes??null,reserveBytes:partition?casReserveBytesV1(policy,partition):null,targetBytes:null,automatic:true,status:result.status,freedBytes:result.freedBytes,evictedEntries:result.evicted});
     return result;
    });
   }).catch(()=>undefined).finally(()=>{state.sweep=undefined;});
   return signal===undefined?flight:within(flight,signal).catch(()=>undefined);
  },
 };
 return Object.freeze(guard);
}

/** ⏱️ One tick of the service that keeps the host store inside its cap and its partition inside its watermarks: it first runs one watermark cycle (`guard.watermark`: sweeps what nobody references and what expired, then collects, from the free space of the partition and the last usage figure, never waiting for a walk of the store), then measures the store again when its usage figure is old, within `watermarkStallMs`, so a slow walk never holds back the sweep; while the partition's free space is below the hard reserve it sweeps first, without a step bound and without the collection lock (the unreferenced pass never touches a held, pinned, leased or linked object), so a release build's writes never outrun it; it then measures the store itself only when no sweep left a usage hint within two sweep periods (a walk of the store is the most expensive read there is), then judges like a write of no bytes, so it collects (down to the low watermarks) only when the partition or the store is above its high watermark, measures a store without a usage hint, waits for what it started and honours the cancellation of the service. A partition that stays at its critical share after the collection raises the typed low-space refusal, which the service logs. Independent of every watermark it then sweeps (`guard.sweep`, every `sweepEveryMs`, at once again while a step freed its full `sweepStepBytes`): objects nobody references and expired transient inputs, older than the in-flight grace, go in bounded steps, never a held, pinned, leased or linked entry. */
export async function casEnforceTickV1(options:Readonly<{root:string;policy?:CasPolicyV1;signal?:AbortSignal;sweep?:boolean}&CasGuardPortsV1>):Promise<void>{
 const guard=createCasGuardV1(options),measure=():CasPartitionV1|undefined=>(options.partition??measureCasPartitionV1)(options.root);
 {
  const full=requireCasPolicyV1(options.policy??CAS_POLICY_V1),at=(options.now??Date.now)(),last=compactedAt.get(options.root);
  if(last===undefined||at<last||at-last>=full.sweepEveryMs){
   compactedAt.set(options.root,at);
   await compactCasTransientsV1(options.root,full,at,async digest=>await casStoredV1(join(options.root,"v1","o",digest.slice(0,full.fanOutHexLength),digest.slice(full.fanOutHexLength)))!==undefined,{maxReads:LEASE_COMPACTION_READS_V1,...options.signal===undefined?{}:{signal:options.signal}}).catch(()=>0);
  }
 }
 const reserving=requireCasPolicyV1(options.policy??CAS_POLICY_V1),nowMs=(options.now??Date.now)(),restFacts=(partition:CasPartitionV1|undefined):CasRestFactsV1|undefined=>partition===undefined?undefined:{nowMs,freeBytes:partition.freeBytes,reserveBytes:casReserveBytesV1(reserving,partition)};
 const opening=restFacts(measure()),resting=opening!==undefined&&casRestsV1(rests.get(options.root),opening);
 let freedBytes=0,passed=false;
 if(options.collect===undefined&&!resting){
  const outcome=await guard.watermark.tick();freedBytes+=outcome.sweptBytes;
  if(outcome.collected){const hint=await readCasUsageHintV1(options.root);if(hint!==undefined&&hint.atMs>=nowMs)freedBytes+=hint.freedBytes??0;}
  passed=outcome.verdict.reason==="volume-reserve";
 }
 {
  const early=options.usage===undefined?await readCasUsageHintV1(options.root):undefined,at=(options.now??Date.now)(),policy=requireCasPolicyV1(options.policy??CAS_POLICY_V1);
  if(early===undefined||at<early.atMs||at-early.atMs>policy.sweepEveryMs*2){const wait=delay(policy.watermarkStallMs);try{await Promise.race([guard.remeasure(options.signal),wait.done]);}finally{wait.stop();}}
 }
 let partition=measure();
 if(options.relieve!==undefined&&partition!==undefined){
  const full=requireCasPolicyV1(options.policy??CAS_POLICY_V1),target=Math.ceil(casReserveBytesV1(full,partition)*full.volumeReliefReserveFactor);
  if(partition.freeBytes<target){await options.relieve({root:options.root,targetFreeBytes:target,freeBytes:partition.freeBytes,...options.signal===undefined?{}:{signal:options.signal}}).catch(error=>{if(options.signal?.aborted)throw error;});partition=measure();}
 }
 if(options.sweep!==false&&!resting&&partition!==undefined&&partition.freeBytes<casReserveBytesV1(requireCasPolicyV1(options.policy??CAS_POLICY_V1),partition)){const result=await guard.sweep(options.signal,Number.POSITIVE_INFINITY);passed=true;if(result?.status==="collected")freedBytes+=result.freedBytes;sweepState.set(options.root,{atMs:(options.now??Date.now)(),more:false,...sweepState.get(options.root)?.stepBytes===undefined?{}:{stepBytes:sweepState.get(options.root)!.stepBytes!}});}
 const closing=restFacts(partition);
 if(closing===undefined||closing.freeBytes>=closing.reserveBytes)rests.delete(options.root);
 else if(passed){const rest=casRestAfterPassV1(rests.get(options.root),freedBytes,closing);if(rest===undefined)rests.delete(options.root);else rests.set(options.root,rest);}
 const policy=requireCasPolicyV1(options.policy??CAS_POLICY_V1),at=(options.now??Date.now)(),last=sweptAt.get(options.root);
 await guard.admit(0,options.signal);await guard.settle();
 if((last===undefined||at<last||at-last>=policy.transientLeaseMs)&&await stampCasTransientsV1(options.root)!==""){sweptAt.set(options.root,at);await guard.enforce(options.signal);await guard.settle();}
 const swept=sweepState.get(options.root);
 if(options.sweep!==false&&(swept===undefined||swept.more||at<swept.atMs||at-swept.atMs>=policy.sweepEveryMs)){
  const step=swept?.stepBytes??policy.sweepStepBytes,result=await guard.sweep(options.signal,step),next=casNextSweepStepV1(step,result!==undefined&&result.status==="collected"&&!result.partial?{freedBytes:result.freedBytes,complete:true}:undefined,policy.sweepStepBytes);
  if(result!==undefined&&result.status==="collected"&&closing!==undefined&&casRestAfterPassV1(undefined,result.freedBytes,closing)===undefined)rests.delete(options.root);
  sweepState.set(options.root,{atMs:at,more:result!==undefined&&result.status==="collected"&&!result.partial&&result.freedBytes>=step*0.9,stepBytes:next});
 }
}
const sweptAt=new Map<string,number>(),compactedAt=new Map<string,number>();

/** 🧹️ The most lease segments one tick reads to compact (segments that ended are removed without reading), so the lease log stays as small as the leases in force while a tick never holds the process. */
const LEASE_COMPACTION_READS_V1=4;
const sweepState=new Map<string,{atMs:number;more:boolean;stepBytes?:number}>();
/** 💤️ The rest of each root whose last full pass over a short volume freed nothing; the bounded pass of every minute goes on and ends it as soon as it frees something. @see ../💤️fruitless-rest/🟦️.ts */
const rests=new Map<string,CasRestV1>();

/** 🧪️ Forgets the shared state of every root; for tests that open many roots in one process. */
export const resetCasGuardsV1=():void=>{states.clear();sweptAt.clear();compactedAt.clear();sweepState.clear();rests.clear();};
