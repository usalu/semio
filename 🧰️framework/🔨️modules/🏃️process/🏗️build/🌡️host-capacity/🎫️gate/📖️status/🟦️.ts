import {realHostScheduleV1} from "../⏱️schedule/🟦️.ts";
import type {HostScheduleV1} from "../📋️contract/🟦️.ts";
import {concurrentEditV1,retryOnConcurrentEditSyncV1,type ChurnOptionsV1} from "../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {withResidentGrantTreesV1} from "../🫙️resident/🟦️.ts";
import {processPidExistsV1,ownProcessIdentityV1,processIdentityForPidV1,processRecordAliveV1,readBootSessionV1,processIdentityVerdictV1} from "../../../../🔖️identity/🟦️.ts";
import {spawnSync} from "node:child_process";
import {randomBytes} from "node:crypto";
import {readDarwinBootTimeV1,readProcessStartV1} from "../../../../🔖️identity/🟦️.ts";
import {closeSync,mkdirSync,openSync,readdirSync,readFileSync,renameSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {homedir,totalmem,uptime} from "node:os";
import {isAbsolute,join} from "node:path";
import {mergeHostGrantLadderV1,type HostGrantLadderV1} from "../../🧗️ladder/🟦️.ts";
import {leaseFileBusyV1} from "../../../../🔒️leases/🪟️windows/🟦️.ts";
import {requireMaterializedPathV1,type ResourceLeaseControl} from "../../../../🔒️leases/🎛️control/🟦️.ts";
import {ownsObservedTreeV1} from "../../📏️decision/👁️observation/🟦️.ts";
import {applyHostTopMarksV1,evaluateHostCapacityV1,foreignHostGrantV1,hostBootAnchorV1,hostGrantFormatV1,hostCapacityErrorV1,isCurrentFormatHostGrantV1,isCurrentHostGrantV1,isHostCapacityV1,requireHostCapacityV1,unavailableHostSampleV1,withUnmanagedHostV1,type HostBootAnchorV1,type HostCapacityPolicyV1,type HostGrantStatsV1,type HostEvaluationV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {currentHostProbeV1,readHostSampleV1,type HostSampleRecordV1} from "../../📡️sampling/🟦️.ts";
import {hostDeclarationKeyV1} from "../../🪞️profile/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import type {HostCapacityPortsV1} from "../📋️contract/🟦️.ts";
import { refuseProcessV1 } from "../../../../📖️texts/🟦️.ts";

const protocol=schema.definitions.Protocol.const;

/** 🗂️ The machine-wide gate directory: one per user and shared by every checkout, so the whole machine is one admission domain. */
export function hostCapacityDirectoryV1(environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform,home:string=homedir()):string{
 const override=environment[protocol.directoryEnvironment];
 if(override)return requireMaterializedPathV1(override);
 const base=platform==="darwin"?join(home,"Library","Caches"):platform==="win32"?environment.LOCALAPPDATA??join(home,"AppData","Local"):isAbsolute(environment.XDG_CACHE_HOME??"")?environment.XDG_CACHE_HOME!:join(home,".cache");
 return requireMaterializedPathV1(join(base,"semio","host-capacity"));
}


const bootAnchors=new Map<string,Readonly<{anchor:HostBootAnchorV1;stamp:number}>>();
const readBootAnchor=(value:unknown):HostBootAnchorV1|undefined=>{const row=value as Partial<HostBootAnchorV1>|undefined;return Number.isSafeInteger(row?.bootAtMs)&&Number.isSafeInteger(row?.uptimeMs)?{bootAtMs:row!.bootAtMs!,uptimeMs:row!.uptimeMs!,...typeof row!.bootSession==="string"?{bootSession:row!.bootSession}:{}}:undefined;};
/** ⚓️ The boot instant of the grants in `directory`: read from the anchor of the boot (see `hostBootAnchorV1`), written when this is the first process of the boot, and kept while the anchor file is the one this process saw (its modification stamp), so the wall clock is read once and never moves it, yet a long-lived process follows a repair by the native gate (`LedgerTransaction::reconcile_boot`) instead of reclaiming live native grants against a boot that no longer exists. */
export function hostBootAtV1(directory:string,nowMs:number,uptimeMs:number=Math.floor(uptime()*1000),persist=true,bootSession:string|undefined=readBootSessionV1()):number{
 const path=join(directory,protocol.bootFile),known=bootAnchors.get(directory);
 if(known!==undefined&&known.stamp===modified(path))return known.anchor.bootAtMs;
 const stored=readBootAnchor(readJson(path)),anchor=hostBootAnchorV1(stored,nowMs,uptimeMs,bootSession);
 if(persist&&anchor!==stored)try{writeJson(path,anchor);}catch{}
 if(persist)bootAnchors.set(directory,{anchor,stamp:modified(path)});
 return anchor.bootAtMs;
}

/** 🥾️ Uses the native physical boot epoch for new Darwin grants while retaining the shared anchor for ledger liveness. */
export function hostGrantBootAtV1(directory:string,nowMs:number):number{return readDarwinBootTimeV1()??hostBootAtV1(directory,nowMs);}

/** 🪪️ The boot facts of one grant against the anchored boot instant: `startSeen` is read only when the instants disagree, and is true when the process table positively shows the holder with the grant's start time, so no live holder loses its grant to a boot mismatch alone. */
export function hostGrantBootFactsV1(grant:Readonly<{pid:number;startMs:number;bootAtMs:number}>,bootAtMs:number,read:typeof readProcessStartV1=readProcessStartV1):Readonly<{bootAtMs:number;startSeen:boolean}>{
 return {bootAtMs,startSeen:Math.abs(grant.bootAtMs-bootAtMs)>protocol.bootToleranceMilliseconds&&grant.startMs>0&&processIdentityVerdictV1(grant,read(grant.pid))==="same"};
}

/** 🪦️ Whether a row that carries no complete owner still names a process that has ended: its `pid` (and `startMs`, when readable) is enough to release it at once. */
const ownerEndedV1=(row:unknown):boolean=>{const{pid,startMs}=(row??{}) as {pid?:unknown;startMs?:unknown};return Number.isSafeInteger(pid)&&(pid as number)>0&&!(processPidExistsV1(pid as number)&&alive(pid as number,startMs as number|undefined));};

/** 🫀️ Whether the holder of a grant, waiter or lock lives: pid and, for records that carry it (every grant and waiter), creation time. */
export const alive=(pid:number,startMs?:number):boolean=>processRecordAliveV1(pid,startMs);

/** 🧍️ Reads the exact identity of the process requesting a capacity lease. */
export function requesterOfV1(environment:Readonly<Record<string,string|undefined>>):HostWaiterV1["requester"]{
 const match=/^([1-9][0-9]{0,15}):([1-9][0-9]{0,15})$/u.exec(environment[protocol.requesterEnvironment]??"");
 if(!match)return undefined;
 const requester={pid:Number(match[1]),startMs:Number(match[2])};
 return isHostCapacityV1("Requester",requester)?requester:undefined;
}

/** 🔗️ The environment of a request made by this process, with the requester bound to this process: a resident service inherits the requester of the command that spawned it, which is gone long before the service is, so a request that kept it was refused as abandoned while its real owner lived. A request made by a process names that process, which is alive for the whole wait. */
export function ownedRequesterEnvironmentV1(environment:Readonly<NodeJS.ProcessEnv>):NodeJS.ProcessEnv{
 const own=ownProcessIdentityV1();
 return {...environment,[protocol.requesterEnvironment]:`${own.pid}:${own.startMs}`};
}

/** 🪪️ The `startMs` a record written on behalf of `pid` carries: its creation time, read from the process table for another process (throws when that process is gone). */
export const holderStartV1=(pid:number):Readonly<{startMs:number}>=>({startMs:processIdentityForPidV1(pid).startMs});
/** 🕳️ Says whether an error only reports that a file or directory is not there. */
export const absentV1=(error:unknown):boolean=>["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException)?.code??"");
export const readJson=(path:string):unknown=>{try{return JSON.parse(readFileSync(path,"utf8"));}catch(error){if(absentV1(error)||error instanceof SyntaxError)return undefined;throw error;}};
export const remove=(path:string):void=>{try{unlinkSync(path);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}};
export const modified=(path:string):number=>{try{return statSync(path).mtimeMs;}catch(error){if(absentV1(error))return 0;throw error;}};

/** 🧹️ Reclaims a still-stale ledger record. A busy record stays eligible for the next admission pass. */
function reclaimStale(path:string,observedAt:number):void{
 if(observedAt===0||modified(path)!==observedAt)return;
 try{remove(path);if(path.endsWith(".json")){remove(`${path.slice(0,-5)}.stats`);remove(`${path.slice(0,-5)}${protocol.formatSuffix}`);}}catch(error){if(!leaseFileBusyV1(error))throw error;}
}

/** 📈️ The measurements a grant wrote about itself beside its row (`<id>.stats`, schema `GrantStats`) and its priority ladder declarations (`<id>.ladder`, schema `GrantLadder`), merged into the row the decision reads; a missing or malformed sidecar leaves the row as it is, which charges its whole reservation. */
function withGrantStatsV1(directory:string,row:HostGrantV1):HostGrantV1{
 const ladder=readJson(join(directory,"grants",`${row.id}.ladder`)),grant=isHostCapacityV1("GrantLadder",ladder)?mergeHostGrantLadderV1(row,ladder as HostGrantLadderV1):row;
 if(grant.footprintUnknown===true)return grant;
 const stats=readJson(join(directory,"grants",`${grant.id}.stats`));
 if(!isHostCapacityV1("GrantStats",stats))return grant;
 const {observedTree,...facts}=stats as HostGrantStatsV1;
 return observedTree!==undefined&&ownsObservedTreeV1(grant,observedTree)
  ?{...grant,...facts,observedTree,observedMegabytes:observedTree.megabytes}:{...grant,...facts};
}
type HostRosterScanPortsV1=Readonly<{platform?:string;list?:(path:string)=>string[];retry?:Pick<ChurnOptionsV1,"signal"|"onRetry"|"sleepSync">}>;
export function names(directory:string,child:string,ports:HostRosterScanPortsV1={}):string[]{
 const path=join(directory,child),list=ports.list??readdirSync,platform=ports.platform??process.platform;
 if(platform!=="win32")return list(path).filter(file=>file.endsWith(".json"));
 return retryOnConcurrentEditSyncV1("read",()=>{
  try{return list(path).filter(file=>file.endsWith(".json"));}
  catch(error){if(!leaseFileBusyV1(error,platform))throw error;throw Object.assign(concurrentEditV1("busy",path),{cause:error});}
 },{...ports.retry,retryable:error=>(error as {reason?:unknown}|null)?.reason==="busy"});
}

/** 📋️ What the gate currently knows. */
export type HostCapacityStatusV1=Readonly<{host:HostSampleV1;grants:readonly HostGrantV1[];waiters:readonly HostWaiterV1[];evaluation:HostEvaluationV1}>;

/** 📝️ Stages one complete host-capacity record in an owned file beside its published name. */
export function stageJsonV1(path:string,value:unknown):string{
 const text=JSON.stringify(value);if(Buffer.byteLength(text,"utf8")>protocol.maximumFileBytes)throw hostCapacityErrorV1("recordTooLarge");
 const temporary=`${path}.${process.pid}.${randomBytes(4).toString("hex")}.tmp`,file=openSync(temporary,"wx");
 try{try{writeFileSync(file,text);}finally{closeSync(file);}}
 catch(error){try{remove(temporary);}catch{}throw error;}
 return temporary;
}

export function writeJson(path:string,value:unknown):void{
 const temporary=stageJsonV1(path,value);
 try{renameSync(temporary,path);}
 catch(error){try{remove(temporary);}catch{}throw error;}
}

export function prepare(directory:string):string{
 const root=requireMaterializedPathV1(directory);for(const name of ["grants","queue"])mkdirSync(join(root,name),{recursive:true,mode:0o700});
 return root;
}

/** 🕰️ The start of a process in milliseconds since the epoch (the moment of the call less its elapsed time from `ps`, good to a second), `undefined` when it cannot be told (a missing process, a failing command); Windows reads the creation time through the shared process identity. */
export function processStartMillisecondsV1(pid:number,platform:NodeJS.Platform=process.platform,now:()=>number=realHostScheduleV1.now):number|undefined{
 if(!Number.isInteger(pid)||pid<1)return undefined;
 if(platform==="win32"){const read=readProcessStartV1(pid,platform);return typeof read==="number"?read:undefined;}
 try{
  const run=spawnSync("ps",["-o","etime=","-p",String(pid)],{encoding:"utf8",timeout:3000}),found=/^\s*(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+)\s*$/u.exec(run.stdout);
  return found===null?undefined:now()-((((Number(found[1]??0)*24+Number(found[2]??0))*60+Number(found[3]))*60+Number(found[4]))*1000);
 }catch{return undefined;}
}

/** ♻️ Whether the live process of a grant is another process than the one that admitted it: its heartbeat is older than two beats and the process at its pid started after the grant was admitted (a process that blocks its event loop for a long computation started before its grant, a reused pid after it), so the grant of a dead owner whose pid was reused is reclaimed at once instead of after `staleMilliseconds`. A pure function of its facts. */
export function hostGrantPidReusedV1(facts:Readonly<{grant:Pick<HostGrantV1,"admittedAtMs">;heartbeatAgeMs:number;heartbeatMs:number;startMs:number|undefined;toleranceMs?:number}>):boolean{
 return facts.heartbeatAgeMs>2*facts.heartbeatMs&&facts.startMs!==undefined&&facts.startMs>facts.grant.admittedAtMs+(facts.toleranceMs??5000);
}

/** 🔖️ A row of the previous grant format differs from the current one at most by the required `startMs`: a row that is a current `Grant` as written is read as one, a row without it gets the creation time of its holder from the process table (`startOf`), so it is accounted like a current row while its process lives. `undefined` when the row is not such a row (or not a grant once the start is added), `"gone"` when its holder ended or the pid belongs to a later process (the row is released).
 * @see ../../🧬️schema/🔣️.json */
export function liftPreviousFormatGrantV1(value:unknown,format:number|undefined,startOf:(pid:number)=>number|undefined,heartbeatMs:number):HostGrantV1|"gone"|undefined{
 if(format!==protocol.grantFormat-1||value===null||typeof value!=="object")return undefined;
 if(isHostCapacityV1("Grant",value))return value as HostGrantV1;
 if("startMs" in value)return undefined;
 const pid=(value as {pid?:unknown}).pid,admittedAtMs=(value as {admittedAtMs?:unknown}).admittedAtMs;
 if(!Number.isSafeInteger(pid)||(pid as number)<1||!Number.isSafeInteger(admittedAtMs))return undefined;
 const startMs=startOf(pid as number);
 if(startMs===undefined||startMs<1)return"gone";
 if(hostGrantPidReusedV1({grant:{admittedAtMs:admittedAtMs as number},heartbeatAgeMs:Number.MAX_SAFE_INTEGER,heartbeatMs,startMs}))return"gone";
 const row={...value as object,startMs};
 return isHostCapacityV1("Grant",row)?row as HostGrantV1:undefined;
}

/** 📋️ Reads the active ledger and charges a warden-adopted process through its exact explicit grant while that grant remains active. */
export function readGrants(directory:string,now:number,policy:HostCapacityPolicyV1,startOf:(pid:number)=>number|undefined=processStartMillisecondsV1,signal?:AbortSignal,reclaim=true):HostGrantV1[]{
 const rows:HostGrantV1[]=[],boot=hostBootAtV1(directory,now,undefined,reclaim);
 for(const name of names(directory,"grants",{retry:{signal}})){
  const path=join(directory,"grants",name),modifiedAtMs=modified(path),value=readJson(path),heartbeatAgeMs=now-modifiedAtMs,id=name.slice(0,-5);
  if(modifiedAtMs===0)continue;
  type Owner=Pick<HostGrantV1,"pid"|"startMs"|"admittedAtMs"|"bootAtMs">;
  const currentOwner=(grant:Owner):boolean=>alive(grant.pid,grant.startMs)&&!(heartbeatAgeMs>2*policy.wait.heartbeatMilliseconds&&hostGrantPidReusedV1({grant,heartbeatAgeMs,heartbeatMs:policy.wait.heartbeatMilliseconds,startMs:startOf(grant.pid)}));
  let format=hostGrantFormatV1(readJson(join(directory,"grants",`${id}${protocol.formatSuffix}`))),row=value;
  const lifted=liftPreviousFormatGrantV1(value,format,startOf,policy.wait.heartbeatMilliseconds);
  if(lifted==="gone"){if(reclaim)reclaimStale(path,modifiedAtMs);continue;}
  if(lifted!==undefined){row=lifted;format=protocol.grantFormat;}
  if(!isCurrentFormatHostGrantV1(row,format)){
   const owner=isHostCapacityV1("GrantOwner",value)?value as Owner:undefined;
   const live=owner===undefined?heartbeatAgeMs<=policy.wait.staleMilliseconds&&!ownerEndedV1(value):(Math.abs(owner.bootAtMs-boot)<=protocol.bootToleranceMilliseconds||hostGrantBootFactsV1(owner,boot).startSeen)&&currentOwner(owner);
   if(live)rows.push(foreignHostGrantV1({id,value,format,modifiedAtMs,machineMegabytes:Math.floor(totalmem()/1048576),stats:readJson(join(directory,"grants",`${id}.stats`))}));
   else if(reclaim)reclaimStale(path,modifiedAtMs);
   continue;
  }
  const grant=row as HostGrantV1;
  if(isCurrentHostGrantV1({grant,expectedId:id,pidAlive:currentOwner(grant),nowMs:now,...hostGrantBootFactsV1(grant,boot),modifiedAtMs},policy))rows.push(withGrantStatsV1(directory,grant));
  else if(reclaim)reclaimStale(path,modifiedAtMs);
 }
  return retainChargedHostGrantsV1(rows,startOf,pid=>{const start=readProcessStartV1(pid);return typeof start==="number"?start:undefined;});
}

/** 🪞️ Charges an adopted row only when no exact, positively observed explicit owner covers it. */
export function retainChargedHostGrantsV1(rows:readonly HostGrantV1[],startOf:(pid:number)=>number|undefined,exactStartOf:(pid:number)=>number|undefined=startOf):HostGrantV1[]{
 const owner=(grant:HostGrantV1):string|undefined=>Number.isSafeInteger(grant.bootAtMs)&&grant.bootAtMs>0&&Number.isSafeInteger(grant.pid)&&grant.pid>0&&Number.isSafeInteger(grant.startMs)&&grant.startMs>0?`${grant.bootAtMs}:${grant.pid}:${grant.startMs}`:undefined;
 const exactStarts=new Map<number,number|undefined>();
 const exact=(row:HostGrantV1)=>{if(!exactStarts.has(row.pid)){try{exactStarts.set(row.pid,exactStartOf(row.pid));}catch{exactStarts.set(row.pid,undefined);}}return exactStarts.get(row.pid)===row.startMs;};
 const explicit=new Set(rows.filter(grant=>grant.operation!=="unadmitted-run"&&grant.lentSinceMs===undefined&&grant.foreign===undefined&&owner(grant)!==undefined&&exact(grant)).map(owner));
 const largest=new Map<string,HostGrantV1>();
 for(const row of rows){const key=owner(row);if(row.operation==="unadmitted-run"&&row.foreign===undefined&&row.priority==="lent"&&row.retainReservation===true&&row.lentSinceMs===undefined&&key!==undefined&&exact(row)){const prior=largest.get(key);if(!prior||prior.reservedMegabytes<row.reservedMegabytes)largest.set(key,row);}}
 return rows.filter(grant=>{const key=owner(grant);if(grant.operation==="unadmitted-run"&&grant.foreign===undefined&&grant.priority==="lent"&&grant.retainReservation===true&&grant.lentSinceMs===undefined&&key!==undefined&&exact(grant))return !explicit.has(key)&&largest.get(key)===grant;return grant.operation!=="unadmitted-run"||grant.foreign!==undefined||grant.lentSinceMs!==undefined||key===undefined||!explicit.has(key);});
}

export type HostTopMarkV1=Readonly<{target:string;atMs:number}>;

/** 📌️ The live top marks of the gate (`top-marks.json` in the gate directory): the targets (request id, session address or label) a coordinator marked with `repo scheduler prioritize`, without the ones older than `topMarkTtlMilliseconds`. */
export function readHostTopMarksV1(directory:string,now:number):readonly HostTopMarkV1[]{
 try{
  const value=JSON.parse(readFileSync(join(directory,protocol.topMarksFile),"utf8")) as {marks?:unknown};
  return Array.isArray(value.marks)?value.marks.filter((row):row is HostTopMarkV1=>typeof row?.target==="string"&&Number.isFinite(row?.atMs)&&now-row.atMs<protocol.topMarkTtlMilliseconds).slice(-protocol.maximumTopMarks):[];
 }catch{return[];}
}

async function updateTopMarksV1<T>(directory:string,now:number,plan:(live:readonly HostTopMarkV1[])=>Readonly<{targets:readonly string[];marked:boolean;result:T}>,signal?:AbortSignal,schedule:HostScheduleV1=realHostScheduleV1):Promise<T>{
 const {preparePersistentPhysicalLockV1}=await import("../../../../🔒️leases/📁️physical/🟦️.ts"),writer=preparePersistentPhysicalLockV1(join(directory,protocol.topMarksLockFile)),deadline=schedule.now()+protocol.topMarksLockWaitMilliseconds;
 try{
  while(!writer.tryLock("exclusive")){
   signal?.throwIfAborted();if(schedule.now()>=deadline)throw refuseProcessV1("failed","build.host-priority-writer-is-busy");
   await schedule.delay(12,signal??new AbortController().signal);
  }
  signal?.throwIfAborted();writer.verify();
  const live=readHostTopMarksV1(directory,now),change=plan(live),targets=new Set(change.targets);
  if(targets.size===0)return change.result;
  const rest=live.filter(row=>!targets.has(row.target)),next=change.marked?[...rest,...[...targets].map(target=>({target,atMs:now}))]:rest;
  const file=join(directory,protocol.topMarksFile),temporary=file+"."+process.pid+".tmp";
  writeFileSync(temporary,JSON.stringify({version:1,marks:next.slice(-protocol.maximumTopMarks)}));renameSync(temporary,file);
  return change.result;
 }finally{writer.close();}
}

/** 📌️ Updates a mark under the same kernel lock as the native scheduler. */
export function writeHostTopMarkV1(directory:string,target:string,marked:boolean,now:number):Promise<void>{
 return updateTopMarksV1(directory,now,()=>({targets:[target],marked,result:undefined}));
}

/** 🪢️ Applies the scheduler's job mark and a matching live capacity waiter as one publication. */
export function prioritizeHostCapacityRequestV1(directory:string,policy:HostCapacityPolicyV1,now:number,target:string,marked:boolean,jobId?:string,signal?:AbortSignal):Promise<boolean>{
 return updateTopMarksV1(directory,now,live=>{
  const waiting=(()=>{try{return readWaiters(directory,now,policy,signal,false);}catch{return[];}})();
  const named=waiting.some(waiter=>waiter.request.id===target||waiter.session===target||waiter.request.label===target)||live.some(row=>row.target===target);
  return{targets:[...jobId?[jobId]:[],...named?[target]:[]],marked,result:named};
 },signal);
}

export function readWaiters(directory:string,now:number,policy:HostCapacityPolicyV1,signal?:AbortSignal,reclaim=true):HostWaiterV1[]{
 const rows:HostWaiterV1[]=[],stale=policy.wait.pollMilliseconds*30;
 for(const name of names(directory,"queue",{retry:{signal}})){
  const path=join(directory,"queue",name),modifiedAtMs=modified(path),value=readJson(path);
  if(!isHostCapacityV1("Waiter",value)){if(reclaim&&now-modifiedAtMs>policy.wait.lockStaleMilliseconds)reclaimStale(path,modifiedAtMs);continue;}
  const waiter=value as HostWaiterV1;
  if(alive(waiter.pid,waiter.startMs)&&now-modifiedAtMs<=stale&&(!waiter.requester||alive(waiter.requester.pid,waiter.requester.startMs)))rows.push(waiter);
  else if(reclaim)reclaimStale(path,modifiedAtMs);
 }
 return applyHostTopMarksV1(rows,readHostTopMarksV1(directory,now).map(row=>row.target));
}

export async function currentSample(directory:string,policy:HostCapacityPolicyV1,control:ResourceLeaseControl,ports:HostCapacityPortsV1,environment:Readonly<Record<string,string|undefined>>=process.env,persist=true):Promise<HostSampleV1>{
 const now=ports.now??realHostScheduleV1.now,path=join(directory,"sample.json"),prior=readJson(path) as HostSampleRecordV1|undefined,cached=isHostCapacityV1("Host",prior?.host)?prior!.host:undefined,declared=hostDeclarationKeyV1(environment);
 if(cached&&(prior!.declared??"")===declared&&now()>=cached.atMs&&now()-cached.atMs<=policy.wait.sampleMaximumAgeMilliseconds)return cached;
 const known=cached&&(prior!.declared??"")===declared?cached:undefined,previous=cached?{atMs:cached.atMs,swappedOutMegabytes:prior!.swappedOutMegabytes}:undefined;
 const record=await(async()=>ports.sample?ports.sample(previous):readHostSampleV1(policy,currentHostProbeV1(control.signal),previous,now,environment))().catch((error:unknown)=>{if(known===undefined||control.signal.aborted)throw error;return undefined;});
 if(record===undefined)return unavailableHostSampleV1(known!);
 requireHostCapacityV1<HostSampleV1>("Host",record.host);
 if(persist)try{writeJson(path,{...record,declared});}catch{}
 return record.host;
}

/** ⏱️ How old a cached host sample a status read accepts (and the sample it takes is kept for the next reader): the probes of the host (open files, process table) take minutes on a loaded machine, and a status is information, not an admission, so every reader within this age shares one probe instead of each paying for its own. */
export const statusSampleMaximumAgeMillisecondsV1=15000;

/** 🚥️ Reads the gate without joining its queue: the sample, the live grants, the waiters and what the next request would get. */
export async function readHostCapacityStatusV1(options:HostCapacityPortsV1&Readonly<{directory:string;policy:HostCapacityPolicyV1;control:ResourceLeaseControl;environment?:Readonly<Record<string,string|undefined>>}>):Promise<HostCapacityStatusV1>{
 const now=options.now??realHostScheduleV1.now,directory=requireMaterializedPathV1(options.directory),host=await currentSample(directory,{...options.policy,wait:{...options.policy.wait,sampleMaximumAgeMilliseconds:Math.max(options.policy.wait.sampleMaximumAgeMilliseconds,statusSampleMaximumAgeMillisecondsV1)}},options.control,options,options.environment,true);
 const missing=<T>(read:()=>T[]):T[]=>{try{return read();}catch(error){if(absentV1(error))return[];throw error;}};
 const grants=withResidentGrantTreesV1(missing(()=>readGrants(directory,now(),options.policy,undefined,options.control.signal,false))),waiters=missing(()=>readWaiters(directory,now(),options.policy,options.control.signal,false));
 return Object.freeze({host,grants,waiters,evaluation:evaluateHostCapacityV1(options.policy,withUnmanagedHostV1(host,grants),grants,waiters,now())});
}
