import {concurrentEditV1,retryOnConcurrentEditSyncV1,type ChurnOptionsV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {ownProcessIdentityV1,processIdentityForPidV1,processRecordAliveV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {spawnSync} from "node:child_process";
import {readProcessStartV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {mkdirSync,readdirSync,readFileSync,renameSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {homedir,uptime} from "node:os";
import {isAbsolute,join} from "node:path";
import {leaseFileBusyV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🪟️windows/🟦️.ts";
import {requireMaterializedPathV1,type ResourceLeaseControl} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🎛️control/🟦️.ts";
import {agedHostSampleV1,evaluateHostCapacityV1,foreignHostGrantV1,hostBootAnchorV1,hostGrantFormatV1,hostCapacityErrorV1,isCurrentFormatHostGrantV1,isCurrentHostGrantV1,isHostCapacityV1,requireHostCapacityV1,withUnmanagedHostV1,type HostBootAnchorV1,type HostCapacityPolicyV1,type HostEvaluationV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../g10/🟦️.ts";
import {currentHostProbeV1,readHostSampleV1,type HostSampleRecordV1} from "../g12/🟦️.ts";
import {hostDeclarationKeyV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪞️profile/🟦️.ts";
import schema from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};
import type {HostCapacityPortsV1} from "../g6/🟦️.ts";

const protocol=schema.definitions.Protocol.const;

/** 🗂️ The machine-wide gate directory: one per user and shared by every checkout, so the whole machine is one admission domain. */
export function hostCapacityDirectoryV1(environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform,home:string=homedir()):string{
 const override=environment[protocol.directoryEnvironment];
 if(override)return requireMaterializedPathV1(override);
 const base=platform==="darwin"?join(home,"Library","Caches"):platform==="win32"?environment.LOCALAPPDATA??join(home,"AppData","Local"):isAbsolute(environment.XDG_CACHE_HOME??"")?environment.XDG_CACHE_HOME!:join(home,".cache");
 return requireMaterializedPathV1(join(base,"semio","host-capacity"));
}


const bootAnchors=new Map<string,HostBootAnchorV1>();
const readBootAnchor=(value:unknown):HostBootAnchorV1|undefined=>{const row=value as Partial<HostBootAnchorV1>|undefined;return Number.isSafeInteger(row?.bootAtMs)&&Number.isSafeInteger(row?.uptimeMs)?{bootAtMs:row!.bootAtMs!,uptimeMs:row!.uptimeMs!}:undefined;};
/** ⚓️ The boot instant of the grants in `directory`: read from the anchor of the boot (see `hostBootAnchorV1`), written when this is the first process of the boot, and kept for the life of this process, so the wall clock is read once and never moves it. */
export function hostBootAtV1(directory:string,nowMs:number,uptimeMs:number=Math.floor(uptime()*1000)):number{
 let anchor=bootAnchors.get(directory);
 if(anchor===undefined){
  const path=join(directory,protocol.bootFile),stored=readBootAnchor(readJson(path));
  anchor=hostBootAnchorV1(stored,nowMs,uptimeMs);
  if(anchor!==stored)try{writeJson(path,anchor);}catch{}
  bootAnchors.set(directory,anchor);
 }
 return anchor.bootAtMs;
}

/** 🫀️ Whether the holder of a grant, waiter or lock lives: pid and, when the record carries it, creation time (a record written before `startMs` is judged by its pid). */
export const alive=(pid:number,startMs?:number):boolean=>processRecordAliveV1(pid,startMs);

/** 🪪️ The `startMs` a record written on behalf of `pid` carries: the creation time of the process at that pid, this one or another (a holder is its pid and its start time, a reused pid is another holder); nothing only when the process table cannot name it (it is gone or unreadable), and such a record is judged by its pid alone until the holder writes its start. */
export const holderStartV1=(pid:number):Readonly<{startMs?:number}>=>{
 if(pid===process.pid)return{startMs:ownProcessIdentityV1().startMs};
 try{return{startMs:processIdentityForPidV1(pid).startMs};}catch{return{};}
};

/** 🧹️ Reclaims the grants and requests of holders that no longer exist (pid and start time no longer name a live process, heartbeat stale, format foreign and dead) without anyone evaluating admission: the periodic sweep of the warden, so a machine nobody queues on frees the memory a dead holder is still charged for within `grantSweepSeconds` of the warden policy. Returns how many files it removed. */
export function sweepHostGrantsV1(directory:string,nowMs:number,policy:HostCapacityPolicyV1,signal?:AbortSignal):number{
 const before=names(directory,"grants").length+names(directory,"queue").length;
 readGrants(directory,nowMs,policy,undefined,signal,true);readWaiters(directory,nowMs,policy,signal,true);
 return Math.max(0,before-names(directory,"grants").length-names(directory,"queue").length);
}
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

/** 📈️ The measurements a grant wrote about itself beside its row (`<id>.stats`, schema `GrantStats`), merged into the row the decision reads; a missing or malformed sidecar leaves the row as it is, which charges its whole reservation. */
function withGrantStatsV1(directory:string,grant:HostGrantV1):HostGrantV1{
 const stats=readJson(join(directory,"grants",`${grant.id}.stats`));
 return isHostCapacityV1("GrantStats",stats)?{...grant,...stats as Pick<HostGrantV1,"peakMegabytes"|"observations"|"deviationMegabytes">}:grant;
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

export function writeJson(path:string,value:unknown):void{
 const text=JSON.stringify(value);if(text.length>protocol.maximumFileBytes)throw hostCapacityErrorV1("recordTooLarge");
 const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,text);renameSync(temporary,path);
}

export function prepare(directory:string):string{
 const root=requireMaterializedPathV1(directory);for(const name of ["grants","queue"])mkdirSync(join(root,name),{recursive:true,mode:0o700});
 return root;
}

/** 🕰️ The start of a process in milliseconds since the epoch (the moment of the call less its elapsed time from `ps`, good to a second), `undefined` when it cannot be told (a missing process, a failing command); Windows reads the creation time through the shared process identity. */
export function processStartMillisecondsV1(pid:number,platform:NodeJS.Platform=process.platform,now:()=>number=Date.now):number|undefined{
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

export function readGrants(directory:string,now:number,policy:HostCapacityPolicyV1,startOf:(pid:number)=>number|undefined=processStartMillisecondsV1,signal?:AbortSignal,reclaim=true):HostGrantV1[]{
 const rows:HostGrantV1[]=[],boot=hostBootAtV1(directory,now);
 for(const name of names(directory,"grants",{retry:{signal}})){
  const path=join(directory,"grants",name),modifiedAtMs=modified(path),value=readJson(path),heartbeatAgeMs=now-modifiedAtMs,id=name.slice(0,-5);
  if(modifiedAtMs===0)continue;
  type Owner=Pick<HostGrantV1,"pid"|"startMs"|"admittedAtMs"|"bootAtMs">;
  const currentOwner=(grant:Owner):boolean=>alive(grant.pid,grant.startMs)&&!(heartbeatAgeMs>2*policy.wait.heartbeatMilliseconds&&hostGrantPidReusedV1({grant,heartbeatAgeMs,heartbeatMs:policy.wait.heartbeatMilliseconds,startMs:startOf(grant.pid)}));
  const format=hostGrantFormatV1(readJson(join(directory,"grants",`${id}${protocol.formatSuffix}`)));
  if(!isCurrentFormatHostGrantV1(value,format)){
   const owner=isHostCapacityV1("GrantOwner",value)?value as Owner:undefined;
   const live=owner===undefined?heartbeatAgeMs<=policy.wait.staleMilliseconds:Math.abs(owner.bootAtMs-boot)<=protocol.bootToleranceMilliseconds&&currentOwner(owner);
   if(live)rows.push(foreignHostGrantV1({id,value,format,modifiedAtMs}));
   else if(reclaim)reclaimStale(path,modifiedAtMs);
   continue;
  }
  const grant=value as HostGrantV1;
  if(isCurrentHostGrantV1({grant,expectedId:id,pidAlive:currentOwner(grant),nowMs:now,bootAtMs:boot,modifiedAtMs},policy))rows.push(withGrantStatsV1(directory,grant));
  else if(reclaim)reclaimStale(path,modifiedAtMs);
 }
 return rows;
}

export function readWaiters(directory:string,now:number,policy:HostCapacityPolicyV1,signal?:AbortSignal,reclaim=true):HostWaiterV1[]{
 const rows:HostWaiterV1[]=[],stale=policy.wait.pollMilliseconds*30;
 for(const name of names(directory,"queue",{retry:{signal}})){
  const path=join(directory,"queue",name),modifiedAtMs=modified(path),value=readJson(path);
  if(!isHostCapacityV1("Waiter",value)){if(reclaim&&now-modifiedAtMs>policy.wait.lockStaleMilliseconds)reclaimStale(path,modifiedAtMs);continue;}
  const waiter=value as HostWaiterV1;
  if(alive(waiter.pid,waiter.startMs)&&now-modifiedAtMs<=stale)rows.push(waiter);
  else if(reclaim)reclaimStale(path,modifiedAtMs);
 }
 return rows;
}

export async function currentSample(directory:string,policy:HostCapacityPolicyV1,control:ResourceLeaseControl,ports:HostCapacityPortsV1,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<HostSampleV1>{
 const now=ports.now??Date.now,path=join(directory,"sample.json"),prior=readJson(path) as HostSampleRecordV1|undefined,cached=isHostCapacityV1("Host",prior?.host)?prior!.host:undefined,declared=hostDeclarationKeyV1(environment);
 if(cached&&(prior!.declared??"")===declared&&now()>=cached.atMs&&now()-cached.atMs<=policy.wait.sampleMaximumAgeMilliseconds)return cached;
 const known=cached&&(prior!.declared??"")===declared?cached:undefined,previous=cached?{atMs:cached.atMs,swappedOutMegabytes:prior!.swappedOutMegabytes}:undefined;
 const record=await(async()=>ports.sample?ports.sample(previous):readHostSampleV1(policy,currentHostProbeV1(control.signal),previous,now,environment))().catch((error:unknown)=>{if(known===undefined||control.signal.aborted)throw error;return undefined;});
 if(record===undefined)return agedHostSampleV1(known!,now());
 requireHostCapacityV1<HostSampleV1>("Host",record.host);
 try{writeJson(path,{...record,declared});}catch{}
 return record.host;
}

/** 🚥️ Reads the gate without joining its queue: the sample, the live grants, the waiters and what the next request would get. */
export async function readHostCapacityStatusV1(options:HostCapacityPortsV1&Readonly<{directory:string;policy:HostCapacityPolicyV1;control:ResourceLeaseControl;environment?:Readonly<Record<string,string|undefined>>}>):Promise<HostCapacityStatusV1>{
 const now=options.now??Date.now,directory=prepare(options.directory),host=await currentSample(directory,options.policy,options.control,options,options.environment),grants=readGrants(directory,now(),options.policy,undefined,options.control.signal,false),waiters=readWaiters(directory,now(),options.policy,options.control.signal,false);
 const foreign=(await import("../g15/🟦️.ts").catch(()=>undefined))?.foreignHostMegabytesV1(directory,now())??0;
 return Object.freeze({host,grants,waiters,evaluation:evaluateHostCapacityV1(options.policy,withUnmanagedHostV1(host,grants,foreign),grants,waiters,now())});
}
