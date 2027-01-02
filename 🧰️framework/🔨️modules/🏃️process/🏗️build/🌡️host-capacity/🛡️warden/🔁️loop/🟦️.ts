import {wardenLocaleV1 as wardenLocale,wardenProcessStartV1,wardenProcessStoppedV1,hostWardenDirectoryV1} from "../📖️process/🟦️.ts";
export {wardenProcessStartV1,wardenProcessStoppedV1,hostWardenDirectoryV1} from "../📖️process/🟦️.ts";
import { publishWardenPauseV1,publishWardenPauseWithRetryV1,retireWardenPauseV1,WARDEN_PAUSE_DIRECTORY_V1 } from "../⏸️pause/🟦️.ts";
import {execFile,spawn,spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {processPidExistsV1,readDarwinBootTimeV1,readDarwinProcessStartV1,readProcessStartV1} from "../../../../🔖️identity/🟦️.ts";
import {sendRecordedSignalV1} from "../../../../🪓️termination/🟦️.ts";
import {processPidLivenessV1} from "../../../../🔖️identity/🫀️pid-existence/🟦️.ts";
import {closeSync,constants,fstatSync,lstatSync,mkdirSync,openSync,readdirSync,readFileSync,readSync,realpathSync,renameSync,rmSync,statSync,writeFileSync,type BigIntStats} from "node:fs";
import {dirname,isAbsolute,join,posix,relative,resolve,sep} from "node:path";
import wardenSourceSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import capacityLedgerSchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {readPhysicalRecordSyncV1} from "../../../../../📁️filesystem/🧾️observation/📋️record/🟦️.ts";
import {fileURLToPath} from "node:url";
import {createWardenOfferV1,type WardenOfferV1,type WardenOwnerV1} from "../🤝️handover/🟦️.ts";
import {HOST_GRANT_LADDER_SUFFIX_V1,mergeHostGrantLadderV1,type HostGrantLadderV1} from "../../🧗️ladder/🟦️.ts";
import {currentHostProbeV1,observeTreeMegabytesV1,readHostSampleV1,readHostTextV1,readLinuxChargesV1,type HostSampleRecordV1,type HostTextReaderV1} from "../../📡️sampling/🟦️.ts";
import {systemDarwinFootprintPortV1,type DarwinFootprintPortV1} from "../../🍏️native-footprint/🟦️.ts";
import {chargedHostMegabytesV1,hostFloorMegabytesV1,isHostCapacityV1,type HostCapacityPolicyV1,type HostGrantV1} from "../../📏️decision/🟦️.ts";
import {readWardenHostSampleV1} from "../📡️sample/🟦️.ts";
import {readHostProcessRowsV1} from "../../🧺️unmanaged/🟦️.ts";
import type {HostCapacityPortsV1} from "../../🎫️gate/📋️contract/🟦️.ts";
import {buildScriptOutputDirectoryV1,type CompileBudgetPolicyV1} from "../../../../📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🟦️.ts";
import {hostWardenStateFreshV1,ownedCompressedWardenV1,paceHostWardenV1,formatHostWardenHoldV1,HOST_WARDEN_PLATFORMS_V1,HOST_WARDEN_ENTRY_V1,HOST_WARDEN_POLICY_V1,swapGrowthWardenV1,unadmittedWardenRootsV1,coveredUnadmittedWardenClaimsV1,idleOrphanWardenRootsV1,claimGrowthWardenV1,hostWardenHoldsV1,HOST_WARDEN_SWAP_V1,HOST_WARDEN_TABLES_V1,HOST_WARDEN_TABLE_V1,buildHostWardenAlarmV1,classifyWardenSubjectsV1,decideHostWardenV1,discoverWardenWorkspacesV1,wardenTreeV1,parseWardenSwapV1,formatHostWardenCancelFailureV1,formatHostWardenNoticeV1,applyWardenClaimsV1,markWardenDoorsV1,judgeWardenPauseV1,wardenPauseRoleKeyV1,wardenPauseBackoffV1,formatHostWardenRequeueV1,hostWardenCancelRetryableV1,formatHostWardenStopReasonV1,isHostWardenV1,parseWardenProcessTableV1,planWardenSignalsV1,requireHostWardenV1,topWardenOthersV1,grantedWardenSubjectsV1,protectInteractiveWardenSubjectsV1,markWardenSubjectsV1,growingWardenSubjectsV1,foreignWardenHoldersV1,type HostWardenGrantV1,type HostWardenIncidentGrantsV1,type HostWardenAlarmV1,type HostWardenCancelV1,type HostWardenClaimV1,type HostWardenHostV1,type HostWardenMirrorV1,type HostWardenOtherV1,type HostWardenPolicyV1,type HostWardenPreviousV1,type HostWardenStateV1,type HostWardenRowV1,type HostWardenSubjectV1,type HostWardenTablesV1} from "../🟦️.ts";
import {sleepUnlessAborted} from "../../../../../⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {applyHostMemorySafetyV1,decideHostMemorySafetyV1} from "../🪓️memory-safety/🟦️.ts";
import {findRunawayWardenBranchV1} from "../🚨️runaway/🟦️.ts";
import {memorySafetyActiveV1} from "../🌊️pressure/🟦️.ts";
import {createPressureCheckpointsV2} from "../📸️pressure-checkpoint/🟦️.ts";
import {createUntakenGrantWatchV1} from "../🕳️untaken-grant/🟦️.ts";
import {noticeWardenEndInRunsV1} from "../📣️notice/🟦️.ts";
import {appendWardenJournalLineV1,readWardenAlarmTailV1} from "../📓️alarms/🟦️.ts";
import {runsDirectoryV1} from "../../../📜️run-record/🟦️.ts";
import {createSystemDaemonWatchV1,systemDaemonPortV1,type SystemDaemonPortV1} from "../../🩻️system-daemons/🟦️.ts";
import {createRelaunchableServiceWatchV1,relaunchableServicePortV1,type RelaunchableServicePortV1} from "../../🧹️relaunchable-services/🟦️.ts";

const MEGABYTE=1048576;

/** 🛂️ What the warden asks the capacity gate for a heavy tree that runs without a grant: the root process, its kind, the megabytes to reserve and a label. */
export type HostWardenAdmitRequestV1=Readonly<{pid:number;start:string;kind:string;megabytes:number;label:string}>;
/** 📡️ Everything the loop reaches the machine through, injectable: the host sample, the process table, the footprint of a process tree (what it holds including what the OS compressed or swapped out of it; absent: the resident set of the table is the measure), signals, the clock, the standard error line, the directory of the warden, the start text of one process (for verifying a recorded process when the table cannot be read), the sleep and the mode. */
export type HostWardenPortsV1=Readonly<{sample:()=>Promise<HostWardenHostV1>;sampleEvidence?:()=>Readonly<{atMs:number;availableObserved:boolean}>|undefined;table:()=>Promise<readonly HostWardenRowV1[]>;signal:(pid:number,name:"SIGSTOP"|"SIGCONT"|"SIGKILL"|"SIGTERM",reason?:string)=>void;cancelWrite?:(file:string,text:string)=>void;now:()=>number;footprint?:(pid:number)=>Promise<number|null>;admit?:(request:HostWardenAdmitRequestV1)=>Promise<"granted"|"covered"|"refused">;release?:(request:Pick<HostWardenAdmitRequestV1,"pid"|"start">)=>void;write:(line:string)=>void;directory:string;start?:(pid:number)=>string;sleep:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;mode:()=>"observe"|"enforce";daemons?:SystemDaemonPortV1|null;services?:RelaunchableServicePortV1|null}>;
type WardenLoopOfferV1=Pick<WardenOfferV1,"eligible"|"valid"|"release"|"state"|"cancel">&Partial<Pick<WardenOfferV1,"armedSignal">>;
/** 🤝️ What a successor is for the loop: the offer of a process that holds its readiness for the exact lock and code (`eligible`, `release`), or a bare liveness probe of a candidate that is ready by construction. */
export type HostWardenSuccessorV1=WardenLoopOfferV1|Readonly<{alive:()=>boolean}>;
/** 🧾️ The bounded reasons a handover fails (`HandoverFailure` of the schema). */
export type HostWardenHandoverFailureV1=typeof wardenSourceSchema.definitions.HandoverFailure.enum[number];

/** 📣️ Reports a failed handover once per candidate code and reason: only a digest of 16 lowercase hex digits and a reason of the schema are printed (never a free text of the candidate), in English and German, with the exact child pid; a repeat of the same code and reason prints nothing.
 * @see ../🧪️tests/🤝️handover-diagnostic/🟦️.test.ts */
export function createWardenHandoverReporterV1(write:(line:string)=>void):(code:string,reason:HostWardenHandoverFailureV1,pid?:number)=>void{
 let previous="";
 return(code,reason,pid)=>{
  if(!/^[0-9a-f]{16}$/u.test(code)||!(wardenSourceSchema.definitions.HandoverFailure.enum as readonly string[]).includes(reason)||previous===`${code}:${reason}`)return;
  previous=`${code}:${reason}`;
  write(`[warden] handover failed code=${code}${pid===undefined?"":` pid=${pid}`} reason=${reason} / Übergabe fehlgeschlagen code=${code}${pid===undefined?"":` pid=${pid}`} Grund=${reason}`);
 };
}

/** 🧷️ A successor as the offer the loop drives: a bare liveness probe is ready for exactly its own code. */
const successorOfferV1=(result:HostWardenSuccessorV1|undefined,wanted:string):WardenLoopOfferV1|undefined=>{
 if(result===undefined)return undefined;
 if("eligible" in result)return result;
 const probe=result;
 return {eligible:(_lock,current)=>probe.alive()&&current===wanted,valid:(_lock,current)=>probe.alive()&&current===wanted,release:()=>undefined,state:()=>"sent" as const,cancel:()=>undefined};
};

/** 🪣️ Whether the memory of the host is too unsafe, too old or unknown for the disk collector to start or continue a reclaim: the sample was not read from the platform counter (`availableObserved` false, or no evidence at all), is from the future or older than `wait.sampleMaximumAgeMilliseconds`, the kernel pressure is critical, or the available memory is below the free-memory floor plus the memory one collector command reserves (`operations` of the policy, `command`).
 * @see ../🧪️tests/collector-memory.json
 * @see ../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts */
export function wardenCollectorMemoryDangerV1(host:Pick<HostWardenHostV1,"totalMegabytes"|"availableMegabytes"|"pressure">,evidence:Readonly<{atMs:number;availableObserved:boolean}>|undefined,nowMs:number,policy:HostCapacityPolicyV1):boolean{
 const age=evidence===undefined?0:nowMs-evidence.atMs,need=policy.operations.find(operation=>operation.name==="command")?.fixedMegabytes??0;
 return evidence?.availableObserved!==true||age<0||age>policy.wait.sampleMaximumAgeMilliseconds||host.pressure==="critical"||host.availableMegabytes<hostFloorMegabytesV1(policy,host)+need;
}

/** 🪣️ The controller receives the current memory decision before it starts or continues a background reclaim. Busy disk recovery keeps the warden alive. @see ../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts */
export type HostWardenWatermarkV1=Readonly<{tick(mode:"observe"|"enforce",options?:Readonly<{memoryHold?:boolean;memoryDanger?:boolean}>):void;busy():boolean;settleOrphan?():Promise<void>;stop(options?:Readonly<{detach?:boolean}>):Promise<void>}>;
/** 🎛️ What one run of the loop may be told besides its ports. */
export type HostWardenLoopOptionsV1=Readonly<{ports:HostWardenPortsV1;policy?:HostWardenPolicyV1;doors:readonly string[];tables?:HostWardenTablesV1;workspaces?:readonly string[];within?:number;prefixes?:readonly string[];maxTicks?:number;signal?:AbortSignal;code?:string;platform?:NodeJS.Platform;sources?:()=>string|Promise<string>;ceilings?:CompileBudgetPolicyV1;hostPolicy?:HostCapacityPolicyV1;grants?:()=>readonly HostWardenGrantV1[];waiters?:()=>readonly Pick<HostWardenGrantV1,"pid">[];exclusiveStart?:boolean;successor?:(owner:WardenOwnerV1,code:string,deadline:number,failed:(reason:HostWardenHandoverFailureV1,pid?:number)=>void)=>HostWardenSuccessorV1|undefined|Promise<HostWardenSuccessorV1|undefined>;watermark?:HostWardenWatermarkV1;createWatermark?:()=>Promise<HostWardenWatermarkV1|undefined>}>;
/** 🏁️ How a run ended and what it did. */
export type HostWardenLoopResultV1=Readonly<{reason:"idle"|"code"|"signal"|"locked"|"limit";ticks:number;counters:Readonly<{suspended:number;resumed:number;cancelled:number}>}>;

const POLICY=HOST_WARDEN_POLICY_V1;
const OWN_WORKSPACE=fileURLToPath(import.meta.url).split(/[\\/]🧰️framework[\\/]/)[0]!;
const WARDEN_SOURCE_INVENTORY_V1="../🧬️schema/🔣️.json";
const WARDEN_DIGEST_LIMITS_V1=wardenSourceSchema.definitions.SourceDigestPolicy.const;

function wardenOwnedSourceV1(workspace:string,path:string):string{
 const inside=relative(workspace,path);
 if(!inside||isAbsolute(inside)||inside===".."||inside.startsWith(".."+sep)||path.length>WARDEN_DIGEST_LIMITS_V1.maximumPathCharacters)throw Error("Warden source path is outside workspace custody");
 return path;
}

function readWardenDigestSourceV1(workspace:string,path:string,maximum:number,buffer:Buffer,consume:(bytes:Uint8Array)=>void):number{
 wardenOwnedSourceV1(workspace,path);
 const before=lstatSync(path,{bigint:true});
 if(!before.isFile()||before.nlink!==1n||before.size>BigInt(maximum)||realpathSync(path)!==path)throw Error("Warden digest requires a bounded original source file");
 const stamp=(row:typeof before)=>[row.dev,row.ino,row.nlink,row.size,row.mtimeNs,row.ctimeNs].join(":");
 const original=stamp(before),length=Number(before.size),fd=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
 try{
  if(stamp(fstatSync(fd,{bigint:true}))!==original)throw Error("Warden source moved during digest");
  for(let offset=0;offset<length;){
   const count=readSync(fd,buffer,0,Math.min(length-offset,buffer.length),offset);
   if(count===0)throw Error("Warden source was truncated during digest");
   consume(buffer.subarray(0,count));offset+=count;
  }
  if(readSync(fd,buffer,0,1,length)!==0||stamp(fstatSync(fd,{bigint:true}))!==original||
     stamp(lstatSync(path,{bigint:true}))!==original||realpathSync(path)!==path)throw Error("Warden source moved during digest");
  return length;
 }finally{closeSync(fd);}
}

/** 🧬️ Hashes the original files in the live authored inventory, in order, for matching a successor's private handover proof. */
export function hostWardenCodeDigestV1(workspace=OWN_WORKSPACE,loopDirectory=dirname(fileURLToPath(import.meta.url))):string{
 const root=realpathSync(workspace),inside=relative(resolve(workspace),resolve(loopDirectory)),base=wardenOwnedSourceV1(root,resolve(root,inside));
 const inventory=resolve(base,WARDEN_SOURCE_INVENTORY_V1),chunks:Buffer[]=[],limits=WARDEN_DIGEST_LIMITS_V1,buffer=Buffer.allocUnsafe(limits.chunkBytes);
 const inventoryBytes=readWardenDigestSourceV1(root,inventory,limits.maximumInventoryBytes,buffer,bytes=>chunks.push(Buffer.from(bytes)));
 const inventoryBody=Buffer.concat(chunks,inventoryBytes);chunks.length=0;
 const schema=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(inventoryBody)) as {definitions?:{Sources?:{const?:unknown};Entry?:{const?:unknown}}};
 const names=schema.definitions?.Sources?.const,entry=schema.definitions?.Entry?.const;
 if(!Array.isArray(names)||names.length>limits.maximumSources||!names.includes(WARDEN_SOURCE_INVENTORY_V1)||typeof entry!=="string"||!names.includes(entry))throw Error("Invalid Warden source inventory");
 const paths=new Set<string>(),hash=createHash("sha256");let total=0;
 for(const name of names){
  if(typeof name!=="string"||!name||name.length>limits.maximumPathCharacters||/[\\:\u0000-\u001f]/u.test(name)||posix.isAbsolute(name)||posix.normalize(name)!==name)throw Error("Invalid Warden source path");
  const path=wardenOwnedSourceV1(root,resolve(base,name));
  if(paths.has(path))throw Error("Duplicate Warden source path");
  paths.add(path);
  const remaining=limits.maximumTotalBytes-total;
  if(path===inventory){
   if(inventoryBytes>remaining)throw Error("Warden source inventory exceeds the digest budget");
   hash.update(inventoryBody);total+=inventoryBytes;
  }else total+=readWardenDigestSourceV1(root,path,Math.min(limits.maximumSourceBytes,remaining),buffer,bytes=>hash.update(bytes));
 }
 let checked=0;
 readWardenDigestSourceV1(root,inventory,limits.maximumInventoryBytes,buffer,bytes=>{
  const end=checked+bytes.byteLength;
  if(!inventoryBody.subarray(checked,end).equals(bytes))throw Error("Warden source inventory moved during digest");
  checked=end;
 });
 if(checked!==inventoryBytes)throw Error("Warden source inventory moved during digest");
 return hash.digest("hex").slice(0,16);
}

const readJson=(path:string):unknown=>{try{return JSON.parse(readFileSync(path,"utf8"));}catch{return undefined;}};
const lockStamp=(facts:BigIntStats):string|null=>facts.isFile()&&facts.nlink===1n&&facts.size<=1024n?
 [facts.dev,facts.ino,facts.size,facts.mtimeNs,facts.ctimeNs].join(":"):null;

/** 🔐️ Observes the singleton lock without opening it. Missing and unreadable are distinct. */
export function observeWardenLockV1(path:string):string|null|undefined{
 try{return lockStamp(lstatSync(path,{bigint:true}));}
 catch(error){return (error as NodeJS.ErrnoException).code==="ENOENT"?undefined:null;}
}

/** 📖️ Reads a bounded lock tied to the same physical file before and after the read. */
export function readWardenLockV1(path:string,stamp=observeWardenLockV1(path)):Readonly<{pid:number;start:string}>|null|undefined{
 if(typeof stamp!=="string")return stamp;
 let fd:number|undefined;
 try{
  fd=openSync(path,constants.O_RDONLY|(constants.O_NONBLOCK??0)|(constants.O_NOFOLLOW??0));
  const opened=fstatSync(fd,{bigint:true});
  if(lockStamp(opened)!==stamp)return null;
  const bytes=Buffer.alloc(Number(opened.size)+1);
  let length=0;
  while(length<bytes.length){
   const count=readSync(fd,bytes,length,bytes.length-length,length);
   if(count===0)break;
   length+=count;
  }
  if(length!==Number(opened.size)||lockStamp(fstatSync(fd,{bigint:true}))!==stamp)return null;
  const current=observeWardenLockV1(path);
  if(current!==stamp)return current===undefined?undefined:null;
  const value:unknown=JSON.parse(bytes.toString("utf8",0,length));
  return isHostWardenV1("Lock",value)?value as Readonly<{pid:number;start:string}>:null;
 }catch(error){return (error as NodeJS.ErrnoException).code==="ENOENT"?undefined:null;}
 finally{if(fd!==undefined)closeSync(fd);}
}

/** 📖️ Reads one fresh Warden publication; recent alarm payloads from newer Wardens are echoed without interpretation. */
export function readHostWardenStateV1(directory?:string,nowMs:number=Date.now()):HostWardenStateV1|null{
 const path=join(hostWardenDirectoryV1(directory),POLICY.stateFile),maximum=wardenSourceSchema.definitions.StatePublicationPolicy.const.maximumBytes;
 const text=readPhysicalRecordSyncV1(path,maximum);
 if(text===undefined)return null;
 try{
  const value:unknown=JSON.parse(text);
  if(value===null||typeof value!=="object"||!isHostWardenV1("State",{...value,lastAlarms:[]}))return null;
  const state=value as HostWardenStateV1;
  return hostWardenStateFreshV1(state.atMs,nowMs,POLICY.staleMilliseconds)?state:null;
 }catch{return null;}
}

const readBoundedJson=(path:string,maximum:number):unknown=>{
 const text=readPhysicalRecordSyncV1(path,maximum);
 if(text===undefined)return;
 try{return JSON.parse(text);}catch{return undefined;}
};
const readLedgerJson=(path:string):unknown=>readBoundedJson(path,capacityLedgerSchema.definitions.Protocol.const.maximumFileBytes);
const CLAIM_MAXIMUM_BYTES=wardenSourceSchema.definitions.ClaimPublicationPolicy.const.maximumBytes,CLAIM_OWNER_MAXIMUM_CHARACTERS=Math.floor(CLAIM_MAXIMUM_BYTES/8);
const writeAtomic=(path:string,text:string):void=>{const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,text);renameSync(temporary,path);};
/** 🧾️ Overwrites one closed, bounded handover result without affecting the supervisor. */
export function recordWardenHandoverStatusV1(directory:string,atMs:number,pid:number,code:string,candidateCode:string,outcome:"unready"|"source-unavailable"|"source-changed"|"candidate-lost"|"released"):void{
 try{const row={version:1,atMs,pid,code,candidateCode,outcome},text=JSON.stringify(row),policy=wardenSourceSchema.definitions.HandoverStatusPolicy.const;if(Buffer.byteLength(text)<=policy.maximumBytes&&isHostWardenV1("HandoverStatus",row))writeAtomic(join(directory,policy.file),text);}catch{}
}
/** 📖️ Reads one bounded advisory handover result and relates it to a fresh Warden state. */
export function readWardenHandoverStatusV1(directory:string|undefined,state:Pick<HostWardenStateV1,"pid"|"code">|null):Readonly<{version:1;atMs:number;pid:number;code:string;candidateCode:string;outcome:string;ownerCurrent:boolean|null}>|null{
 let fd:number|undefined;
 try{
  const policy=wardenSourceSchema.definitions.HandoverStatusPolicy.const,path=join(hostWardenDirectoryV1(directory),policy.file),before=lstatSync(path,{bigint:true});
  if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size<1n||before.size>BigInt(policy.maximumBytes))return null;
  fd=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));const opened=fstatSync(fd,{bigint:true});
  const stamp=(row:typeof before)=>[row.dev,row.ino,row.nlink,row.size,row.mtimeNs,row.ctimeNs].join(":");if(stamp(before)!==stamp(opened))return null;
  const bytes=Buffer.alloc(Number(before.size));let offset=0;while(offset<bytes.length){const count=readSync(fd,bytes,offset,bytes.length-offset,offset);if(count===0)return null;offset+=count;}
  if(stamp(before)!==stamp(fstatSync(fd,{bigint:true}))||stamp(before)!==stamp(lstatSync(path,{bigint:true})))return null;
  const value:unknown=JSON.parse(bytes.toString("utf8"));if(!isHostWardenV1("HandoverStatus",value))return null;
  const row=value as {version:1;atMs:number;pid:number;code:string;candidateCode:string;outcome:string};return Object.freeze({...row,ownerCurrent:state===null?null:state.pid===row.pid&&state.code===row.code});
 }catch{return null;}finally{if(fd!==undefined)try{closeSync(fd);}catch{}}
}
const writePrivatePause=(file:string,text:string):void=>{const temporary=`${file}.${process.pid}.tmp`;writeFileSync(temporary,text,{mode:0o600,flag:"wx"});try{renameSync(temporary,file);}finally{rmSync(temporary,{force:true});}};
/** 🧾️ Records an intent before attempting cancellation; a lost diagnostic cannot suppress the attempt. */
export function commitWardenCancelIntentV1<T>(record:unknown,write:(record:unknown)=>void,signal:()=>T,report:(error:unknown)=>void):T{
 try{write(record);}catch(error){try{report(error);}catch{}}
 return signal();
}

function wardenGrantTotalsV1(grants:readonly HostWardenGrantV1[]):Readonly<{count:number;megabytes:number}>{
 return {count:grants.length,megabytes:grants.reduce((total,grant)=>total+(grant.nestedIn===undefined?grant.reservedMegabytes:0),0)};
}

/** 🪪️ Bounds the exact grants relevant to this subject and reports any omitted rows. */
export function incidentGrantsV1(grants:readonly HostWardenGrantV1[],pid:number,ancestors:readonly number[]):HostWardenIncidentGrantsV1{
 const owners=new Set([pid,...ancestors]),matching=grants.filter(grant=>owners.has(grant.pid)),relevant=matching.filter(grant=>grant.id.length<=256).slice(0,32).map(grant=>({id:grant.id,pid:grant.pid,reservedMegabytes:grant.reservedMegabytes,...grant.startMs===undefined?{}:{startMs:grant.startMs}}));
 return {...wardenGrantTotalsV1(grants),omitted:matching.length-relevant.length,relevant};
}

const alive=(pid:number):boolean=>processPidExistsV1(pid);

/** 🚫️ The newest cancel alarm of `alarms.jsonl` within `cancelStatusWindowMilliseconds` before `nowMs` (a cancel that happened hours ago is still the sender of a death nobody reported); undefined when there is none or the log is unreadable. */
export function readHostWardenLastCancelV1(directory?:string,nowMs:number=Date.now()):HostWardenAlarmV1|undefined{
 try{
  const tail=readWardenAlarmTailV1(join(hostWardenDirectoryV1(directory),POLICY.alarmsFile),POLICY.alarmsMaximumBytes);
  if(tail===undefined)return undefined;
  const lines=tail.toString("utf8").split("\n");
  for(let at=lines.length-1;at>=0;at--){
   if(lines[at]==="")continue;
   let value:unknown;try{value=JSON.parse(lines[at]!);}catch{continue;}
   if(!isHostWardenV1("Alarm",value))continue;
   const row=value as HostWardenAlarmV1;
   if(nowMs-row.atMs>POLICY.cancelStatusWindowMilliseconds)return undefined;
   if(row.action==="cancel"&&!row.observed)return row;
  }
 }catch{}
 return undefined;
}

/** 🎟️ Reads the live grants of the capacity gate (`grants/<id>.json` beside the warden directory; the `.attached`, `.phases` and `.upgrade` files of a grant are no grants): the id, the pid that holds it, the megabytes booked for it, the start of that process, the parent id of a labeled cargo-growth reservation and the lender id of a validated nested lease. With `charge` (the authored capacity policy and the clock) a grant that retains its reservation is booked what the gate charges it (`chargedHostMegabytesV1`, its row merged with the measurements of its sidecar `<id>.stats`), the same figure the decision books and hold-and-wait releases, so the warden tolerates a decayed grant exactly as much as the gate gave away and a grant that grows back past it is the warden's to end when the host cannot carry it; without it, and for every other grant, the whole reservation. A file that is not a grant is skipped. */
export function readHostWardenGrantsV1(wardenDirectory:string,charge?:Readonly<{policy:HostCapacityPolicyV1;nowMs:number}>):readonly HostWardenGrantV1[]{
 const folder=join(dirname(wardenDirectory),"grants"),found:HostWardenGrantV1[]=[];
 try{for(const name of readdirSync(folder)){
  if(!name.endsWith(".json"))continue;
  const value=readLedgerJson(join(folder,name)) as {id?:unknown;pid?:unknown;reservedMegabytes?:unknown;startMs?:unknown;retainReservation?:unknown;operation?:unknown;label?:unknown;priority?:unknown}|undefined;
  if(value!==undefined&&value!==null&&typeof value.id==="string"&&Number.isInteger(value.pid)&&(value.pid as number)>1&&typeof value.reservedMegabytes==="number"&&value.reservedMegabytes>=0){
   const diskGrant=isHostCapacityV1("Grant",value)?value as unknown as HostGrantV1:undefined;
   const ladder=diskGrant===undefined?undefined:readLedgerJson(join(folder,value.id+HOST_GRANT_LADDER_SUFFIX_V1));
   const row=diskGrant&&isHostCapacityV1("GrantLadder",ladder)?mergeHostGrantLadderV1(diskGrant,ladder as HostGrantLadderV1):diskGrant;
   const stats=charge!==undefined&&row?.retainReservation===true&&row.footprintUnknown!==true?readLedgerJson(join(folder,value.id+".stats")):undefined;
   const charged=charge!==undefined&&row?.retainReservation===true?chargedHostMegabytesV1(charge.policy,isHostCapacityV1("GrantStats",stats)?{...row,...stats as object}:row,charge.nowMs):value.reservedMegabytes;
   const nestedIn=name===value.id+".json"?diskGrant?.nestedIn:undefined;
   const custody = row === undefined || row.foreign !== undefined || row.lentSinceMs !== undefined || !(typeof row.startMs === "number" && row.startMs > 0)
    ? undefined
    : row.operation !== "unadmitted-run" ? "explicit" : row.priority === "lent" && row.retainReservation === true ? "synthetic" : undefined;
   found.push({id:value.id,pid:value.pid as number,reservedMegabytes:Math.floor(charged),...custody === undefined ? {} : { custody },...nestedIn===undefined?{}:{nestedIn},...typeof value.startMs==="number"?{startMs:value.startMs}:{},...typeof value.label==="string"?{label:value.label}:{},...value.operation==="interactive-service"&&value.priority==="interactive"&&value.retainReservation===true&&diskGrant!==undefined?{interactiveService:true,serviceMegabytes:value.reservedMegabytes}:{},...row?.priority==="speculative"?{speculative:true}:{},...value.operation==="cargo-growth"&&typeof value.label==="string"&&value.label.startsWith("unit-growth:")?{parentId:value.label.slice(12)}:{}});
  }
 }}catch{}
 return found;
}

/** ⏳️ Reads the pids that wait at the capacity gate (`queue/<arrival>-<id>.json` beside the warden directory): the process of each pending request, except the claims the warden itself booked (`unadmitted-run`: they carry the pid of the tree they claim for and would shelter it for ever). A file that is not a request is skipped.
 * @see ../🟦️.ts `unadmittedWardenRootsV1` */
export function readHostWardenWaitersV1(wardenDirectory:string):readonly Pick<HostWardenGrantV1,"pid"|"startMs">[]{
 const folder=join(dirname(wardenDirectory),"queue"),found:Pick<HostWardenGrantV1,"pid"|"startMs">[]=[];
 try{for(const name of readdirSync(folder)){
  if(!name.endsWith(".json"))continue;
  const value=readLedgerJson(join(folder,name)) as {request?:{operation?:unknown};pid?:unknown;startMs?:unknown}|undefined;
  if(value!==undefined&&value!==null&&Number.isInteger(value.pid)&&(value.pid as number)>1&&value.request?.operation!=="unadmitted-run"){
   const startMs = isHostCapacityV1("Waiter", value) && typeof value.startMs === "number" ? value.startMs : undefined;
   found.push({pid:value.pid as number,...startMs===undefined?{}:{startMs}});
  }
 }}catch{}
 return found;
}

/** 🌐️ What the fresh state of the warden says every process outside the subjects holds (0 when no warden writes a fresh state): a trend and guard signal for status and the warden itself; admission never subtracts it from the available memory again. */
export function foreignHostMegabytesV1(directory?:string,nowMs:number=Date.now()):number{
 return readHostWardenStateV1(directory,nowMs)?.foreign?.megabytes??0;
}

const listCancels=(directory:string|undefined,nowMs:number):HostWardenCancelV1[]=>{
 const folder=join(hostWardenDirectoryV1(directory),POLICY.cancelledDirectory),found:HostWardenCancelV1[]=[];
 try{for(const name of readdirSync(folder)){
  if(!name.endsWith(".json"))continue;
  const value=readJson(join(folder,name));
  if(isHostWardenV1("Cancel",value)&&nowMs-(value as HostWardenCancelV1).atMs<=POLICY.cancelRecordMaximumAgeMilliseconds)found.push(value as HostWardenCancelV1);
 }}catch{}
 return found;
};

/** 🛟️ Writes the claim of an owner on one of its processes (schema `Claim`): the memory it holds for it at the capacity gate and whether the owner itself stopped it while it waits for more. The warden shelters a process within its grant and does not treat a process the owner stopped as suspended by it; the owner calls this again when the grant or the stop changes and {@link releaseHostWardenClaimV1} when the process ends. */
export function claimHostWardenSubjectV1(pid:number,claim:Readonly<{grantMegabytes?:number;stopped:boolean;owner?:string;infrastructure?:boolean}>,directory?:string,nowMs:number=Date.now()):void{
 const text=JSON.stringify({version:1,pid,atMs:nowMs,stopped:claim.stopped,...claim.grantMegabytes===undefined?{}:{grantMegabytes:Math.floor(claim.grantMegabytes)},...claim.owner===undefined?{}:{owner:claim.owner.slice(0,CLAIM_OWNER_MAXIMUM_CHARACTERS)},...claim.infrastructure===true?{infrastructure:true}:{}});
 const folder=join(hostWardenDirectoryV1(directory),POLICY.claimsDirectory);
 mkdirSync(folder,{recursive:true});
 writeAtomic(join(folder,`${pid}.json`),text);
}

/** 🛟️ Removes the claim of a process that ended. */
export function releaseHostWardenClaimV1(pid:number,directory?:string):void{
 rmSync(join(hostWardenDirectoryV1(directory),POLICY.claimsDirectory,`${pid}.json`),{force:true});
}

/** 🛟️ Reads the claims of the owners by pid (validated, not older than `claimMaximumMilliseconds`). */
export function readHostWardenClaimsV1(directory?:string,nowMs:number=Date.now()):ReadonlyMap<number,HostWardenClaimV1>{
 return readClaimsOfV1(hostWardenDirectoryV1(directory),nowMs);
}

const readClaimsOfV1=(wardenDirectory:string,nowMs:number):ReadonlyMap<number,HostWardenClaimV1>=>{
 const folder=join(wardenDirectory,POLICY.claimsDirectory),found=new Map<number,HostWardenClaimV1>();
 try{for(const name of readdirSync(folder)){
  if(!/^[1-9]\d*\.json$/u.test(name))continue;
  const value=readBoundedJson(join(folder,name),CLAIM_MAXIMUM_BYTES);
  if(!isHostWardenV1("Claim",value))continue;
  const claim=value as HostWardenClaimV1;
  if(name===`${claim.pid}.json`&&nowMs-claim.atMs<=POLICY.claimMaximumMilliseconds)found.set(claim.pid,claim);
 }}catch{}
 return found;
};

/** 🚫️ Reads the cancel record of a pid when the warden cancelled it less than `cancelRecordMaximumAgeMilliseconds` ago, so its owner can requeue instead of failing; null otherwise. */
export function readHostWardenCancelV1(pid:number,directory?:string,nowMs:number=Date.now()):HostWardenCancelV1|null{
 let best:HostWardenCancelV1|null=null;
 for(const record of listCancels(directory,nowMs))if(record.pid===pid&&(best===null||record.atMs>best.atMs))best=record;
 return best;
}

/** 🚫️ Reads every cancel record written at or after `sinceMs` (newest first): the warden cancels the leaf (`rustc`), not the root of a task, so an owner matches the records of its task by the `command` they carry. */
export function readHostWardenCancelsSinceV1(sinceMs:number,directory?:string,nowMs:number=Date.now()):readonly HostWardenCancelV1[]{
 return listCancels(directory,nowMs).filter(record=>record.atMs>=sinceMs).sort((a,b)=>b.atMs-a.atMs);
}

/** 🧯️ Reads every cancel record written at or after `sinceMs` for a process below `ancestor` (newest first): the owner of a build tells the cancels that hit its own process tree by its pid, whatever the command lines say. */
export function readHostWardenCancelsBelowV1(ancestor:number,sinceMs:number,directory?:string,nowMs:number=Date.now()):readonly HostWardenCancelV1[]{
 return readHostWardenCancelsSinceV1(sinceMs,directory,nowMs).filter(record=>record.ancestors.includes(ancestor));
}

/** 🧯️ The typed failure of a build whose processes the warden cancelled (`code` `host-warden-cancelled`): its message is the English and the German text of `formatHostWardenCancelFailureV1`, `cancels` the records and `retries` the times it was already queued again (see {@link retryAfterHostWardenCancelV1}). */
export class HostWardenCancelledErrorV1 extends Error{
 readonly code="host-warden-cancelled" as const;
 readonly cancels:readonly HostWardenCancelV1[];
 readonly retries:number;
 constructor(cancels:readonly HostWardenCancelV1[],retries:number=0){super(["en","de"].map(language=>formatHostWardenCancelFailureV1(language as "en"|"de",cancels,retries)).join("\n"));this.name="HostWardenCancelledErrorV1";this.cancels=cancels;this.retries=retries;}
}

/** 🧯️ Throws {@link HostWardenCancelledErrorV1} when the warden cancelled a process below `ancestor` since `sinceMs`; returns otherwise. */
export function requireNoHostWardenCancelBelowV1(ancestor:number,sinceMs:number,directory?:string,nowMs:number=Date.now()):void{
 const cancels=readHostWardenCancelsBelowV1(ancestor,sinceMs,directory,nowMs);
 if(cancels.length>0)throw new HostWardenCancelledErrorV1(cancels);
}

/** 🔁️ What {@link retryAfterHostWardenCancelV1} needs besides the work: the warden directory, the report line sink, the cancel signal and the clock and sleep (tests replace them). */
export type HostWardenRetryOptionsV1=Readonly<{directory?:string;report:(line:string)=>void;signal?:AbortSignal;policy?:HostWardenPolicyV1;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>}>;

const sleepAbortable=(milliseconds:number,signal?:AbortSignal):Promise<void>=>new Promise((resolve,reject)=>{
 if(signal?.aborted){reject(signal.reason);return;}
 const abort=():void=>{clearTimeout(timer);reject(signal!.reason);},timer=setTimeout(()=>{signal?.removeEventListener("abort",abort);resolve();},milliseconds);
 signal?.addEventListener("abort",abort,{once:true});
});

/** 🔁️ Runs `run` and, when the warden cancelled a process of the run for the memory the host lacked ({@link hostWardenCancelRetryableV1}), queues it again instead of failing: the run reports the bilingual line, waits for a calm host (the state of the warden is polled every `requeuePollMilliseconds`, progress is reported each poll and the wait is cancellable through `signal`, at most `requeueCalmMaximumSeconds`; an absent warden counts as calm) and calls `run` again, which admits itself through the capacity gate again. After `requeueMaximumAttempts` attempts, for a cancel of a cap or a ceiling and for every other error, the failure is thrown (the typed failure carries the number of retries). `run` receives the attempt number and the time that attempt started, the `sinceMs` of {@link requireNoHostWardenCancelBelowV1}.
 * @see ./../🧬️schema/🔣️.json */
export async function retryAfterHostWardenCancelV1<T>(run:(attempt:number,startedMs:number)=>Promise<T>,options:HostWardenRetryOptionsV1):Promise<T>{
 const policy=options.policy??POLICY,now=options.now??Date.now,sleep=options.sleep??sleepAbortable,maximum=policy.requeueMaximumAttempts;
 for(let attempt=1;;attempt++){
  const startedMs=now();
  try{return await run(attempt,startedMs);}
  catch(error){
   if(!(error instanceof HostWardenCancelledErrorV1))throw error;
   if(attempt>=maximum||!hostWardenCancelRetryableV1(error.cancels))throw attempt>1?new HostWardenCancelledErrorV1(error.cancels,attempt-1):error;
   if(options.signal?.aborted)throw options.signal.reason;
   const kinds=[...new Set(error.cancels.map(record=>record.kind))].join(", ");
   options.report(formatHostWardenRequeueV1("wait",{count:error.cancels.length,kinds,attempt:attempt+1,maximum}));
   const limit=policy.requeueCalmMaximumSeconds,waitStart=now();
   for(;;){
    if(options.signal?.aborted)throw options.signal.reason;
    const state=readHostWardenStateV1(options.directory,now());
    if(state===null||state.level==="calm"&&!state.hold)break;
    const seconds=Math.floor((now()-waitStart)/1000);
    if(seconds>=limit)break;
    options.report(formatHostWardenRequeueV1("waiting",{seconds,limit}));
    await sleep(policy.requeuePollMilliseconds,options.signal);
   }
   options.report(formatHostWardenRequeueV1("admit",{attempt:attempt+1,maximum}));
  }
 }
}

/** 🪞️ The record a worker mirrors to the group store: the fresh state of the warden as written, else `{"version":1,"atMs":<now>,"absent":true}`, so the coordinator tells no warden from no record. */
export function currentHostWardenMirrorV1(directory?:string,nowMs:number=Date.now()):HostWardenMirrorV1{
 return readHostWardenStateV1(directory,nowMs)??{version:1,atMs:nowMs,absent:true};
}

/** 📖️ Reads a mirrored `memory.json` (validated against schema `Mirror`); null when absent or invalid. */
export function readHostWardenMirrorV1(path:string):HostWardenMirrorV1|null{
 const value=readBoundedJson(path,wardenSourceSchema.definitions.StatePublicationPolicy.const.maximumBytes);
 return value!==undefined&&isHostWardenV1("Mirror",value)?value as HostWardenMirrorV1:null;
}

/** 🏷️ Replaces the resident set a `ps` row carries by what the kernel charges the process (schema `ProcessRow`): on macOS the `phys_footprint` of every readable process through the native port (about two microseconds per process, a process it cannot read keeps its resident set), on Linux the proportional plus swapped proportional set size of the processes whose resident set reaches `chargeMinimumKilobytes` (the kernel walks the page tables per read, and below the minimum the difference is smaller than the noise of the cap), anywhere else the rows as they are. */
export async function chargeWardenRowsV1(platform:NodeJS.Platform,rows:readonly HostWardenRowV1[],ports:Readonly<{darwin?:DarwinFootprintPortV1|null;read?:HostTextReaderV1;minimumKilobytes?:number}>={}):Promise<readonly HostWardenRowV1[]>{
 if(platform==="darwin"){
  const port=ports.darwin===undefined?systemDarwinFootprintPortV1(platform):ports.darwin;
  if(port===null)return rows;
  return rows.map(row=>{
   const bytes=port.footprint(row.pid);
   if(bytes===null)return row;
   const memoryKilobytes=Math.floor(bytes/1024);
   return {...row,memoryKilobytes,nonresidentKilobytes:Math.max(0,memoryKilobytes-row.memoryKilobytes)};
  });
 }
 if(platform==="linux"){
  const minimum=ports.minimumKilobytes??HOST_WARDEN_TABLE_V1.chargeMinimumKilobytes,charged=await readLinuxChargesV1(rows.filter(row=>row.stopped||row.memoryKilobytes>=minimum).map(row=>row.pid),ports.read??readHostTextV1);
  return rows.map(row=>{
   const charge=charged.get(row.pid);
   if(charge===undefined)return row;
   return {...row,memoryKilobytes:charge.resident+(charge.swapped??0),...charge.swapped===undefined?{}:{nonresidentKilobytes:charge.swapped}};
  });
 }
 return rows;
}

/** 🏭️ The default ports: the real machine. The host sample uses the authored capacity policy. The process table uses native Windows private usage and a census-only epoch birth, or the POSIX table with kernel memory charges. Signals go through `process.kill`. */
export function defaultHostWardenPortsV1(options:Readonly<{hostPolicy:HostCapacityPolicyV1;directory?:string;observe?:boolean;platform?:NodeJS.Platform}>):HostWardenPortsV1{
 const platform=options.platform??process.platform,directory=hostWardenDirectoryV1(options.directory);
 const swapHistory:{atMs:number;used:number}[]=[],compressedHistory:{atMs:number;used:number}[]=[];let evidence:Readonly<{atMs:number;availableObserved:boolean}>|undefined,previous:Readonly<{atMs:number;swappedOutMegabytes:number|null}>|undefined,swapRead:Readonly<{atMs:number;facts:Pick<HostWardenHostV1,"swapFreeMegabytes"|"swapVolumeFreeMegabytes"|"swapFileMegabytes">}>|undefined;const commands=new Map<string,string>();
 const probe=currentHostProbeV1(),quick={...probe,run:(command:string,args:readonly string[],signal?:AbortSignal)=>command.endsWith("hdiutil")||args.includes("kern.num_files")?Promise.reject(Error("skipped")):probe.run(command,args,signal)};
 return Object.freeze({
  directory,now:Date.now,sampleEvidence:()=>evidence,sleep:sleepUnlessAborted,daemons:systemDaemonPortV1(platform),services:relaunchableServicePortV1(platform),footprint:pid=>observeTreeMegabytesV1(pid),write:(line:string)=>{process.stderr.write(line+"\n");},
  mode:()=>options.observe?"observe" as const:(()=>{try{const text=readFileSync(join(directory,POLICY.modeFile),"utf8").trim();if(text==="observe"||text==="enforce")return text;}catch{}return POLICY.defaultMode as "observe"|"enforce";})(),
  sample:async()=>{
   const sampled=await readWardenHostSampleV1(options.hostPolicy,quick,previous),record:HostSampleRecordV1=sampled.record,interval=previous===undefined?0:Math.round(record.host.atMs-previous.atMs);
   previous={atMs:record.host.atMs,swappedOutMegabytes:record.swappedOutMegabytes};evidence=sampled.evidence;
   const host=record.host as typeof record.host&{compressedMegabytes?:number|null};
   const now=Date.now();
   if(swapRead===undefined||now-swapRead.atMs>=HOST_WARDEN_SWAP_V1.intervalMilliseconds||now<swapRead.atMs)swapRead={atMs:now,facts:await readWardenSwapV1(platform,probe)};
   if(host.swapUsedMegabytes!==null){
    if(swapHistory.length>0&&now<swapHistory.at(-1)!.atMs)swapHistory.length=0;
    swapHistory.push({atMs:now,used:host.swapUsedMegabytes});
    for(const horizon=now-POLICY.swapGrowthWindowSeconds*1000;swapHistory.length>2&&swapHistory[1]!.atMs<=horizon;)swapHistory.shift();
   }
   const growth=swapGrowthWardenV1(swapHistory,POLICY.swapGrowthWindowSeconds);
   if(host.compressedMegabytes!=null){
    if(compressedHistory.length>0&&now<compressedHistory.at(-1)!.atMs)compressedHistory.length=0;
    compressedHistory.push({atMs:now,used:host.compressedMegabytes});
    for(const horizon=now-POLICY.compressedGrowthWindowSeconds*1000;compressedHistory.length>2&&compressedHistory[1]!.atMs<=horizon;)compressedHistory.shift();
   }
   const compressedGrowth=swapGrowthWardenV1(compressedHistory,POLICY.compressedGrowthWindowSeconds);
   return{totalMegabytes:host.totalMegabytes,availableMegabytes:host.availableMegabytes,swapUsedMegabytes:host.swapUsedMegabytes,swapOutMegabytesPerSecond:host.swapOutMegabytesPerSecond,compressedMegabytes:host.compressedMegabytes??null,pressure:host.pressure,...swapRead.facts,...interval>0?{intervalMilliseconds:interval}:{},...growth===null?{}:{swapGrowthMegabytesPerMinute:Math.round(growth*10)/10},...compressedGrowth===null?{}:{compressedGrowthMegabytesPerMinute:Math.round(compressedGrowth*10)/10}};
  },
  table:async()=>{
    if(platform==="win32")return(await readHostProcessRowsV1(platform)).map(row=>({pid:row.pid,parent:row.ppid,group:row.pid,memoryKilobytes:row.kilobytes,stopped:false,elapsedSeconds:0,start:"",command:row.command,...row.residentKilobytes===undefined?{}:{residentKilobytes:row.residentKilobytes},...row.birthEpochMs===undefined?{}:{birthEpochMs:row.birthEpochMs}}));
   const table=HOST_WARDEN_TABLE_V1,rows=parseWardenProcessTableV1(await runPs(table.quickArguments,platform)),key=(row:HostWardenRowV1)=>`${row.pid}.${row.start}`;
   const young=new Map<string,string>(),missing=rows.filter(row=>!commands.has(key(row)));
   if(missing.length>0){
    const found=new Map<number,string>();
    for(const line of(await runPs(missing.length>=table.commandAllMinimum?["-A",...table.commandArguments]:[...table.commandArguments,"-p",missing.map(row=>row.pid).join(",")],platform,true)).split("\n")){const match=/^\s*(\d+)\s(.*)$/u.exec(line);if(match)found.set(Number(match[1]),match[2]!);}
    for(const row of missing){const command=found.get(row.pid)??"";if(row.elapsedSeconds>=table.commandSettledSeconds&&!command.startsWith("("))commands.set(key(row),command);else young.set(key(row),command);}
   }
   const live=new Set(rows.map(key));for(const known of[...commands.keys()])if(!live.has(known))commands.delete(known);
   return chargeWardenRowsV1(platform,rows.map(row=>({...row,residentKilobytes:row.memoryKilobytes,command:commands.get(key(row))??young.get(key(row))??""})));
  },
  signal:(pid:number,name:"SIGSTOP"|"SIGCONT"|"SIGKILL"|"SIGTERM",reason?:string)=>{sendRecordedSignalV1(pid,name,reason??"warden "+name);},
  admit:request=>admitUnadmittedTreeV1(request,{hostPolicy:options.hostPolicy,...options.directory===undefined?{}:{directory:options.directory}}),
  release:releaseUnadmittedTreeV1,
 });
}

/** 🪪️ A live explicit grant covers only the exact process birth on the exact boot. */
export function explicitGrantCoversWardenV1(owner:Readonly<{pid:number;startMs:number;bootAtMs:number}>,grant:Pick<HostGrantV1,"pid"|"startMs"|"bootAtMs"|"operation"|"lentSinceMs"|"foreign">):boolean{
 return owner.pid>0&&owner.startMs>0&&owner.bootAtMs>0&&grant.pid===owner.pid&&grant.startMs===owner.startMs&&grant.bootAtMs===owner.bootAtMs&&grant.operation!=="unadmitted-run"&&grant.lentSinceMs===undefined&&grant.foreign===undefined;
}

/** 🪪️ Decides adoption only from grants of the exact process birth and boot; a foreign row for that PID fails closed. */
export function wardenAdoptionDispositionV1(owner:Readonly<{pid:number;startMs:number;bootAtMs:number}>,grants:readonly Pick<HostGrantV1,"pid"|"startMs"|"bootAtMs"|"operation"|"lentSinceMs"|"foreign"|"reservedMegabytes">[],megabytes:number):"new"|"covered"|"granted"|"refused"{
 if(!Number.isSafeInteger(owner.pid)||owner.pid<=0||!Number.isSafeInteger(owner.startMs)||owner.startMs<=0||!Number.isSafeInteger(owner.bootAtMs)||owner.bootAtMs<=0||!Number.isFinite(megabytes)||megabytes<=0)return"refused";
 if(grants.some(row=>row.pid===owner.pid&&row.foreign!==undefined))return"refused";
 if(grants.some(row=>explicitGrantCoversWardenV1(owner,row)))return"covered";
 const existing=grants.filter(row=>row.pid===owner.pid&&row.startMs===owner.startMs&&row.bootAtMs===owner.bootAtMs&&row.operation==="unadmitted-run"&&row.lentSinceMs===undefined);
 return existing.length===0?"new":existing.some(row=>row.reservedMegabytes>=megabytes)?"granted":"refused";
}

const UNADMITTED_HOLDS_V1=new Map<string,AbortController>();
/** 🕊️ Gives back the grant the warden booked for a tree (`admitUnadmittedTreeV1`) while its process still lives: the hold ends and the grant file goes, as when the process dies. False when the warden holds none for that process birth.
 * @see ../🟦️.ts `idleOrphanWardenRootsV1` */
export function releaseUnadmittedTreeV1(request:Readonly<{pid:number;start:string}>):boolean{
 const key=`${request.pid}.${request.start}`,controller=UNADMITTED_HOLDS_V1.get(key);
 if(controller===undefined)return false;
 UNADMITTED_HOLDS_V1.delete(key);controller.abort();return true;
}

/** 🛂️ Books a grant at the capacity gate for a heavy tree that runs without one: the same queue and the same decision as `repo capacity run` (a retained reservation of the lent class, held by the pid of the tree and ended with it, refused while the warden holds or the host cannot carry the reservation). The answer is `granted` once the grant is written, `covered` when the exact live explicit grant already covers the process, and `refused` when the gate says no. Never throws. */
export async function admitUnadmittedTreeV1(request:HostWardenAdmitRequestV1,options:Pick<HostCapacityPortsV1,"sample">&Readonly<{hostPolicy:HostCapacityPolicyV1;directory?:string;sleep?:(milliseconds:number)=>Promise<void>}>):Promise<"granted"|"covered"|"refused">{
 try{
  if(request.start===""||wardenProcessStartV1(request.pid)!==request.start)return"refused";
  const startMs=readProcessStartV1(request.pid);
  if(typeof startMs!=="number"||wardenProcessStartV1(request.pid)!==request.start)return"refused";
  const read=()=>readProcessStartV1(request.pid);
  const gate=await import("../../🎫️gate/🟦️.ts"),directory=options.directory??gate.hostCapacityDirectoryV1(),controller=new AbortController(),holdKey=`${request.pid}.${request.start}`,sleep=options.sleep??(milliseconds=>sleepUnlessAborted(milliseconds,controller.signal));
  let reused=false,covered=false;
  const forget=()=>{if(UNADMITTED_HOLDS_V1.get(holdKey)===controller)UNADMITTED_HOLDS_V1.delete(holdKey);};
  const result=await gate.tryHoldHostCapacityV1({directory,policy:options.hostPolicy,pid:request.pid,holder:{startMs,read},...options.sample===undefined?{}:{sample:options.sample},control:{signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined},warden:()=>readHostWardenStateV1(directory),
   review:(host,grants)=>{if(read()!==startMs)return"queue-order";const bootAtMs=readDarwinBootTimeV1(),exactStart=readDarwinProcessStartV1(request.pid);const owner=bootAtMs===undefined||exactStart!==startMs?undefined:{pid:request.pid,startMs,bootAtMs};if(owner===undefined)return grants.some(row=>row.pid===request.pid)?"queue-order":{host,grants};const disposition=wardenAdoptionDispositionV1(owner,grants,request.megabytes);if(disposition==="new")return{host,grants};covered=disposition==="covered";reused=disposition==="granted";return"queue-order";},
   request:{id:gate.newHostCapacityIdV1(),operation:"unadmitted-run",priority:"lent",minimumJobs:1,preferredJobs:1,fixedMegabytes:request.megabytes,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,label:request.label.replace(/\p{Cc}/gu," ").slice(0,120)||request.kind}},
   async()=>{while(!controller.signal.aborted){const current=read();if(current!=="unknown"&&current!==startMs){controller.abort();return;}await sleep(POLICY.respawnPollMilliseconds);}});
  if(!result.admit)return covered?"covered":reused?"granted":"refused";
  if(UNADMITTED_HOLDS_V1.has(holdKey)){controller.abort();result.finished.catch(()=>undefined);return"refused";}
  UNADMITTED_HOLDS_V1.set(holdKey,controller);
  result.finished.catch(()=>undefined).finally(forget);
  return"granted";
 }catch{return"refused";}
}

/** 🧘️ Waits while the warden holds new work (its fresh state says hold, see {@link hostWardenHoldsV1}) before a process restarts itself (a slice worker, a stage): the restart loop of an owner never feeds the pressure it was cancelled for. Returns the milliseconds waited; at most `respawnHoldMaximumSeconds`, polled every `respawnPollMilliseconds`, ended by `signal`; an absent or stale warden never holds. `report` gets the bilingual line once.
 * @see ../🧬️schema/🔣️.json (`respawnHoldMaximumSeconds`) */
export async function awaitHostWardenCalmV1(options:Readonly<{operation:string;signal?:AbortSignal;directory?:string;policy?:HostWardenPolicyV1;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;state?:()=>HostWardenStateV1|null;report?:(line:string)=>void}>):Promise<number>{
 const policy=options.policy??POLICY,now=options.now??Date.now,sleep=options.sleep??sleepUnlessAborted,read=options.state??(()=>readHostWardenStateV1(options.directory,now())),began=now();
 let said=false;
 for(;;){
  if(options.signal?.aborted)return now()-began;
  const state=read(),waited=now()-began;
  if(state===null||!hostWardenHoldsV1(policy,state,policy.holdMinimumMegabytes,now(),options.operation)||waited>=policy.respawnHoldMaximumSeconds*1000)return waited;
  if(!said&&options.report!==undefined){said=true;options.report((["en","de"] as const).map(language=>formatHostWardenHoldV1(language,options.operation,state)).join(" / "));}
  await sleep(policy.respawnPollMilliseconds,options.signal);
 }
}

/** 💱️ Reads the free swap and the free space of the swap volume of this machine through the commands of schema `Swap`; a command that fails leaves its number null. */
export async function readWardenSwapV1(platform:NodeJS.Platform,probe:Readonly<{run:(command:string,args:readonly string[])=>Promise<string>;read:(path:string)=>Promise<string|null>}>):Promise<Pick<HostWardenHostV1,"swapFreeMegabytes"|"swapVolumeFreeMegabytes"|"swapFileMegabytes">>{
 const swap=HOST_WARDEN_SWAP_V1;
 if(platform==="darwin"){
  const usage=await probe.run(swap.darwin.usage[0]!,swap.darwin.usage.slice(1)).catch(()=>null);
  const fileSize=await probe.run(swap.darwin.fileSize[0]!,swap.darwin.fileSize.slice(1)).catch(()=>null);
  let disk:string|null=null;
  for(const volume of swap.darwin.volumes){disk=await probe.run(swap.darwin.disk[0]!,[...swap.darwin.disk.slice(1),volume]).catch(()=>null);if(disk!==null)break;}
  return parseWardenSwapV1(platform,{usage,disk,fileSize});
 }
 if(platform==="linux")return parseWardenSwapV1(platform,{meminfo:await probe.read(swap.linux.meminfo).catch(()=>null)});
 return parseWardenSwapV1(platform,{});
}
const runPs=(args:readonly string[],platform:NodeJS.Platform,vanished=false):Promise<string>=>new Promise((done,fail)=>execFile(HOST_WARDEN_TABLE_V1.command,[...args],{windowsHide:true,maxBuffer:64*MEGABYTE,encoding:"utf8",timeout:POLICY.commandMilliseconds,env:{...process.env,...wardenLocale(platform)}},(error,stdout)=>error&&stdout.length===0&&!vanished?fail(error):done(stdout)));
const percentile=(values:readonly number[],share:number):number=>{if(!values.length)return 0;const sorted=[...values].sort((a,b)=>a-b);return sorted[Math.min(sorted.length-1,Math.floor(sorted.length*share))]!;};
const round=(value:number,digits=2):number=>Math.round(value*10**digits)/10**digits;

type Record1=Readonly<{id:string;pid:number;start:string;kind:string;sinceMs:number}>;
type MemberV1=Readonly<{pid:number;start:string}>;
type SuspensionV1=Record1&Readonly<{members:readonly MemberV1[]}>;

const SIGNALS=["SIGSTOP","SIGCONT","SIGKILL","SIGTERM"] as const;
type SignalNameV1=typeof SIGNALS[number];

/** 🛟️ Sends SIGCONT to what a suspension stopped: every recorded process whose start text still matches (read from `rows`, or from `startOf` when the table could not be read, so a reused pid is never signalled) and the current tree below the recorded root. A process that is gone is skipped. With `stoppedOnly` only processes the table shows stopped are signalled. */
export function resumeHostWardenSuspensionV1(entry:SuspensionV1,rows:readonly HostWardenRowV1[],ports:Readonly<{signal:(pid:number,name:SignalNameV1)=>void;startOf:(pid:number)=>string}>,tables:HostWardenTablesV1=HOST_WARDEN_TABLES_V1,stoppedOnly:boolean=false,beforeContinue?:(members:readonly MemberV1[])=>void):void{
 const byPid=new Map(rows.map(row=>[row.pid,row] as const)),pids=new Set<number>(),known=rows.length>0;
 const matches=(pid:number,start:string):boolean=>known?byPid.get(pid)?.start===start&&(!stoppedOnly||byPid.get(pid)!.stopped):ports.startOf(pid)===start;
 for(const member of entry.members)if(matches(member.pid,member.start))pids.add(member.pid);
 if(known&&matches(entry.pid,entry.start))for(const pid of planWardenSignalsV1(rows,{pid:entry.pid,scope:tables.kinds.find(kind=>kind.name===entry.kind)?.scope??"tree"},tables,new Set([process.pid])))if(!stoppedOnly||byPid.get(pid)?.stopped)pids.add(pid);
 const recorded=new Map(entry.members.map(member=>[member.pid,member]));
 if(!recorded.has(entry.pid))recorded.set(entry.pid,{pid:entry.pid,start:entry.start});
 beforeContinue?.([...recorded.values()].filter(member=>pids.has(member.pid)));
 for(const pid of pids)ports.signal(pid,"SIGCONT");
}

const suspensionsFolder=(directory:string,policy:HostWardenPolicyV1):string=>join(directory,policy.suspensionsDirectory);
const readSuspensions=(path:string):{pid:number;start:string;entries:SuspensionV1[]}|undefined=>{
 const value=readJson(path) as {pid?:unknown;start?:unknown;entries?:unknown}|undefined;
 if(value===undefined||value===null||typeof value!=="object"||!Array.isArray(value.entries))return undefined;
 const entries:SuspensionV1[]=[];
 for(const item of value.entries as Record<string,unknown>[]){
  if(item===null||typeof item!=="object"||!Number.isInteger(item.pid))continue;
  const members=(Array.isArray(item.members)?item.members as Record<string,unknown>[]:[]).filter(member=>member!==null&&typeof member==="object"&&Number.isInteger(member.pid)&&typeof member.start==="string").map(member=>({pid:member.pid as number,start:member.start as string}));
  entries.push({id:String(item.id??""),pid:item.pid as number,start:typeof item.start==="string"?item.start:"",kind:String(item.kind??""),sinceMs:typeof item.sinceMs==="number"?item.sinceMs:0,members});
 }
 return{pid:Number(value.pid),start:typeof value.start==="string"?value.start:"",entries};
};

/** 🪪️ Whether a live warden holds `pid` suspended: read from the suspension journals (`suspensions/<warden pid>.json`, the warden's own record written before every stop and removed after every release), never from the process state, so a stop by the owner itself is not mistaken for the warden's. The journal of a dead warden holds nothing (the next warden adopts it). The subject is held when it is the recorded root or one of its recorded members. */
export function hostWardenHoldsProcessV1(pid:number,options:Readonly<{directory?:string;policy?:HostWardenPolicyV1;startOf?:(pid:number)=>string;alive?:(pid:number)=>boolean}>={}):boolean{
 const folder=suspensionsFolder(options.directory??hostWardenDirectoryV1(),options.policy??POLICY),isAlive=options.alive??alive,startOf=options.startOf??(owner=>wardenProcessStartV1(owner));
 let names:string[];
 try{names=readdirSync(folder).filter(name=>name.endsWith(".json"));}catch{return false;}
 for(const name of names){
  const owner=Number(name.slice(0,-5)),journal=readSuspensions(join(folder,name));
  if(journal===undefined||!Number.isInteger(owner)||owner<1||!isAlive(owner)||journal.start!==""&&startOf(owner)!==journal.start)continue;
  if(journal.entries.some(entry=>entry.pid===pid||entry.members.some(member=>member.pid===pid)))return true;
 }
 return false;
}

/** 🛟️ Adopts the suspensions of dead wardens: every `suspensions/<pid>.json` whose owner is gone (its pid does not exist or its start text differs) has its recorded processes resumed ({@link resumeHostWardenSuspensionV1}) and is removed; the file of a live owner and of `self` is left alone. The read is lenient (no schema check), so a journal written by another version of the code is adopted all the same. `rows` is read only when an orphan exists. Returns the resumed subjects. Run by every warden at start and on every tick, and by every ensure, so a stopped process never outlives its owner. */
export function adoptHostWardenSuspensionsV1(options:Readonly<{directory:string;rows:()=>readonly HostWardenRowV1[];signal:(pid:number,name:SignalNameV1)=>void;startOf?:(pid:number)=>string;self?:number;write?:(line:string)=>void;policy?:HostWardenPolicyV1;tables?:HostWardenTablesV1;platform?:NodeJS.Platform}>):readonly SuspensionV1[]{
 const folder=suspensionsFolder(options.directory,options.policy??POLICY),startOf=options.startOf??(pid=>wardenProcessStartV1(pid,options.platform)),adopted:SuspensionV1[]=[];
 let names:string[];
 try{names=readdirSync(folder).filter(name=>name.endsWith(".json"));}catch{return adopted;}
 let rows:readonly HostWardenRowV1[]|undefined;
 for(const name of names){
  const path=join(folder,name),owner=Number(name.slice(0,-5)),journal=readSuspensions(path);
  if(owner===options.self)continue;
  const start=journal?.start??"";
  if(Number.isInteger(owner)&&owner>0&&alive(owner)&&(start===""||startOf(owner)===start))continue;
  if(journal!==undefined){
   rows??=options.rows();
   for(const entry of journal.entries){
    const warden={pid:process.pid,start:startOf(process.pid)},resumedAtMs=Date.now();
    resumeHostWardenSuspensionV1(entry,rows,{signal:options.signal,startOf},options.tables,false,resumed=>{
     for(const subject of resumed)if(!publishWardenPauseWithRetryV1(options.directory,{version:1,subject,warden,suspendedAtMs:entry.sinceMs,resumedAtMs},writePrivatePause))try{options.write?.(`[warden] pause proof failed before release / Pausennachweis vor Freigabe fehlgeschlagen: ${subject.pid}`);}catch{}
    });
    adopted.push(entry);
    for(const language of["en","de"] as const)options.write?.(formatHostWardenNoticeV1(language,"left",{kind:entry.kind,pid:entry.pid}));
   }
  }
  rmSync(path,{force:true});
 }
 return adopted;
}

const readTableSync=(platform:NodeJS.Platform):readonly HostWardenRowV1[]=>{
 if((HOST_WARDEN_PLATFORMS_V1.observeOnly as readonly string[]).includes(platform))return[];
 const table=HOST_WARDEN_TABLE_V1,done=spawnSync(table.command,[...table.quickArguments],{windowsHide:true,encoding:"utf8",maxBuffer:64*MEGABYTE,timeout:POLICY.commandMilliseconds,env:{...process.env,...wardenLocale(platform)}});
 return parseWardenProcessTableV1(done.stdout??"");
};

/** 🪢️ Finds the Warden and its ancestors in one process observation. */
export function wardenExcludedAncestorsV1(rows:readonly Pick<HostWardenRowV1,"pid"|"parent">[],pid:number):ReadonlySet<number>{
 const parents=new Map<number,number>();
 for(const row of rows)parents.set(row.pid,row.parent);
 const found=new Set([pid]);
 for(let parent=parents.get(pid);parent!==undefined&&!found.has(parent)&&parent>0;parent=parents.get(parent))found.add(parent);
 return found;
}

/** 🔁️ Runs the host warden until it has no subject for `idleMilliseconds`, its sources changed, the signal aborts, another warden holds the lock or `maxTicks` ticks ran. Every tick samples the host and the process table, classifies the subjects, decides, and for each action writes its record first (the journal `suspensions/<pid>.json` with every process it is about to stop, which a failed write turns into no suspension, and `state.json` with the suspended set; the `cancelled/<pid>.<start digest>.json` record for a cancel), then signals (suspend: SIGSTOP to the tree, parent first; resume: SIGCONT; cancel: SIGCONT, then the signal of the kind), then appends the alarm to `alarms.jsonl` and writes it to the standard error in English and German. A resume writes the state after its signal, so a crash never loses a stopped process. In observe mode, and on a platform that cannot suspend, nothing is signalled and alarms are marked observed. Every exit path (idle, code, signal, limit, an error) resumes what this run suspended whatever the mode, with the recorded start texts when the table cannot be read; a switch to observe resumes it at once; a process whose subject vanished or was resumed by its owner is resumed with its recorded members. A starting warden and every tick adopt the journal of any dead warden ({@link adoptHostWardenSuspensionsV1}), as does every {@link ensureHostWardenV1}, so a process the warden stopped never outlives the warden that owns it.
 * @see ../🧬️schema/🔣️.json */
export async function runHostWardenLoopV1(options:HostWardenLoopOptionsV1):Promise<HostWardenLoopResultV1>{
 const ports=options.ports,policy=options.policy??POLICY,tables=options.tables??HOST_WARDEN_TABLES_V1,platform=options.platform??process.platform,directory=ports.directory;

 const daemonWatch=ports.daemons===undefined||ports.daemons===null?undefined:createSystemDaemonWatchV1(ports.daemons,ports.write,()=>ports.mode()==="enforce");
 const serviceWatch=ports.services===undefined||ports.services===null?undefined:createRelaunchableServiceWatchV1(ports.services,ports.write,()=>mode()==="enforce",platform);
 const workspaces=options.workspaces??[OWN_WORKSPACE],stateFile=join(directory,policy.stateFile),lockFile=join(directory,policy.lockFile),alarmsFile=join(directory,policy.alarmsFile),cancelled=join(directory,policy.cancelledDirectory);
 const code=options.code??hostWardenCodeDigestV1(),observeOnly=(HOST_WARDEN_PLATFORMS_V1.observeOnly as readonly string[]).includes(platform),selfStart=wardenProcessStartV1(process.pid,platform);
 const checkpoint=createPressureCheckpointsV2(directory,code);
 const done=(reason:HostWardenLoopResultV1["reason"],ticks:number,counters:HostWardenLoopResultV1["counters"]):HostWardenLoopResultV1=>{
  for(const language of["en","de"] as const)ports.write(formatHostWardenNoticeV1(language,"stopped",{reason:formatHostWardenStopReasonV1(language,reason,{minutes:Math.round(policy.idleMilliseconds/60000)})}));
  return{reason,ticks,counters};
 };
 const tryLock=():number|undefined=>{
  for(let attempt=0;attempt<3;attempt++){
   try{writeFileSync(lockFile,JSON.stringify({pid:process.pid,start:selfStart}),{flag:"wx"});return undefined;}catch{}
   if(options.exclusiveStart)return 0;
   const held=readJson(lockFile);
   if(isHostWardenV1("Lock",held)){const holder=wardenLockHolderV1(held as {pid:number;start:string},{alive,start:pid=>wardenProcessStartV1(pid,platform)});if(holder>0)return holder;}
   rmSync(lockFile,{force:true});
  }
  return 0;
 };
 if(options.signal?.aborted||options.exclusiveStart&&(!selfStart||options.code!==undefined&&hostWardenCodeDigestV1()!==options.code))return done("signal",0,{suspended:0,resumed:0,cancelled:0});
 mkdirSync(directory,{recursive:true});
 const locked=tryLock();
 if(locked!==undefined){for(const language of["en","de"] as const)ports.write(formatHostWardenNoticeV1(language,"locked",{pid:locked}));return done("locked",0,{suspended:0,resumed:0,cancelled:0});}
 let watermark=options.watermark;
 const reported=new Set<string>(),counters={suspended:0,resumed:0,cancelled:0,ticks:0},suspended=new Map<string,Record1>(),since=new Map<string,number>(),lastAlarms:HostWardenAlarmV1[]=[],durations:number[]=[],costs:number[]=[],announced=new Set<string>(),marks:{wall:number;cpu:number}[]=[{wall:performance.now(),cpu:(process.cpuUsage().user+process.cpuUsage().system)/1000}];
 let candidate:Readonly<{code:string;deadline:number;state:{offer?:ReturnType<typeof successorOfferV1>;done:boolean}}> | undefined,handoverRetryAt=0,woken:WardenLoopOfferV1|undefined;
 const reportHandover=createWardenHandoverReporterV1(line=>ports.write(line));
 let lastResumeMs:number|undefined,lastMemoryActiveMs:number|undefined,lastGuardCancelMs:number|undefined,previous:HostWardenPreviousV1={level:"calm",calmTicks:0},nearCeiling=false,level:"calm"|"guard"|"danger"="calm",lastSubjectAt=ports.now(),lastCodeCheck=ports.now(),stopReason:HostWardenLoopResultV1["reason"]|undefined,quiet=false;
 const memoryQuietV1=(host:Parameters<typeof memorySafetyActiveV1>[1],at:number):{quietSeconds?:number}=>{if(memorySafetyActiveV1(policy,host))lastMemoryActiveMs=at;return lastMemoryActiveMs===undefined?{}:{quietSeconds:Math.floor((at-lastMemoryActiveMs)/1000)};};
 const mode=():"observe"|"enforce"=>observeOnly?"observe":ports.mode();
 const untaken=options.hostPolicy===undefined?undefined:createUntakenGrantWatchV1({directory,policy:options.hostPolicy,write:line=>ports.write(line)});
 const signalTree=(rows:readonly HostWardenRowV1[],excluded:ReadonlySet<number>,subject:Readonly<{pid:number;scope?:"process"|"group"|"tree";kind?:string}>,names:readonly("SIGSTOP"|"SIGCONT"|"SIGKILL"|"SIGTERM")[],reason?:string):readonly number[]=>{
  const pids=planWardenSignalsV1(rows,{pid:subject.pid,...subject.scope===undefined?{}:{scope:subject.scope},spareRoot:subject.kind==="granted"&&names.every(name=>name==="SIGSTOP"||name==="SIGCONT")},tables,excluded);
  for(const name of names)for(const pid of pids)ports.signal(pid,name,reason);
  return pids;
 };
 const appendAlarm=(alarm:HostWardenAlarmV1):void=>{
  appendWardenJournalLineV1(alarmsFile,JSON.stringify(alarm)+"\n",policy.alarmsMaximumBytes);
  lastAlarms.push(alarm);if(lastAlarms.length>policy.lastAlarms)lastAlarms.splice(0,lastAlarms.length-policy.lastAlarms);
  ports.write(alarm.text.en);ports.write(alarm.text.de);
 };
 let hazardAtMs=0,helplessAtMs=0;
 let others:readonly HostWardenOtherV1[]=[],foreign:Readonly<{megabytes:number;processes:number;heavy:number}>={megabytes:0,processes:0,heavy:0},booked:Readonly<{count:number;megabytes:number}>={count:0,megabytes:0};
 const repoCpu:{known:boolean;total:number;at?:number;seen:ReadonlyMap<string,number>}={known:false,total:0,seen:new Map()};
 /** ⏳️ How long this machine has been held lately, for those who ask whether waiting is worth it; loaded late and without insisting, because the guard has to start also where that folder has not arrived yet. */
 const lasting=await import("../⏳️lasting-hold/🟦️.ts").then(module=>module.createLastingHoldV1(directory)).catch(()=>undefined);
 let lastTree:ReturnType<typeof wardenTreeV1>=[];
 let lastOwned:ReadonlyMap<string,Readonly<{cpuSeconds:number;elapsedSeconds:number}>>=new Map();
 let last:{host:HostWardenHostV1;decision:ReturnType<typeof decideHostWardenV1>;subjects:readonly HostWardenSubjectV1[]}|undefined;
 const accountCpu=(owned:ReadonlyMap<string,Readonly<{cpuSeconds:number;elapsedSeconds:number}>>,now:number):void=>{
  if(owned.size>0)repoCpu.known=true;
  const span=repoCpu.at===undefined?0:(now-repoCpu.at)/1000+policy.cpuYoungSlackSeconds;
  for(const [key,row] of owned){
   const before=repoCpu.seen.get(key);
   if(before!==undefined)repoCpu.total+=Math.max(0,row.cpuSeconds-before);
   else if(repoCpu.at!==undefined&&row.elapsedSeconds<=span)repoCpu.total+=row.cpuSeconds;
  }
  repoCpu.seen=new Map([...owned].map(([key,row])=>[key,row.cpuSeconds]));repoCpu.at=now;
 };
 const writeState=(host:HostWardenHostV1,decision:Pick<ReturnType<typeof decideHostWardenV1>,"trigger"|"guardMegabytes"|"dangerMegabytes"|"resumeMegabytes"|"hold"|"swapRoomMegabytes"|"headroomMegabytes"|"headroomGuardMegabytes"|"headroomDangerMegabytes">,subjects:readonly HostWardenSubjectV1[]):void=>{
  const byKind:Record<string,{count:number;megabytes:number}>={};
  const own=subjects.filter(subject=>subject.kind!=="granted");
  for(const subject of own){const row=byKind[subject.kind]??={count:0,megabytes:0};row.count++;row.megabytes+=subject.megabytes;}
  const wall=marks.length>1?marks.at(-1)!.wall-marks[0]!.wall:0,cpu=marks.length>1?marks.at(-1)!.cpu-marks[0]!.cpu:0;
  const state={version:1,atMs:ports.now(),pid:process.pid,mode:mode(),code,host,level,hold:decision.hold,trigger:decision.trigger,others,foreign,grants:booked,guardMegabytes:decision.guardMegabytes,dangerMegabytes:decision.dangerMegabytes,resumeMegabytes:decision.resumeMegabytes,swapRoomMegabytes:decision.swapRoomMegabytes,headroomMegabytes:decision.headroomMegabytes,headroomGuardMegabytes:decision.headroomGuardMegabytes,headroomDangerMegabytes:decision.headroomDangerMegabytes,subjects:{count:own.length,megabytes:own.reduce((sum,subject)=>sum+subject.megabytes,0),...repoCpu.known?{cpuSeconds:Math.round(repoCpu.total*100)/100}:{},byKind,top:own.slice().sort((left,right)=>right.megabytes-left.megabytes||left.pid-right.pid).slice(0,8).map(subject=>{const cpu=subject.start===undefined?undefined:lastOwned.get(`${subject.pid}.${subject.start}`)?.cpuSeconds;return{pid:subject.pid,kind:subject.kind,...subject.owner===undefined?{}:{owner:subject.owner.slice(0,240)},elapsedSeconds:subject.elapsedSeconds,megabytes:subject.megabytes,...cpu===undefined?{}:{cpuSeconds:cpu}};})},suspended:[...suspended.values()],flapped:flappedCount(ports.now()),counters:{suspended:counters.suspended,resumed:counters.resumed,cancelled:counters.cancelled,ticks:counters.ticks},lastAlarms:[...lastAlarms],...(daemonWatch?.latest().length??0)>0?{daemons:daemonWatch!.latest().map(daemon=>daemonWatch!.refused(daemon.name)?{...daemon,restart:"refused" as const}:daemon)}:{},...(serviceWatch?.recent().length??0)>0?{relaunched:serviceWatch!.recent()}:{},...lastTree.length>0?{tree:lastTree}:{},overhead:{tickMillisecondsP50:round(percentile(durations,0.5)),tickMillisecondsP95:round(percentile(durations,0.95)),cpuBasisPoints:wall>0?round(cpu/wall*10000):0,residentMegabytes:round(process.memoryUsage().rss/MEGABYTE)}};
  if(!isHostWardenV1("State",state)){ports.write(`[warden] state invalid / Zustand ungültig: ${JSON.stringify(state).slice(0,200)}`);return;}
  try{writeAtomic(stateFile,JSON.stringify(state));}catch{}
  lasting?.note(decision.hold,state.atMs);
 };
 const terminating=new Map<string,{pids:readonly {pid:number;start:string}[];sinceMs:number;megabytes:number;escalate:boolean;killed:boolean}>();
 const escalateTerminations=(rows:readonly HostWardenRowV1[],now:number):ReadonlyMap<string,number>=>{
  const live=new Map(rows.map(row=>[row.pid,row.start] as const)),credit=new Map<string,number>();
  for(const [id,entry] of[...terminating]){
   const alive=entry.pids.filter(member=>live.has(member.pid)&&(member.start===""||live.get(member.pid)===member.start));
   if(alive.length===0||now-entry.sinceMs>=policy.memoryTerminateGiveUpMilliseconds){terminating.delete(id);continue;}
   if(entry.escalate&&!entry.killed&&now-entry.sinceMs>=policy.memoryTerminateGraceMilliseconds){for(const member of alive)ports.signal(member.pid,"SIGKILL",`warden-cancel escalation: ${id} still alive after the SIGTERM grace`);entry.killed=true;}
   credit.set(id,entry.megabytes);
  }
  return credit;
 };
 const flaps=new Map<string,{suspends:number[];resumedAtMs?:number}>(),growth=new Map<string,Readonly<{atMs:number;megabytes:number;growing:boolean}>>();
 const proofs=new Map<string,Readonly<{churnAtPause:number;tick:number}>>(),ineffective=new Map<string,number>(),roles=new Map<string,string>(),strikes=new Map<string,number>();
 const withHistory=(list:readonly HostWardenSubjectV1[],now:number):readonly HostWardenSubjectV1[]=>{
  for(const[id,until]of[...ineffective])if(until<=now)ineffective.delete(id);
  list=list.map(subject=>ineffective.has(wardenPauseRoleKeyV1(subject))?{...subject,canSuspend:false,pauseIneffective:true}:subject);
  const live=new Set(list.map(subject=>subject.id));for(const id of[...flaps.keys()])if(!live.has(id))flaps.delete(id);
  return list.map(subject=>{
   const known=flaps.get(subject.id);if(known===undefined)return subject;
   known.suspends=known.suspends.filter(at=>now-at<policy.flapWindowSeconds*1000);
   const resumed=known.resumedAtMs===undefined?undefined:Math.max(0,Math.floor((now-known.resumedAtMs)/1000));
   return{...subject,...known.suspends.length>0?{suspensions:known.suspends.length}:{},...resumed!==undefined&&resumed<policy.flapWindowSeconds?{resumedSeconds:resumed}:{}};
  });
 };
 const flappedCount=(now:number):number=>[...flaps.values()].filter(entry=>entry.suspends.filter(at=>now-at<policy.flapWindowSeconds*1000).length>=policy.flapMaximumSuspensions||entry.resumedAtMs!==undefined&&now-entry.resumedAtMs<policy.resumeHoldSeconds*1000).length;
 const claims=new Map<string,{firstMs:number;granted:boolean;running:boolean}>();
 const idleHistory=new Map<string,Readonly<{atMs:number;cpuSeconds:number}>>(),idleReported=new Set<string>();
 let previousGrants:readonly number[]=[];
 const flagUnadmitted=(rows:readonly HostWardenRowV1[],excluded:ReadonlySet<number>,list:readonly HostWardenSubjectV1[],grants:readonly HostWardenGrantV1[],waiting:readonly Pick<HostWardenGrantV1,"pid"|"startMs">[],now:number):readonly HostWardenSubjectV1[]=>{
  if(ports.admit===undefined)return list;
  const idlePolicy = options.hostPolicy?.memory.idle;
  if (ports.release && idlePolicy && mode() === "enforce") {
   const maximumWrapperKilobytes = 1024 * (idlePolicy.serviceKeepMegabytes ?? idlePolicy.keepMegabytes);
   for (const wrapper of coveredUnadmittedWardenClaimsV1(rows, grants, maximumWrapperKilobytes, readProcessStartV1, waiting)) ports.release(wrapper);
  }
  const held=[...grants,...previousGrants.filter(pid=>!grants.some(grant=>grant.pid===pid)&&rows.some(row=>row.pid===pid)).map(pid=>({id:"previous",pid,reservedMegabytes:0}))];previousGrants=grants.map(grant=>grant.pid);
  const candidates=unadmittedWardenRootsV1(rows,list,held,waiting,options.doors),idle=new Map(idleOrphanWardenRootsV1(idleHistory,rows,candidates,now,policy).map(entry=>[entry.subject.id,entry] as const)),roots=candidates.filter(root=>!idle.has(root.id)),ids=new Set(roots.map(root=>root.id)),flags=new Map<string,"claiming"|"refused">();
  for(const id of[...claims.keys()])if(!ids.has(id))claims.delete(id);
  for(const id of[...idleReported])if(!idle.has(id))idleReported.delete(id);
  for(const[id,entry]of idle){
   ports.release?.({pid:entry.subject.pid,start:entry.subject.start??""});
   if(idleReported.has(id))continue;
   idleReported.add(id);
   const acting=entry.kill&&mode()==="enforce";
   ports.write(`[warden] idle orphan ${entry.subject.kind} pid ${entry.subject.pid} (${entry.idleSeconds}s without processor time, parent init): claim released${acting?", ended (test dummy)":""} / verwaister Leerlauf-Baum ${entry.subject.kind} pid ${entry.subject.pid} (${entry.idleSeconds}s ohne Prozessorzeit, Elternprozess init): Zusage freigegeben${acting?", beendet (Testattrappe)":""}`);
   if(acting)signalTree(rows,excluded,{pid:entry.subject.pid,scope:"tree",kind:entry.subject.kind},["SIGKILL"],"idle-orphan");
  }
  for(const root of roots){
   let claim=claims.get(root.id);if(claim===undefined){claim={firstMs:now,granted:false,running:false};claims.set(root.id,claim);}
   if(claim.granted)continue;
   if(!claim.running&&mode()==="enforce"){
    const held=claim;held.running=true;
    void ports.admit({pid:root.pid,start:root.start??"",kind:root.kind,megabytes:Math.max(root.admission??0,policy.unadmittedNeedMinimumMegabytes,root.megabytes),label:root.owner??root.kind}).then(result=>{held.running=false;if(result==="granted")held.granted=true;},()=>{held.running=false;});
   }
   flags.set(root.id,now-claim.firstMs>=policy.unadmittedClaimSeconds*1000?"refused":"claiming");
  }
  return list.map(subject=>flags.has(subject.id)?{...subject,unadmitted:flags.get(subject.id)!}:subject);
 };
 const growthClaims=new Map<string,{atMs:number;running:boolean}>();
 const growClaims=(rows:readonly HostWardenRowV1[],list:readonly HostWardenSubjectV1[],now:number):void=>{
  if(ports.admit===undefined||mode()!=="enforce")return;
  const wanted=claimGrowthWardenV1(policy,rows,list),ids=new Set(wanted.map(entry=>entry.subject.id));
  for(const id of[...growthClaims.keys()])if(!ids.has(id)&&!growthClaims.get(id)!.running)growthClaims.delete(id);
  for(const{subject,megabytes}of wanted){
   const known=growthClaims.get(subject.id);
   if(known!==undefined&&(known.running||now-known.atMs<policy.claimGrowthCooldownSeconds*1000))continue;
   const claim={atMs:now,running:true};growthClaims.set(subject.id,claim);
   void ports.admit({pid:subject.pid,start:subject.start??"",kind:subject.kind,megabytes,label:subject.owner??subject.kind}).then(()=>{claim.running=false;},()=>{claim.running=false;});
  }
 };
 const footprints=new Map<string,Readonly<{atMs:number;megabytes:number;nested:string}>>();
 const measure=async(rows:readonly HostWardenRowV1[],subjects:readonly HostWardenSubjectV1[],now:number):Promise<readonly HostWardenSubjectV1[]>=>{
  const probe=ports.footprint;
  if(probe===undefined)return subjects;
  const capped=subjects.filter(subject=>subject.capMegabytes!==undefined&&subject.canCancel),byPid=new Map(rows.map(row=>[row.pid,row] as const)),pids=new Set(subjects.map(subject=>subject.pid)),nested=new Map<number,HostWardenSubjectV1[]>();
  for(const subject of subjects){const seen=new Set<number>();for(let at=byPid.get(subject.pid)?.parent;at!==undefined&&!seen.has(at);at=byPid.get(at)?.parent){seen.add(at);if(pids.has(at)){nested.set(at,[...nested.get(at)??[],subject]);break;}}}
  const inside=new Set<number>(),collect=(pid:number,depth:number):void=>{if(depth<16)for(const child of nested.get(pid)??[]){inside.add(child.pid);collect(child.pid,depth+1);}};
  for(const subject of capped)collect(subject.pid,0);
  const due=[...capped,...subjects.filter(subject=>inside.has(subject.pid)&&!capped.includes(subject))].sort((left,right)=>right.megabytes-left.megabytes||left.pid-right.pid).slice(0,policy.capProbeMaximum);
  const live=new Set(due.map(subject=>subject.id));
  for(const id of[...footprints.keys()])if(!live.has(id))footprints.delete(id);
  await Promise.all(due.map(async subject=>{
   const known=footprints.get(subject.id);
   const near=subject.ceiling!==undefined&&Math.max(subject.megabytes,known?.megabytes??0)*10000>=subject.ceiling.megabytes*policy.ceilingNearBasisPoints;
   const shape=(nested.get(subject.pid)??[]).map(child=>child.pid).sort((left,right)=>left-right).join(",");
   if(known!==undefined&&known.nested===shape&&!near&&now>=known.atMs&&now-known.atMs<policy.capMilliseconds)return;
   const megabytes=await probe(subject.pid).catch(()=>null);
   if(megabytes!==null)footprints.set(subject.id,{atMs:now,megabytes,nested:shape});
  }));
  const held=(subject:HostWardenSubjectV1,depth:number=0):number=>{const inner=depth>=16?[]:nested.get(subject.pid)??[],resident=subject.megabytes+inner.reduce((sum,child)=>sum+held(child,depth+1),0);return Math.max(resident,footprints.get(subject.id)?.megabytes??0);};
  return subjects.map(subject=>{const known=footprints.get(subject.id);if(known===undefined)return subject;const shape=(nested.get(subject.pid)??[]).map(child=>child.pid).sort((left,right)=>left-right).join(",");if(known.nested!==shape)return subject;const own=known.megabytes-(nested.get(subject.pid)??[]).reduce((sum,child)=>sum+held(child),0);return own>subject.megabytes?{...subject,megabytes:own}:subject;});
 };
 const ancestorsOf=(rows:readonly HostWardenRowV1[],pid:number):number[]=>{const byPid=new Map(rows.map(row=>[row.pid,row] as const)),found:number[]=[];for(let at=byPid.get(byPid.get(pid)?.parent??0);at!==undefined&&at.pid>0&&found.length<64&&!found.includes(at.pid);at=byPid.get(at.parent))found.push(at.pid);return found;};
 const startOf=ports.start??((pid:number)=>wardenProcessStartV1(pid,platform)),members=new Map<string,readonly MemberV1[]>(),journalFile=join(suspensionsFolder(directory,policy),`${process.pid}.json`);
 const writeJournal=():void=>{
  if(suspended.size===0){rmSync(journalFile,{force:true});return;}
  mkdirSync(dirname(journalFile),{recursive:true});
  writeAtomic(journalFile,JSON.stringify({version:1,pid:process.pid,start:selfStart,atMs:ports.now(),entries:[...suspended.values()].map(entry=>({...entry,members:members.get(entry.id)??[]}))}));
 };
 const savePauses=(entry:Record1,subjects:readonly MemberV1[],resumedAtMs?:number):void=>{for(const subject of subjects)try{publishWardenPauseV1(directory,{version:1,subject,warden:{pid:process.pid,start:selfStart},suspendedAtMs:entry.sinceMs,...resumedAtMs===undefined?{}:{resumedAtMs}},writePrivatePause);}catch{}};
 const releaseEntry=(entry:Record1,rows:readonly HostWardenRowV1[],stoppedOnly:boolean=false):void=>{resumeHostWardenSuspensionV1({...entry,members:members.get(entry.id)??[]},rows,{signal:ports.signal,startOf},tables,stoppedOnly,resumed=>savePauses(entry,resumed,ports.now()));};
 const forget=(id:string):void=>{suspended.delete(id);members.delete(id);};
 const resumeAll=(rows:readonly HostWardenRowV1[]):void=>{
  for(const entry of[...suspended.values()]){releaseEntry(entry,rows);forget(entry.id);}
  try{writeJournal();}catch(error){ports.write(`[warden] journal failed / Journal fehlgeschlagen: ${String((error as Error)?.message??error).split("\n")[0]}`);}
 };
 const adopt=(rows:()=>readonly HostWardenRowV1[]):void=>{try{adoptHostWardenSuspensionsV1({directory,rows,signal:ports.signal,startOf,self:process.pid,write:ports.write,policy,tables,platform});}catch{}};
 {const orphans=(()=>{try{return readdirSync(suspensionsFolder(directory,policy)).some(name=>name.endsWith(".json")&&name!==`${process.pid}.json`);}catch{return false;}})();if(orphans){const rows=await ports.table().catch(()=>[] as readonly HostWardenRowV1[]);adopt(()=>rows);}}
 if(observeOnly)for(const language of["en","de"] as const)ports.write(formatHostWardenNoticeV1(language,"observeOnly",{platform}));
 for(const language of["en","de"] as const)ports.write(formatHostWardenNoticeV1(language,"started",{pid:process.pid,mode:mode(),code,directory}));
 const protectList=():readonly string[]=>{const value=readJson(join(directory,policy.protectFile));return isHostWardenV1("Protect",value)?value as string[]:[];};
 const advanceHandover=async():Promise<boolean>=>{
  if(!candidate?.state.done)return false;
  const ready=candidate,offer=ready.state.offer,retire=(outcome:"unready"|"source-unavailable"|"source-changed"|"candidate-lost",reason?:HostWardenHandoverFailureV1):void=>{
   candidate=undefined;if(reason!==undefined)handoverRetryAt=ports.now()+policy.handoverWaitMilliseconds;
   try{offer?.cancel();}catch{}
   if(!options.signal?.aborted){recordWardenHandoverStatusV1(directory,ports.now(),process.pid,code,ready.code,outcome);if(reason!==undefined)reportHandover(ready.code,reason);}
  };
  const read=async():Promise<string|undefined>=>{try{return options.sources===undefined?hostWardenCodeDigestV1():await options.sources();}catch{return undefined;}};
  const lockNow=()=>readWardenLockV1(lockFile);
  let current=await read();
  if(offer===undefined)retire("unready");
  else if(current===undefined)retire("source-unavailable","unavailable");
  else if(current!==ready.code)retire("source-changed","source-changed");
  else if(ports.now()>=ready.deadline||offer.state()==="failed")retire("candidate-lost","candidate-exited");
  else if(!options.signal?.aborted){
   if(offer.eligible(lockNow(),current,ports.now()))offer.release();
   if(offer.state()==="sent"&&offer.valid(lockNow(),current,ports.now())){
    try{await watermark?.settleOrphan?.();}catch{}
    if(suspended.size>0){const rows=await ports.table().catch(()=>[] as readonly HostWardenRowV1[]);resumeAll(rows);if(last!==undefined)writeState(last.host,last.decision,last.subjects);}
    current=await read();
    if(current===ready.code&&offer.valid(lockNow(),current,ports.now())&&!options.signal?.aborted){
     recordWardenHandoverStatusV1(directory,ports.now(),process.pid,code,ready.code,"released");
     candidate=undefined;return true;
    }
    retire(current===undefined?"source-unavailable":current!==ready.code?"source-changed":"candidate-lost",current===undefined?"unavailable":current!==ready.code?"source-changed":"candidate-exited");
   }
  }
  return false;
 };
 try{
  mkdirSync(cancelled,{recursive:true});
  watermark??=await options.createWatermark?.();
  for(;;){
   if(options.signal?.aborted){stopReason="signal";break;}
   if(options.maxTicks!==undefined&&counters.ticks>=options.maxTicks){stopReason="limit";break;}
   if(candidate?.state.offer?.state()==="sent"&&await advanceHandover()){stopReason="code";break;}
   if(daemonWatch!==undefined)void daemonWatch.tick(ports.now(),options.signal).catch(()=>{});
   const began=performance.now(),beganMs=ports.now();
   try{
    const[sampled,rows]=await Promise.all([ports.sample(),ports.table()]),now=ports.now();
    const excluded=wardenExcludedAncestorsV1(rows,process.pid),observedWorkspaces=discoverWardenWorkspacesV1(rows,workspaces);
    for(const id of[...proofs.keys()])if(!suspended.has(id))proofs.delete(id);for(const id of[...roles.keys()])if(!suspended.has(id))roles.delete(id);
    for(const entry of[...suspended.values()]){
     const proof=proofs.get(entry.id);if(proof===undefined)continue;
     const judged=judgeWardenPauseV1(policy,{churnAtPause:proof.churnAtPause,ticksSincePause:counters.ticks-proof.tick},sampled.swapOutMegabytesPerSecond??0);
     if(judged.verdict==="waiting")continue;
     proofs.delete(entry.id);if(judged.verdict==="effective")strikes.delete(roles.get(entry.id)??wardenPauseRoleKeyV1(entry));
     if(judged.verdict==="ineffective"&&mode()==="enforce"){
      const role=roles.get(entry.id)??wardenPauseRoleKeyV1(entry),strike=(strikes.get(role)??0)+1;strikes.set(role,strike);const backoff=wardenPauseBackoffV1(policy,judged.backoffMilliseconds,strike);ineffective.set(role,now+backoff);releaseEntry(entry,rows);forget(entry.id);try{writeJournal();}catch{}since.delete(entry.id);counters.resumed++;lastResumeMs=now;
      for(const language of["en","de"] as const)ports.write(formatHostWardenNoticeV1(language,"pauseIneffective",{kind:entry.kind,pid:entry.pid,seconds:Math.ceil(backoff/1000)}));
     }
    }
    const owned=new Map<string,Readonly<{cpuSeconds:number;elapsedSeconds:number}>>(),protect=protectList(),found=classifyWardenSubjectsV1(rows,tables,{owned,protect,workspaces:observedWorkspaces,...options.within===undefined?{}:{within:options.within},prefixes:options.prefixes??[],nowMs:now,suspendedSince:since,...options.ceilings===undefined?{}:{ceilings:options.ceilings}});
    lastOwned=owned;
    lastTree=wardenTreeV1(rows,observedWorkspaces,12,found.map(subject=>subject.pid));
    const stopped=new Map(rows.filter(row=>row.stopped).map(row=>[row.pid,row]));
    const claimTable=readClaimsOfV1(directory,now),live=new Set(rows.map(row=>row.pid)),listed=(options.grants??(()=>readHostWardenGrantsV1(directory,options.hostPolicy===undefined?undefined:{policy:options.hostPolicy,nowMs:now})))().filter(grant=>live.has(grant.pid)),claimed=markWardenDoorsV1(grantedWardenSubjectsV1(rows,applyWardenClaimsV1(found,claimTable,now,policy),listed,now,undefined,since),rows),subjects=withHistory(await measure(rows,flagUnadmitted(rows,excluded,markWardenSubjectsV1(rows,claimed,tables),listed,[...(options.waiters??(()=>readHostWardenWaitersV1(directory)))(),...[...claimTable.keys()].map(pid=>({pid}))].filter(entry=>live.has(entry.pid)),now),now),now).map(subject=>{
     if(!subject.suspended||stopped.size===0)return subject;
     const members=planWardenSignalsV1(rows,{pid:subject.pid,scope:subject.scope??"tree",spareRoot:subject.kind==="granted"},tables,excluded).flatMap(pid=>stopped.get(pid)??[]);
     if(members.some(row=>row.nonresidentKilobytes===undefined)){
      const footprint=members.reduce((sum,row)=>sum+row.memoryKilobytes,0);
      return {...subject,nonresidentMegabytes:null,stoppedFootprintMegabytes:Math.ceil(footprint/1024)};
     }
     const kilobytes=members.reduce((sum,row)=>sum+row.nonresidentKilobytes!,0);
     return {...subject,nonresidentMegabytes:Math.ceil(kilobytes/1024)};
    });
    accountCpu(owned,now);growClaims(rows,subjects,now);
    const ids=new Set(subjects.map(subject=>subject.id));
    nearCeiling=subjects.some(subject=>subject.ceiling!==undefined&&subject.megabytes*10000>=subject.ceiling.megabytes*policy.ceilingNearBasisPoints);
    for(const subject of subjects){if(subject.suspended){if(!since.has(subject.id))since.set(subject.id,suspended.get(subject.id)?.sinceMs??now);}else since.delete(subject.id);}
    for(const id of[...since.keys()])if(!ids.has(id))since.delete(id);
    let dirty=false;
    adopt(()=>rows);
    if(mode()==="enforce")try{untaken?.tick(rows,now);}catch(error){ports.write(`[warden] untaken grant release failed / Freigabe unbenutzter Zusage fehlgeschlagen: ${String((error as Error)?.message??error).split("\n")[0]}`);}
    const claimsNow=claimTable;
    for(const entry of[...suspended.values()]){const subject=subjects.find(candidate=>candidate.id===entry.id);if(subject===undefined||!subject.suspended){if(claimsNow.get(entry.pid)?.stopped!==true)releaseEntry(entry,rows,true);forget(entry.id);dirty=true;}}
    if(mode()==="observe"&&suspended.size>0){resumeAll(rows);dirty=true;}
    if(dirty)try{writeJournal();}catch{}
    booked=wardenGrantTotalsV1(listed);foreign=foreignWardenHoldersV1(rows,subjects,policy.foreignHeavyMegabytes,excluded);
    if(subjects.length>0||listed.length>0||foreign.heavy>0)lastSubjectAt=now;
    const host:HostWardenHostV1={...sampled,compressedOwnedMegabytes:ownedCompressedWardenV1(rows,subjects,tables,excluded)};
    const protectedSubjects=growingWardenSubjectsV1(growth,protectInteractiveWardenSubjectsV1(rows,subjects,listed,now,tables),now,policy),raw=decideHostWardenV1(policy,host,protectedSubjects,{...previous,...lastResumeMs===undefined?{}:{resumedSeconds:Math.max(0,Math.floor((now-lastResumeMs)/1000))},...lastGuardCancelMs===undefined?{}:{cancelledSeconds:Math.max(0,Math.floor((now-lastGuardCancelMs)/1000))}}),pending=escalateTerminations(rows,now),safety=decideHostMemorySafetyV1(policy,host,protectedSubjects,{swapSustained:raw.swapMilliseconds>=policy.swapSustainedSeconds*1000,pending,...memoryQuietV1(host,now)}),runaway=safety.depth===2&&safety.trigger!==null&&pending.size===0?findRunawayWardenBranchV1(policy,host,rows,protectedSubjects,listed,now,protect,tables,excluded):undefined,chosen=runaway===undefined?protectedSubjects:[...protectedSubjects.filter(subject=>subject.id!==runaway.subject.id),runaway.subject],prioritized=runaway===undefined?safety:{...safety,terminate:[{id:runaway.subject.id,trigger:safety.trigger!}],suspend:[]},safe=applyHostMemorySafetyV1(runaway===undefined?raw:{...raw,actions:[]},prioritized,chosen),decision=safe.decision,terminated=safe.terminated,effective=mode(),byId=new Map(chosen.map(subject=>[subject.id,subject] as const)),keys=new Set(decision.actions.map(action=>`${action.action}.${action.id}`));
    level=decision.level;others=topWardenOthersV1(rows,subjects,policy.othersMaximum,options.prefixes??[]);previous={level:decision.level,calmTicks:decision.calmTicks,swapMilliseconds:decision.swapMilliseconds,calmMilliseconds:decision.calmTicks===0?0:(previous.calmMilliseconds??0)+(host.intervalMilliseconds??policy.tightMilliseconds)};last={host,decision,subjects:subjects};
     if(serviceWatch?.tick({level:decision.level,totalMegabytes:host.totalMegabytes,nowMs:now,rows})===true)dirty=true;
     if(watermark!==undefined){
      try{
       watermark.tick(effective,{memoryHold:decision.hold,memoryDanger:decision.level==="danger"||options.hostPolicy!==undefined&&wardenCollectorMemoryDangerV1(sampled,ports.sampleEvidence?.(),now,options.hostPolicy)});
       if(watermark.busy())lastSubjectAt=now;
      }catch(error){ports.write(`[warden] disk watermark failed / Platten-Wasserstand fehlgeschlagen: ${String((error as Error)?.message??error).split("\n")[0]}`);}
     }
    if(dirty)writeState(host,decision,subjects);
    if(safety.helplessMegabytes>0&&now-helplessAtMs>=60000){
     helplessAtMs=now;
     for(const language of["en","de"] as const)ports.write(formatHostWardenNoticeV1(language,"helpless",{megabytes:safety.helplessMegabytes,holders:others.length>0?others.map(other=>`${other.command} (pid ${other.pid}, ${other.megabytes} MB)`).join(", "):"-"}));
    }
    if(decision.trigger==="swap-exhausted"&&now-hazardAtMs>=60000){
     hazardAtMs=now;const backing=(host.compressedMegabytes??0)+(host.swapUsedMegabytes??0),swapTotal=(host.swapUsedMegabytes??0)+(host.swapFreeMegabytes??0),named=others.reduce((sum,other)=>sum+other.megabytes,0)+subjects.reduce((sum,subject)=>sum+subject.megabytes,0);
     for(const language of["en","de"] as const)ports.write(formatHostWardenNoticeV1(language,"hazard",{compressed:host.compressedMegabytes??0,swap:host.swapUsedMegabytes??0,total:host.totalMegabytes,swapFull:swapTotal>0?Math.round((host.swapUsedMegabytes??0)*100/swapTotal):0,holders:others.length>0?others.map(other=>`${other.command} (pid ${other.pid}, ${other.megabytes} MB)`).join(", "):"-",unattributed:Math.max(0,backing-named)}));
    }
    for(const action of decision.actions){
     const subject=byId.get(action.id);if(subject===undefined)continue;
     const ended=terminated.has(action.id),acting=effective==="enforce"||ended&&ports.mode()==="enforce";
     const alarm=buildHostWardenAlarmV1({atMs:ports.now(),observed:!acting,level:decision.level,action,subject,host,decision:ended?{...decision,trigger:terminated.get(action.id)!}:decision});
     if(action.action==="report"){
      if(!reported.has(subject.id)){reported.add(subject.id);appendAlarm(alarm);}
      continue;
     }
     if(acting){
      let runawayPids:readonly number[]|undefined,incidentRecheck:Readonly<{sample:HostWardenHostV1;grants:readonly HostWardenGrantV1[]}>|undefined;
      if(runaway!==undefined&&action.id===runaway.subject.id){
       const [refreshed,freshHost]=await Promise.all([ports.table(),ports.sample()]),nowAgain=ports.now(),freshExcluded=wardenExcludedAncestorsV1(refreshed,process.pid),freshGrants=(options.grants??(()=>readHostWardenGrantsV1(directory,options.hostPolicy===undefined?undefined:{policy:options.hostPolicy,nowMs:nowAgain})))(),freshSubjects=protectInteractiveWardenSubjectsV1(refreshed,protectedSubjects,freshGrants,nowAgain,tables),freshMeasured={...freshHost,compressedOwnedMegabytes:ownedCompressedWardenV1(refreshed,freshSubjects,tables,freshExcluded)},freshSafety=decideHostMemorySafetyV1(policy,freshMeasured,freshSubjects,{swapSustained:raw.swapMilliseconds>=policy.swapSustainedSeconds*1000,pending,...memoryQuietV1(freshMeasured,nowAgain)}),fresh=findRunawayWardenBranchV1(policy,freshMeasured,refreshed,freshSubjects,freshGrants,nowAgain,protectList(),tables,freshExcluded),oldPids=new Set(planWardenSignalsV1(rows,{pid:subject.pid,scope:'tree'},tables,excluded)),oldStarts=new Map(rows.map(row=>[row.pid,row.start] as const)),freshStarts=new Map(refreshed.map(row=>[row.pid,row.start] as const));
       if(freshSafety.depth!==2||!fresh||fresh.door.pid!==runaway.door.pid||fresh.door.start!==runaway.door.start||fresh.subject.pid!==subject.pid||fresh.subject.start!==subject.start)continue;
       runawayPids=planWardenSignalsV1(refreshed,{pid:subject.pid,scope:'tree'},tables,freshExcluded).filter(pid=>oldPids.has(pid)&&oldStarts.has(pid)&&oldStarts.get(pid)!==''&&oldStarts.get(pid)===freshStarts.get(pid));
       if(!runawayPids.includes(subject.pid))continue;
       incidentRecheck={sample:freshMeasured,grants:freshGrants};
      }
      const start=subject.start??"",scope=subject.scope??"tree";
      if(action.action==="suspend"){
       const byPid=new Map(rows.map(row=>[row.pid,row.start] as const));members.set(subject.id,planWardenSignalsV1(rows,{pid:subject.pid,scope,spareRoot:subject.kind==="granted"},tables,excluded).map(pid=>({pid,start:byPid.get(pid)??""})));
       suspended.set(subject.id,{id:subject.id,pid:subject.pid,start,kind:subject.kind,sinceMs:now});roles.set(subject.id,wardenPauseRoleKeyV1(subject));
       try{writeJournal();}catch(error){forget(subject.id);ports.write(`[warden] journal failed, not suspended / Journal fehlgeschlagen, nicht angehalten: ${String((error as Error)?.message??error).split("\n")[0]}`);continue;}
       savePauses(suspended.get(subject.id)!,members.get(subject.id)!);
       since.set(subject.id,now);{const known=flaps.get(subject.id)??{suspends:[]};known.suspends.push(now);flaps.set(subject.id,known);}writeState(host,decision,subjects);
       signalTree(rows,excluded,{pid:subject.pid,scope,kind:subject.kind},["SIGSTOP"],`warden-pause ${alarm.id} ${action.reason}${alarm.trigger===undefined?"":"/"+alarm.trigger} ${subject.kind} root ${subject.pid}`);counters.suspended++;proofs.set(subject.id,{churnAtPause:host.swapOutMegabytesPerSecond??0,tick:counters.ticks});
      }else if(action.action==="resume"){
       {const entry=suspended.get(subject.id);if(entry!==undefined)releaseEntry(entry,rows);else signalTree(rows,excluded,{pid:subject.pid,scope,kind:subject.kind},["SIGCONT"]);}forget(subject.id);try{writeJournal();}catch{}since.delete(subject.id);counters.resumed++;{const known=flaps.get(subject.id)??{suspends:[]};known.resumedAtMs=now;flaps.set(subject.id,known);}lastResumeMs=now;writeState(host,decision,subjects);
      }else{
       if(action.reason==="guard")lastGuardCancelMs=now;
       const command=rows.find(row=>row.pid===subject.pid)?.command??"",buildScriptOutput=buildScriptOutputDirectoryV1(command);
       const ancestors=ancestorsOf(rows,subject.pid);
       const record:HostWardenCancelV1={version:1,pid:subject.pid,start,kind:subject.kind,owner:subject.owner??"",command:command.slice(0,512),megabytes:subject.megabytes,atMs:now,reason:action.reason,ancestors,incident:{phase:"intent",sample:host,grants:incidentGrantsV1(listed,subject.pid,ancestors),alarm,...incidentRecheck===undefined?{}:{recheck:{sample:incidentRecheck.sample,grants:incidentGrantsV1(incidentRecheck.grants,subject.pid,ancestors)}}},...buildScriptOutput&&buildScriptOutput.length<=256?{buildScriptOutput}:{},...action.capMegabytes===undefined?{}:{capMegabytes:action.capMegabytes},...subject.grantMegabytes===undefined?{}:{grantMegabytes:subject.grantMegabytes},...action.reason==="ceiling"&&subject.ceiling!==undefined?{ceiling:subject.ceiling}:{}};
       const signal=action.reason==="unadmitted"?"SIGTERM":subject.signal??"SIGKILL";
       const entry=suspended.get(subject.id);if(signal==="SIGTERM"&&entry!==undefined)savePauses(entry,members.get(subject.id)??[],ports.now());
       const why=`warden-cancel ${alarm.id} ${action.reason}${alarm.trigger===undefined?"":"/"+alarm.trigger} ${subject.kind} root ${subject.pid} owned ${alarm.host.ownership?.ownedMegabytes??"unknown"}/${alarm.host.ownership?.backingMegabytes??"unknown"} MB share ${alarm.host.ownership?.ownedShareBasisPoints??"unknown"} bp`,signalled=commitWardenCancelIntentV1(record,value=>(ports.cancelWrite??writeAtomic)(join(cancelled,`${subject.pid}.${createHash("sha256").update(start).digest("hex").slice(0,8)}.json`),JSON.stringify(value)),()=>{const pids=runawayPids??signalTree(rows,excluded,{pid:subject.pid,scope},signal==="SIGTERM"?[signal,"SIGCONT"]:[signal],why);if(runawayPids)for(const name of (signal==="SIGTERM"?[signal,"SIGCONT"]:[signal]) as ("SIGTERM"|"SIGCONT"|"SIGKILL")[])for(const pid of runawayPids)ports.signal(pid,name,why);return pids;},error=>ports.write(`[warden] cancellation intent write failed / Absicht konnte nicht gespeichert werden: ${String((error as Error)?.message??error).split("\n")[0]}`));
       {const runs=observedWorkspaces.flatMap(root=>{try{return[runsDirectoryV1(root)];}catch{return[];}});noticeWardenEndInRunsV1(runs,[...new Set([subject.pid,...signalled])],[alarm.text.en,alarm.text.de]);}
       if(terminated.has(subject.id)){const starts=new Map(rows.map(row=>[row.pid,row.start] as const));terminating.set(subject.id,{pids:signalled.map(pid=>({pid,start:starts.get(pid)??""})),sinceMs:now,megabytes:subject.megabytes,escalate:signal==="SIGTERM"&&platform!=="win32",killed:false});}
       forget(subject.id);try{writeJournal();}catch{}since.delete(subject.id);counters.cancelled++;writeState(host,decision,subjects);
      }
     }
     if(acting||!announced.has(`${action.action}.${action.id}`))appendAlarm(alarm);
    }
    {const now=new Set(decision.actions.filter(action=>action.action==="report").map(action=>action.id));for(const id of[...reported])if(!now.has(id))reported.delete(id);}
    announced.clear();if(effective==="observe")for(const key of keys)announced.add(key);
    counters.ticks++;
    const elapsed=performance.now()-began;durations.push(elapsed);if(durations.length>policy.tickWindow)durations.shift();
    costs.push(Math.max(0,ports.now()-beganMs));if(costs.length>policy.paceWindow)costs.shift();
    quiet=subjects.length===0&&suspended.size===0&&booked.count===0&&foreign.heavy===0;
    {const used=process.cpuUsage();marks.push({wall:performance.now(),cpu:(used.user+used.system)/1000});}if(marks.length>policy.tickWindow)marks.shift();
    writeState(host,decision,subjects);
    void checkpoint({atMs:now,startedAtMs:beganMs,host,decision,subjects,grants:listed,rows}).catch(error=>ports.write(`[warden] pressure checkpoint failed / Druckmesspunkt fehlgeschlagen: ${String((error as Error)?.message??error).split("\n")[0]}`));
    if(now-lastSubjectAt>=policy.idleMilliseconds){stopReason="idle";break;}
   }catch(error){ports.write(`[warden] tick failed / Tick fehlgeschlagen: ${String((error as Error)?.message??error).split("\n")[0]}`);counters.ticks++;}
   if(ports.now()-lastCodeCheck>=policy.codeCheckMilliseconds){
    lastCodeCheck=ports.now();
    let current=code;try{current=options.sources===undefined?hostWardenCodeDigestV1():await options.sources();}catch{}
    if(current!==code&&candidate===undefined&&options.successor&&ports.now()>=handoverRetryAt&&!options.signal?.aborted){
     const owner:WardenOwnerV1={pid:process.pid,start:selfStart as string},deadline=ports.now()+policy.handoverWaitMilliseconds,state:{offer?:ReturnType<typeof successorOfferV1>;done:boolean}={done:false};candidate={code:current,deadline,state};
     const asked=current;
     try{void Promise.resolve(options.successor(owner,asked,deadline,(reason,pid)=>reportHandover(asked,reason,pid))).then(result=>{state.offer=successorOfferV1(result,asked);state.done=true;},()=>{state.done=true;});}catch{state.done=true;}
    }
    try{const folder=join(directory,WARDEN_PAUSE_DIRECTORY_V1);for(const name of readdirSync(folder))if(/^\d+\.json$/u.test(name))retireWardenPauseV1(join(folder,name),ports.now());}catch{}
    try{for(const name of readdirSync(cancelled)){const value=readJson(join(cancelled,name));if(!isHostWardenV1("Cancel",value)||ports.now()-(value as HostWardenCancelV1).atMs>policy.cancelRecordMaximumAgeMilliseconds)rmSync(join(cancelled,name),{force:true});}}catch{}
   }
   if(candidate?.state.done&&await advanceHandover()){stopReason="code";break;}
   const tight=level!=="calm"||nearCeiling;
   const offer=candidate?.state.offer,phase=offer?.state(),armed=offer!==woken&&(phase==="sending"||phase==="sent")?offer?.armedSignal:undefined;
   const wake=armed===undefined?options.signal:options.signal===undefined?armed:AbortSignal.any([options.signal,armed]);
   await ports.sleep(paceHostWardenV1(policy,{baseMilliseconds:observeOnly?policy.observeOnlyMilliseconds:tight?policy.tightMilliseconds:quiet?policy.quietMilliseconds:policy.calmMilliseconds,costMilliseconds:percentile(costs,0.5),tight,urgent:last!==undefined&&last.host.pressure==="critical"&&(last.host.swapOutMegabytesPerSecond??0)>=policy.memoryChurnMegabytesPerSecond}),wake);
   if(armed?.aborted)woken=offer;
  }
 }finally{
  try{candidate?.state.offer?.cancel();}catch{}
  try{await watermark?.stop({detach:stopReason==="code"});}catch{}
  if(suspended.size>0){const rows=await ports.table().catch(()=>[] as readonly HostWardenRowV1[]);resumeAll(rows);if(last!==undefined)writeState(last.host,last.decision,last.subjects);}
  try{const held=readJson(lockFile);if(isHostWardenV1("Lock",held)&&(held as {pid:number}).pid===process.pid)rmSync(lockFile,{force:true});}catch{}
 }
 return done(stopReason??"limit",counters.ticks,{suspended:counters.suspended,resumed:counters.resumed,cancelled:counters.cancelled});
}

/** 🤝️ Starts one successor and offers it to the loop: the child shares a private IPC channel with this process only, its readiness is the closed receipt of the exact lock `owner` and source `code` (`warden-ready-v1`, accepted by {@link createWardenOfferV1} while the child is alive, before `deadline`), and the bounded release is sent over the same channel. A failure of the child before its receipt (it could not start, exited, stayed silent until the deadline or replied nothing valid) is reported once through `onFailure` with the exact child pid.
 * @see ../🤝️handover/🟦️.ts
 * @see ../🧪️tests/🤝️handover-diagnostic/🟦️.test.ts */
export function spawnHostWardenSuccessorV1(options:Readonly<{owner:WardenOwnerV1;code:string;deadline:number;directory?:string;observe?:boolean;main?:string;within?:number;onFailure?:(reason:HostWardenHandoverFailureV1,pid?:number)=>void}>):WardenOfferV1|undefined{
 let log:number|undefined,child:ReturnType<typeof spawn>|undefined,timer:ReturnType<typeof setTimeout>|undefined,ready=false,armed=false,cancelled=false,reported=false;
 const fail=(reason:HostWardenHandoverFailureV1):void=>{if(reported||armed||cancelled)return;reported=true;try{options.onFailure?.(reason,child?.pid);}catch{}};
 try{
  const directory=hostWardenDirectoryV1(options.directory);mkdirSync(directory,{recursive:true});
  log=openSync(join(directory,POLICY.logFile),"a");
  const main=options.main??fileURLToPath(new URL(HOST_WARDEN_ENTRY_V1,import.meta.url)),args=[main,"--handover",JSON.stringify({parent:options.owner.pid,start:options.owner.start,code:options.code,deadline:options.deadline}),...options.directory===undefined?[]:["--directory",options.directory],...options.observe?["--observe"]:[],...options.within===undefined?[]:["--within",String(options.within)]];
  child=spawn(process.execPath,args,{cwd:OWN_WORKSPACE,detached:true,stdio:["ignore",log,log,"ipc"],windowsHide:true});
  const spawned=child;
  if(spawned.pid===undefined){fail("spawn-error");return undefined;}
  spawned.unref();
  const offer=createWardenOfferV1({pid:spawned.pid,live:()=>spawned.connected&&spawned.exitCode===null&&spawned.signalCode===null&&alive(spawned.pid!),send:(message,done)=>{if(!spawned.connected)return done(Error("closed"));spawned.send(message as never,error=>done(error));},disconnect:()=>{cancelled=true;if(timer!==undefined)clearTimeout(timer);try{spawned.kill("SIGTERM");}catch{}try{if(spawned.connected)spawned.disconnect();}catch{}}},options.owner,options.code,options.deadline);
  spawned.on("message",value=>{
   if(!offer.receive(value,Date.now())){fail("invalid-reply");offer.cancel();return;}
   if(ready){armed=true;if(timer!==undefined)clearTimeout(timer);}else ready=true;
  });
  spawned.once("disconnect",()=>{if(ready)fail("pipe-error");});
  spawned.once("error",()=>fail("spawn-error"));
  spawned.once("exit",()=>fail("exited"));
  timer=setTimeout(()=>fail("timeout"),Math.max(1,options.deadline-Date.now()));timer.unref();
  return offer;
 }catch{fail("setup-error");try{child?.kill("SIGTERM");}catch{}return undefined;}
 finally{if(log!==undefined)try{closeSync(log);}catch{}}
}

let digestMemory:string|undefined;
const ensured=new Map<string,Readonly<{atMs:number;reason:"running"|"replacing";owner?:Readonly<{stamp:string;pid:number}>}>>();

/** 🔐️ The process that holds the lock of the warden, `0` when none does: the recorded process is alive and either records no birth or was born as recorded, so a reused process id never keeps a lock.
 * @see ../🧪️tests/🔐️ensure-lock/🟦️.ts */
export function wardenLockHolderV1(lock:Readonly<{pid:number;start:string}>,probe:Readonly<{alive:(pid:number)=>boolean;start:(pid:number)=>string|undefined}>):number{
 return lock.pid>0&&probe.alive(lock.pid)&&(lock.start===""||probe.start(lock.pid)===lock.start)?lock.pid:0;
}

/** 🚀️ Ensures the observed singleton or starts the detached entry. A pending launch is debounced until its lock can be observed. */
export function ensureHostWardenV1(options:Readonly<{directory?:string;code?:string;nowMs?:number;spawn?:(command:string,args:readonly string[],log:number,settled:()=>void)=>void;observe?:boolean;main?:string;memoise?:boolean}>={}):Readonly<{started:boolean;reason:"running"|"replacing"|"spawned"|"failed"}>{
 try{
  if(options.spawn===undefined&&options.directory===undefined&&process.env.NODE_ENV==="test")return{started:false,reason:"failed"};
  const now=options.nowMs??Date.now(),code=options.code??(digestMemory??=hostWardenCodeDigestV1()),key=`${options.directory??""}\n${code}`,memo=options.memoise===false?undefined:ensured.get(key);
  const known=memo!==undefined&&now>=memo.atMs&&now-memo.atMs<POLICY.ensureMilliseconds?memo:undefined;
  const directory=hostWardenDirectoryV1(options.directory),path=join(directory,POLICY.lockFile),stamp=observeWardenLockV1(path);
  if(stamp===null)return{started:false,reason:"failed"};
  if(known?.owner?.stamp===stamp&&known?.owner!==undefined&&processPidLivenessV1(known.owner.pid)==="present")return{started:false,reason:known.reason};
  const pending=known!==undefined&&known.owner===undefined;
  if(pending&&stamp===undefined)return{started:false,reason:known.reason};

  try{adoptHostWardenSuspensionsV1({directory,rows:()=>readTableSync(process.platform),signal:(pid,name)=>{sendRecordedSignalV1(pid,name,"warden resume");}});}catch{}
  if(stamp!==undefined){
   const lock=readWardenLockV1(path,stamp);
   if(lock==null)return{started:false,reason:"failed"};
   const present=processPidLivenessV1(lock.pid);
   if(present==="unknown")return{started:false,reason:"failed"};
   if(present==="present"){
    const observed=lock.start===""?"":wardenProcessStartV1(lock.pid);
    if(!observed&&lock.start!=="")return{started:false,reason:"failed"};
    if(observed===lock.start){
     const state=readHostWardenStateV1(options.directory,now);
     if(observeWardenLockV1(path)!==stamp)return{started:false,reason:"failed"};
     const reason=state?.pid===lock.pid&&state.code!==code?"replacing":"running";
     if(options.memoise!==false)ensured.set(key,{atMs:now,owner:{stamp,pid:lock.pid},reason});
     return{started:false,reason};
    }
   }
  }
  if(pending)return{started:false,reason:known.reason};

  mkdirSync(directory,{recursive:true});
  if(observeWardenLockV1(path)!==stamp)return{started:false,reason:"failed"};
  const log=join(directory,POLICY.logFile);
  try{if(statSync(log).size>=POLICY.logMaximumBytes)renameSync(log,`${log}.1`);}catch{}
  const handle=openSync(log,"a"),main=options.main??fileURLToPath(new URL(HOST_WARDEN_ENTRY_V1,import.meta.url)),args=[main,...options.directory===undefined?[]:["--directory",options.directory],...options.observe?["--observe"]:[]];
  const launch={atMs:now,reason:"running" as const};
  const settled=():void=>{if(ensured.get(key)===launch)ensured.delete(key);};
  if(options.memoise!==false)ensured.set(key,launch);
  try{
   if(options.spawn)options.spawn(process.execPath,args,handle,settled);
   else{
    const child=spawn(process.execPath,args,{cwd:OWN_WORKSPACE,detached:true,stdio:["ignore",handle,handle],windowsHide:true});
    child.once("error",settled);
    child.once("exit",settled);
    if(child.pid===undefined){settled();return{started:false,reason:"failed"};}
    child.unref();
   }
   return{started:true,reason:"spawned"};
  }catch(error){settled();throw error;}
  finally{closeSync(handle);}
 }catch{return{started:false,reason:"failed"};}
}
