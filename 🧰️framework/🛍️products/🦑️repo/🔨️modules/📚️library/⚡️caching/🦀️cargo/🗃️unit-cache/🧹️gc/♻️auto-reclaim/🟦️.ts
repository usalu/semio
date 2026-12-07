import {execFile} from "node:child_process";
import {existsSync,lstatSync,readFileSync,writeFileSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import {createNativeImageKickPortV1,kickNativeImageV1,nativeImageKickIneffectiveTextV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts";
import {nativeImageBackingFilenameV1,nativeImageRootV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {claimHolderV1,sleepV1,tryClaimV1,type ClaimV1} from "../../🔒️lock/🟦️.ts";
import {cacheLedgerV1,cacheReclaimShareBytesV1} from "../../../../💾️storage/🧾️ledger/🟦️.ts";
import {gcNeedBytesV1,measureVolumeV1,unitBudgetBytesV1,type VolumeFactsV1} from "../🟦️.ts";
import {collectIncrementalV1,type IncrementalLockPortV1} from "../🌱️incremental/🟦️.ts";
import {collectTemporariesV1} from "../🗑️temporaries/🟦️.ts";
import {collectComponentRunsV1} from "../🧩️runs/🟦️.ts";
import {collectStaleTargetsV1} from "../🎯️targets/🟦️.ts";
import {compilerActiveAboveV1,compilerActiveInLaneV1,compilersActiveV1,type CompilerGuardPortsV1} from "../🛡️compilers/🟦️.ts";
import {collectUnitsV1,type ProfileLeasePortV1,type ProfileLivePortV1} from "../🧱️units/🟦️.ts";
import {fillRatesV1,fillReportV1,readFillSamplesV1} from "../📈️fill/🟦️.ts";
import type {CargoGcControlV1} from "../📏️tree/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,messages=schema.definitions.Messages.const,GIB=1024**3;
/** 📐️ The authored policy of the automatic reclaim of the Rust compiler image.
 * @see ./🧬️schema/🔣️.json */
export const RUST_IMAGE_RECLAIM_POLICY_V1=policy;

/** 🔒️ Resolves the shared collector control directory on the backing volume, beyond the mounted image. */
export function rustImageReclaimDirectoryV1(unitRoot:string):string{
 const store=dirname(unitRoot);
 return join(dirname(store),policy.controlDirectory,basename(store));
}

/** 🔐️ Acquires the same backing-owned claim for foreground and automatic compiler-image reclamation. */
export function tryClaimRustImageReclaimV1(unitRoot:string,claim=tryClaimV1):ClaimV1|undefined{
 const directory=rustImageReclaimDirectoryV1(unitRoot),control=dirname(directory);
 for(const path of [control,directory]){
  const row=lstatSync(path,{throwIfNoEntry:false});
  if(row!==undefined&&!row.isDirectory())throw Error("Plain Rust image reclaim control directory required");
 }
 return claim(directory,policy.claim);
}

/** 🚰️ The free space below which the image is reclaimed and the free space the reclaim works up to. */
export type RustImageReclaimRuleV1=Readonly<{softAvailableBytes:number;targetAvailableBytes:number}>;
/** 🌱️ The held-unit ports of the collectors; tests replace them, production uses the compiler locks and build leases. */
export type RustImageHeldPortsV1=Readonly<{lock?:IncrementalLockPortV1;leases?:ProfileLeasePortV1;live?:ProfileLivePortV1}>;

/** 📜️ The soft and target available bytes the ledger declares for the Rust image (`cargo-store`) on an image of this volume: a share of the volume, because the images of the fleet differ in size. */
export function rustImageReclaimRuleV1(volumeBytes:number):RustImageReclaimRuleV1{
 const area=cacheLedgerV1().areas.find(row=>row.id==="cargo-store");
 if(area?.reclaimShare)return cacheReclaimShareBytesV1(area.reclaimShare,volumeBytes);
 if(area?.reclaim)return area.reclaim;
 throw Error("Rust image reclaim rule required in the cache ledger");
}

/** ⚖️ Whether the available space is below the soft threshold. Pure. */
export function autoReclaimDueV1(availableBytes:number,rule:RustImageReclaimRuleV1):boolean{return availableBytes<rule.softAvailableBytes;}

/** 🎯️ The bytes a due reclaim must free to reach the target, none while not due. Pure. */
export function autoReclaimDemandBytesV1(availableBytes:number,rule:RustImageReclaimRuleV1):number{return autoReclaimDueV1(availableBytes,rule)?Math.max(0,rule.targetAvailableBytes-availableBytes):0;}

function imageHasRoom(availableBytes:number,rule:RustImageReclaimRuleV1):boolean{return availableBytes>=rule.softAvailableBytes*policy.roomPercent/100;}
function stampStillFresh(stamp:number|undefined,at:number,availableBytes:number,rule:RustImageReclaimRuleV1):boolean{
 return stamp!==undefined&&at-stamp<(imageHasRoom(availableBytes,rule)?policy.roomyCooldownMilliseconds:policy.stillDueCooldownMilliseconds);
}

/** 💬️ One operator message with its placeholders filled. */
export function autoReclaimTextV1(kind:keyof typeof messages,parameters:Readonly<Record<string,string|number>>,language:"en"|"de"):string{return messages[kind][language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(parameters[name]??""));}

/** 🌱️ Collects (or, in a dry run, only reports) what the Rust image can give back, least recently used first: the compiler temporaries of the lanes (garbage nothing reads; the files untouched for the stale age always go, the younger ones only under need, a dry run always reports them all), then the Cargo incremental sessions, then the component runs a newer run supersedes, then the stale build units, then the target directories tickets left that no build has written to for a day. Lock-aware: a unit a running build holds is never removed. It frees the most of the pressure rule of the image, the machine quota and the demand, measured by `measure`. Returns the collectors’ total reported allocated bytes removed, or planned when dry-running. Shared by `repo cache gc` and the automatic reclaim. */
export async function collectRustImageV1(store:string,options:Readonly<{dryRun:boolean;language:"en"|"de";demandBytes:number;quotaBytes:number;unitBudgetBytes:number;measure:()=>VolumeFactsV1;control:(collector:string)=>CargoGcControlV1;write:(line:string)=>void;compilers?:CompilerGuardPortsV1}&RustImageHeldPortsV1>):Promise<number>{
 const{dryRun,measure,quotaBytes,demandBytes}=options,guard=options.compilers??{},laneActive=(lane:string)=>compilerActiveInLaneV1(store,lane,guard),pathActive=(path:string)=>compilerActiveAboveV1(store,path,guard),volume=measure(),need=Math.max(gcNeedBytesV1(volume.volumeBytes,volume.freeBytes),quotaBytes,demandBytes),report={language:options.language,write:options.write},held={lock:options.lock,leases:options.leases,live:options.live};
 const remaining=(planned:number):number=>{if(dryRun)return Math.max(0,need-planned);const now=measure(),gained=now.freeBytes-volume.freeBytes;return Math.max(gcNeedBytesV1(now.volumeBytes,now.freeBytes),quotaBytes-gained,demandBytes-gained,0);};
 const temporaries=await collectTemporariesV1(join(store,"u"),{dryRun,pressure:dryRun||need>0,needBytes:()=>need,satisfied:()=>measure().freeBytes-volume.freeBytes>=need,report,compilerActive:laneActive,...options.control("temporaries")});
 const afterTemporaries=dryRun?volume:measure(),needSessions=remaining(temporaries.freedBytes);
 const sessions=await collectIncrementalV1(store,{dryRun,volumeBytes:volume.volumeBytes,needBytes:()=>needSessions,satisfied:()=>needSessions>0&&measure().freeBytes-afterTemporaries.freeBytes>=needSessions,report,lock:held.lock,compilerActive:pathActive,...options.control("incremental")});
 const afterSessions=dryRun?volume:measure(),needRuns=remaining(temporaries.freedBytes+sessions.freedBytes);
 const runsKept=!dryRun&&compilersActiveV1(store,guard);
 if(runsKept)options.write(autoReclaimTextV1("runsKept",{},options.language));
 const runs=runsKept?{dryRun,total:0,removed:[],freedBytes:0,held:0,kept:0}:await collectComponentRunsV1(store,{dryRun,needBytes:()=>needRuns,satisfied:()=>{
  const current=measure();
  return afterSessions.unmeasured||current.unmeasured?undefined:current.freeBytes-afterSessions.freeBytes>=needRuns;
 },report,...options.control("runs")});
 const afterRuns=dryRun?volume:measure(),needUnits=remaining(temporaries.freedBytes+sessions.freedBytes+runs.freedBytes);
 const units=await collectUnitsV1(store,{dryRun,needBytes:()=>needUnits,budgetBytes:options.unitBudgetBytes,satisfied:()=>needUnits>0&&measure().freeBytes-afterRuns.freeBytes>=needUnits,report,...held,...options.control("units")});
 const afterUnits=dryRun?volume:measure(),needTargets=remaining(temporaries.freedBytes+sessions.freedBytes+runs.freedBytes+units.freedBytes);
 const targets=needTargets>0?await collectStaleTargetsV1(store,{dryRun,needBytes:()=>needTargets,satisfied:()=>measure().freeBytes-afterUnits.freeBytes>=needTargets,report,lock:held.lock,...options.control("targets")}):undefined;
 options.write(fillReportV1(fillRatesV1(readFillSamplesV1(join(store,"u")),Date.now()),measure().freeBytes,options.language));
 return temporaries.freedBytes+sessions.freedBytes+runs.freedBytes+units.freedBytes+(targets?.freedBytes??0);
}

/** 🏁️ How one request ended: nothing to do, space reclaimed, nothing reclaimable (all held), another agent's reclaim finished meanwhile, a recent reclaim that left the image due still cooling (across processes), or the wait for another command's reclaim ended because the image has room or the wait limit was reached (`proceeded`: the build goes on without the reclaim, a full image is relieved by the retry on ENOSPC). */
export type RustImageReclaimResultV1=Readonly<{outcome:"not-due"|"reclaimed"|"nothing"|"joined"|"cooling"|"proceeded";availableBytes:number;freedBytes:number}>;
/** 🔌️ What a request needs from outside the module. */
export type RustImageReclaimRequestV1=Readonly<{
 root:string;capacityBytes:number;rule:RustImageReclaimRuleV1|((volumeBytes:number)=>RustImageReclaimRuleV1);language:"en"|"de";report:(line:string)=>void;signal?:AbortSignal;
 measure?:(root:string,capacityBytes:number)=>VolumeFactsV1;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;
 claim?:(directory:string,name:string)=>ClaimV1|undefined;holder?:(directory:string,name:string)=>Readonly<{pid:number;startMs:number;atMs:number;command?:string}>|undefined;
 collect?:(request:Readonly<{store:string;demandBytes:number;signal:AbortSignal;language:"en"|"de";progress:(stage:string,done:number,total:number)=>void;report:(line:string)=>void}>&RustImageHeldPortsV1)=>Promise<number>;
 kick?:(request:Readonly<{signal:AbortSignal}>)=>Promise<void>;
}&RustImageHeldPortsV1>;

/** 🪪️ The phase the claim holder publishes (`<locks>/rust-image-reclaim.phase`) so a waiter can name it; `undefined` while none is readable. */
export function readReclaimPhaseV1(locks:string):Readonly<{pid:number;phase:string;atMs:number}>|undefined{try{const row=JSON.parse(readFileSync(join(locks,policy.phaseFile),"utf8")) as {pid?:unknown;phase?:unknown;atMs?:unknown};return typeof row.pid==="number"&&typeof row.phase==="string"&&typeof row.atMs==="number"?{pid:row.pid,phase:row.phase,atMs:row.atMs}:undefined;}catch{return undefined;}}
function writeReclaimPhaseV1(locks:string,phase:string,atMs:number):void{try{writeFileSync(join(locks,policy.phaseFile),JSON.stringify({pid:process.pid,phase,atMs}));}catch{}}
/** ⏲️ When the last reclaim that left the image due ended (`<locks>/rust-image-reclaim.stamp`): within `stillDueCooldownMilliseconds` of it no process starts another reclaim, so the holder cannot take the claim again and again while every waiter starves; `undefined` when none is recorded. */
export function readReclaimStampV1(locks:string):number|undefined{try{const at=Number(readFileSync(join(locks,policy.stampFile),"utf8"));return Number.isFinite(at)?at:undefined;}catch{return undefined;}}
function writeReclaimStampV1(locks:string,atMs:number|undefined):void{try{writeFileSync(join(locks,policy.stampFile),atMs===undefined?"":String(atMs));}catch{}}

type FlightV1={promise:Promise<RustImageReclaimResultV1>;controller:AbortController;refs:number};
const flights=new Map<string,FlightV1>(),cooling=new Map<string,number>(),gib=(bytes:number):string=>(bytes/GIB).toFixed(1);

async function runFlight(options:RustImageReclaimRequestV1,signal:AbortSignal):Promise<RustImageReclaimResultV1>{
 const measure=options.measure??measureVolumeV1,now=options.now??Date.now,sleep=options.sleep??sleepV1,{language}=options,store=dirname(options.root);
 const read=():VolumeFactsV1=>measure(options.root,options.capacityBytes),text=(kind:keyof typeof messages,facts:Readonly<Record<string,string|number>>)=>autoReclaimTextV1(kind,{soft:gib(rule.softAvailableBytes),target:gib(rule.targetAvailableBytes),...facts},language);
 const first=read();
 let rule:RustImageReclaimRuleV1=typeof options.rule==="function"?{softAvailableBytes:0,targetAvailableBytes:1}:options.rule;
 if(!first.unmeasured&&typeof options.rule==="function")rule=options.rule(first.volumeBytes);
 if(first.unmeasured||!autoReclaimDueV1(first.freeBytes,rule))return{outcome:"not-due",availableBytes:first.freeBytes,freedBytes:0};
 const key=options.root,cooled=cooling.get(key),locks=rustImageReclaimDirectoryV1(options.root),stamped=readReclaimStampV1(locks);
 if(cooled!==undefined&&now()-cooled<policy.cooldownMilliseconds||stampStillFresh(stamped,now(),first.freeBytes,rule))return{outcome:"cooling",availableBytes:first.freeBytes,freedBytes:0};
 options.report(text("due",{free:gib(first.freeBytes)}));
 let claim:ClaimV1|undefined,announced=false;
 const proceeded=(reason:"reasonRoom"|"reasonTimeout",freeBytes:number):RustImageReclaimResultV1=>{options.report(text("proceeding",{reason:autoReclaimTextV1(reason,{},language),free:gib(freeBytes)}));return{outcome:"proceeded",availableBytes:freeBytes,freedBytes:0};};
 try{
  const waitStart=now();let lastWaiting=-Infinity;
  for(;;){
   signal.throwIfAborted();
   claim=tryClaimRustImageReclaimV1(options.root,options.claim);
   if(claim)break;
   const waited=now()-waitStart,current=read();
   if(!announced||now()-lastWaiting>=policy.progressMilliseconds){
    announced=true;lastWaiting=now();const holder=(options.holder??claimHolderV1)(locks,policy.claim),phase=readReclaimPhaseV1(locks);
    options.report(text("waiting",{holder:holder?.command?.split(" ").slice(1,3).join(" ")||"?",pid:holder?.pid??phase?.pid??"?",phase:phase?.phase??"?",held:Math.round((now()-(phase?.atMs??holder?.atMs??now()))/1000),waited:Math.round(waited/1000),maximum:Math.round(policy.joinMaximumMilliseconds/1000),free:gib(current.freeBytes)}));
   }
   if(imageHasRoom(current.freeBytes,rule))return proceeded("reasonRoom",current.freeBytes);
   if(waited>=policy.joinMaximumMilliseconds)return proceeded("reasonTimeout",current.freeBytes);
   await sleep(policy.joinPollMilliseconds,signal);
   const meanwhile=read();
   if(!autoReclaimDueV1(meanwhile.freeBytes,rule))return{outcome:"joined",availableBytes:meanwhile.freeBytes,freedBytes:0};
  }
  const before=read();
  if(!autoReclaimDueV1(before.freeBytes,rule))return{outcome:announced?"joined":"not-due",availableBytes:before.freeBytes,freedBytes:0};
  signal.throwIfAborted();
  const completed=readReclaimStampV1(locks);
  if(stampStillFresh(completed,now(),before.freeBytes,rule))return{outcome:"cooling",availableBytes:before.freeBytes,freedBytes:0};
  let lastProgress=-Infinity;
  const progress=(stage:string,done:number,total:number)=>{const at=now();writeReclaimPhaseV1(locks,stage,at);if(at-lastProgress<policy.progressMilliseconds)return;lastProgress=at;options.report(text("progress",{stage,done,total}));};
  const demandBytes=autoReclaimDemandBytesV1(before.freeBytes,rule);
  const logicalFreedBytes=await(options.collect??defaultCollect(options))({store,demandBytes,signal,language,progress,report:options.report,lock:options.lock,leases:options.leases,live:options.live});
  signal.throwIfAborted();
  if(logicalFreedBytes>0){
   writeReclaimPhaseV1(locks,"kick",now());
   try{await(options.kick??defaultKick(options))({signal});}catch(error){signal.throwIfAborted();void error;}
  }
  const after=read(),freedBytes=Math.max(0,after.freeBytes-before.freeBytes);
  writeReclaimStampV1(locks,autoReclaimDueV1(after.freeBytes,rule)?now():undefined);
  if(freedBytes>0){cooling.delete(key);options.report(text("done",{freed:gib(freedBytes),free:gib(after.freeBytes)}));}
  else{cooling.set(key,now());options.report(text("nothing",{free:gib(after.freeBytes)}));}
  return{outcome:freedBytes>0?"reclaimed":"nothing",availableBytes:after.freeBytes,freedBytes};
 }catch(error){
  if(signal.aborted)options.report(text("cancelled",{}));
  throw error;
 }finally{claim?.release();}
}

/** 👟️ Returns the blocks the collection freed inside the mounted image to the host while builds still run: the host free space, which caps the honest available space, only grows once the image gives its freed blocks back. A root that is not inside a mounted image, a platform without an in-place return (Windows) and any failure leave the collection as it was.
 * @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts */
const warned=new Set<string>();
function defaultKick(options:RustImageReclaimRequestV1):NonNullable<RustImageReclaimRequestV1["kick"]>{
 return async request=>{
  for(let at=options.root,parent=dirname(at);parent!==at;at=parent,parent=dirname(at)){
   const image=join(parent,nativeImageBackingFilenameV1());
   if(!existsSync(image)||nativeImageRootV1(parent)!==at)continue;
   const run=(program:string,args:readonly string[])=>new Promise<string>((resolve,reject)=>execFile(program,[...args],{windowsHide:true,env:{PATH:"/usr/bin:/bin:/usr/sbin:/sbin",LANG:"C",LC_ALL:"C"},maxBuffer:1048576,signal:request.signal},(error,stdout)=>error?reject(error):resolve(stdout)));
   const port=createNativeImageKickPortV1(process.platform,{image,mountPoint:at,run});
   if(port!==null){
    const result=await kickNativeImageV1(port,{check:()=>request.signal.throwIfAborted()});
    if(!result.effective&&!warned.has(image)){warned.add(image);const values={image,returned:gib(result.canaryReturnedBytes??0)+" GiB",written:gib(result.canaryBytes??0)+" GiB"};options.report(nativeImageKickIneffectiveTextV1(options.language,values));}
   }
   return;
  }
 };
}

function defaultCollect(options:RustImageReclaimRequestV1):NonNullable<RustImageReclaimRequestV1["collect"]>{
 const measure=options.measure??measureVolumeV1;
 return request=>collectRustImageV1(request.store,{dryRun:false,language:request.language,demandBytes:request.demandBytes,quotaBytes:0,unitBudgetBytes:unitBudgetBytesV1(options.capacityBytes),measure:()=>measure(options.root,options.capacityBytes),lock:request.lock,leases:request.leases,live:request.live,write:request.report,control:collector=>({signal:request.signal,progress:(done,total,phase)=>request.progress(collector+":"+phase,done,total)})});
}

/** 🚰️ Reclaims the Rust image once when its available space fell below the soft threshold of the ledger. Single-flight everywhere: concurrent requests in this process share one reclaim, and across agents the cross-process claim `repo cache gc` takes too lets one reclaim run while the others wait for it and stop as soon as the space is back above the threshold. Collection is lock-aware (never a unit a running build holds), reports bilingual progress, and cancels only when every requester has cancelled. A reclaim that freed nothing cools for a few seconds instead of rescanning at every admission. A request whose root is not a unit cache root `u` is not due. */
export function requestRustImageReclaimV1(options:RustImageReclaimRequestV1):Promise<RustImageReclaimResultV1>{
 if(basename(options.root)!=="u")return Promise.resolve({outcome:"not-due",availableBytes:0,freedBytes:0});
 const key=options.root,signal=options.signal;
 let flight=flights.get(key);
 if(flight)options.report(autoReclaimTextV1("joined",{free:gib((options.measure??measureVolumeV1)(options.root,options.capacityBytes).freeBytes)},options.language));
 else{
  const controller=new AbortController(),created:FlightV1={controller,refs:0,promise:undefined as never};
  created.promise=runFlight(options,controller.signal).finally(()=>{if(flights.get(key)===created)flights.delete(key);});
  flights.set(key,created);flight=created;
 }
 const mine=flight;mine.refs++;
 return new Promise((resolve,reject)=>{
  let settled=false;
  const leave=()=>{settled=true;signal?.removeEventListener("abort",abort);if(--mine.refs===0)mine.controller.abort(new DOMException("reclaim cancelled","AbortError"));};
  const abort=()=>{if(!settled){leave();reject(signal!.reason);}};
  if(signal?.aborted){abort();return;}
  signal?.addEventListener("abort",abort,{once:true});
  mine.promise.then(value=>{if(!settled){leave();resolve(value);}},error=>{if(!settled){leave();reject(error);}});
 });
}

