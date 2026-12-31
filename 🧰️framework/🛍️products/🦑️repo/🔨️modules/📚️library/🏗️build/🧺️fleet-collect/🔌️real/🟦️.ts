import type {CasCollectionV1} from "../../🗄️cas/🧹️collector/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import{execFile,spawnSync}from"node:child_process";
import{detachDiskImageAsyncV1}from"../../../../../../../🔨️modules/🏃️process/💿️image-detach/🟦️.ts";
import{existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,realpathSync,renameSync,statSync,writeFileSync}from"node:fs";
import{casPartitionBudgetV1}from"../../🗄️cas/🌡️partition/🟦️.ts";
import {nativeStatfsSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import{rm}from"node:fs/promises";
import{homedir,tmpdir}from"node:os";
import{dirname,join,sep}from"node:path";
import{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{createFleetRegistryV1,readFleetMachineV1,signFleetDocumentV1,verifyFleetDocumentV1,type FleetRegistryV1,type FleetRoleV1}from"../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import{FLEET_COLLECT_POLICY_V1 as P,FleetCollectCasBusyV1,fleetCollectBothV1,fleetCollectRefusalV1,type FleetCollectClassOutcomeV1,type FleetCollectPickupV1,createFleetCollectPickupV1,fleetCollectFilesV1,fleetCollectProblemV1,type FleetCollectPressureRunV1,type FleetCollectCollectorV1,type FleetCollectItemV1,type FleetCollectKeptV1,type FleetCollectSigningV1}from"../🟦️.ts";
import{collectImplementationV1,realImplementationPortsV1}from"../🚀️implementation/🟦️.ts";
import{collectImplementationRefreshV1}from"../🔁️implementation-refresh/🟦️.ts";
import{formatDiskBytesV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import{collectLeakedImagesV1,type LeakedImagePortsV1}from"../🧹️leaked-images/🟦️.ts";
import{collectLeakedProcessesV1,type LeakedProcessPortsV1}from"../🧹️leaked-processes/🟦️.ts";
import{collectFsmonitorDaemonsV1}from"../👯️fsmonitor-daemons/🟦️.ts";
import{systemHelperReapPortsV1}from"../../../../🤝️shared-worktree/🌿️git/🧯️daemons/🟦️.ts";
import{buildOutputsPolicyV1,collectBuildOutputsV1,realBuildOutputsPortsV1}from"../🏗️build-outputs/🟦️.ts";
import{collectRepositoryPartitionsV1,realRepositoryPartitionsPortsV1}from"../🧱️repository-partitions/🟦️.ts";
import{collectWorktreeCacheV1,realWorktreeCachePortsV1}from"../🌳️worktree-cache/🟦️.ts";
import{collectStaleDaemonV1,type StaleDaemonPortsV1}from"../🔄️stale-daemon/🟦️.ts";
import{outlivingLaunchersV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🟦️.ts";
import{readTopologyV1}from"../../../../🤝️shared-worktree/🗺️topology/📖️reader/🟦️.ts";
import{isolatedFleetCollectorV1}from"../🧒️isolated/🟦️.ts";
import{cacheImageAttachedV1,cacheImageHeldV1,cacheImageReserveBytesV1,collectCacheImagesV1,type CacheImagePortsV1}from"../🖼️cache-images/🟦️.ts";
import{HOST_WARDEN_TABLE_V1,parseWardenProcessTableV1,type HostWardenRowV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import{hostWardenDirectoryV1,wardenLocaleV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📖️process/🟦️.ts";
import{processHolderAliveV1,readProcessStartV1}from"../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import{ownedKillRecorderV1,terminateOwnedProcessTreeGracefullyV1}from"../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";

const run=(program:string,args:readonly string[],signal?:AbortSignal):Promise<{code:unknown;stdout:string}>=>new Promise(done=>execFile(program,[...args],{timeout:20000,maxBuffer:16*2**20,windowsHide:true,...signal===undefined?{}:{signal}},(error,stdout)=>done({code:(error as{code?:unknown}|null)?.code??0,stdout:String(stdout)})));
const unescape=(text:string):string=>text.replace(/&lt;/gu,"<").replace(/&gt;/gu,">").replace(/&quot;/gu,'"').replace(/&apos;/gu,"'").replace(/&amp;/gu,"&");

/** 🔏️ The signing of this machine: documents signed with the role keys of its fleet identity, verified against the keys the fleet store registers for the other origins; a machine without identity or group verifies nothing. */
export function realFleetCollectSigningV1(root:string,store:string):FleetCollectSigningV1{
 let registry:FleetRegistryV1|undefined;
 return Object.freeze({
  sign:(role,label,text)=>signFleetDocumentV1(root,role as FleetRoleV1,label,text),
  verify:async(origin,role,label,text,signature)=>{
   const machine=readFleetMachineV1(root);
   if(machine===undefined)return false;
   registry??=createFleetRegistryV1({storeRoot:store,group:machine.group});
   const verified=await verifyFleetDocumentV1(registry,origin,role as FleetRoleV1,label,text,signature);
   return verified||registry.status(origin).status!=="pending"?verified:undefined;
  },
 });
}

/** 💿️ The attached images of the `hdiutil info -plist` answer by their image path, each with the whole disk it is attached as (the first `/dev/diskN` of its system entities: detaching it detaches the volumes and the synthesized APFS disk with it; an attached image without one is listed with none). Pure.
 * @see ./🧪️tests/🟦️.ts */
export function attachedImagesFromPlistV1(text:string):ReadonlyMap<string,readonly string[]>{
 const found=new Map<string,string[]>(),blocks=text.split("<key>image-path</key>").slice(1);
 for(const block of blocks){
  const path=/^\s*<string>([^<]*)<\/string>/u.exec(block)?.[1];
  if(path===undefined)continue;
  const devices=[...block.matchAll(/<key>dev-entry<\/key>\s*<string>(\/dev\/disk\d+)<\/string>/gu)].map(row=>row[1]!).slice(0,1);
  found.set(unescape(path),[...new Set([...found.get(unescape(path))??[],...devices])]);
 }
 return found;
}

/** 💿️ The attached images of the `losetup -l -n -O NAME,BACK-FILE` answer by their backing file, each with its loop devices. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function attachedImagesFromLosetupV1(text:string):ReadonlyMap<string,readonly string[]>{
 const found=new Map<string,string[]>();
 for(const line of text.split("\n")){
  const row=/^\s*(\/dev\/\S+)\s+(.+?)\s*$/u.exec(line);
  if(row!==null)found.set(row[2]!.replace(/ \(deleted\)$/u,""),[...found.get(row[2]!.replace(/ \(deleted\)$/u,""))??[],row[1]!]);
 }
 return found;
}

/** 💿️ The processes of an `lsof -Fpc` answer that hold a file open, not counting `selfPid` and the disk-image helper (`diskimages-helper`), which an attached image has open only because nobody detached it. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function imageHoldersFromLsofV1(text:string,selfPid:number):number{
 let count=0,pid=-1;
 for(const line of text.split("\n")){
  if(line.startsWith("p"))pid=Number(line.slice(1));
  else if(line.startsWith("c")&&pid>0&&pid!==selfPid&&!line.slice(1).startsWith("diskimages"))count++;
 }
 return count;
}

/** 💿️ The machine as the leaked-image scan asks it: the attach table with the devices of each image (`hdiutil info` on macOS, `losetup` on Linux, unknown on Windows), the detaching of one (`hdiutil detach`, `losetup -d`, never forced), the holders of one file other than the disk-image helper (`lsof`, the `/proc` table on Linux, unknown otherwise), the liveness of a process and the declared scratch roots. */
export function realLeakedImagePortsV1():LeakedImagePortsV1{
 return Object.freeze({
  now:Date.now,
  attached:async signal=>{
   if(process.platform==="darwin"){const out=await run("hdiutil",["info","-plist"],signal);return out.code===0?attachedImagesFromPlistV1(out.stdout):null;}
   if(process.platform==="linux"){const out=await run("losetup",["-l","-n","-O","NAME,BACK-FILE"],signal);return out.code===0?attachedImagesFromLosetupV1(out.stdout):null;}
   return null;
  },
  detach:async(image,devices,signal)=>{
   if(devices.length===0||process.platform!=="darwin"&&process.platform!=="linux")return false;
   if(process.platform==="linux"){for(const device of devices)if((await run("losetup",["-d",device],signal)).code!==0)return false;return true;}
   const ports={run:async(program:string,args:readonly string[])=>{const out=await run(program,args,signal);return{status:typeof out.code==="number"?out.code:null,stdout:out.stdout};}};
   for(const device of devices)if(!(await detachDiskImageAsyncV1({image,device,deviceAttachedByCaller:true,force:"never"},ports)).detached)return false;
   return true;
  },
  holders:async(path,directory,signal)=>{
   if(process.platform==="win32")return null;
   const{openersV1,procOpenersV1}=await import("../../../🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts");
   if(directory)return(await openersV1(path,{...signal===undefined?{}:{signal}}))?.length??null;
   const out=await run("lsof",["-nP","-Fpc","--",path],signal);
   if(out.code===0||out.code===1)return imageHoldersFromLsofV1(out.stdout,process.pid);
   return out.code==="ENOENT"&&process.platform==="linux"?procOpenersV1(path)?.length??null:null;
  },
  alive:pid=>{try{process.kill(pid,0);return true;}catch(error){return(error as NodeJS.ErrnoException).code==="EPERM";}},
  scratchRoots:()=>P.leakedImages.scratchRoots.map(root=>root.replace("{tmp}",tmpdir())),
 });
}

/** 🧟️ The machine as the leaked-process scan asks it: the process table of the host warden (the `ps` of its table with its locale; unknown on Windows, where the warden only observes), the pids of the live capacity grants (`grants/<id>.json` of the host capacity directory; `null` when the folder cannot be read), the command fragments of the operator's protect file, the creation time of a process, this process with its ancestors, and the graceful termination of one tree (`SIGTERM`, the grace of the policy, then `SIGKILL`) pinned by pid and creation time, every signal noted in the kill journal. */
export function realLeakedProcessPortsV1():LeakedProcessPortsV1{
 let rows:readonly HostWardenRowV1[]|null=null;
 const warden=()=>hostWardenDirectoryV1();
 return Object.freeze({
  now:Date.now,
  table:()=>{
   if(process.platform==="win32")return rows=null;
   const done=spawnSync(HOST_WARDEN_TABLE_V1.command,[...HOST_WARDEN_TABLE_V1.arguments],{encoding:"utf8",windowsHide:true,maxBuffer:64*2**20,timeout:20000,env:{...process.env,...wardenLocaleV1(process.platform)}});
   return rows=done.status===0?parseWardenProcessTableV1(done.stdout):null;
  },
  grants:()=>{
   try{
    const folder=join(dirname(warden()),"grants"),found:number[]=[];
    for(const name of readdirSync(folder)){if(!name.endsWith(".json"))continue;const value=JSON.parse(readFileSync(join(folder,name),"utf8")) as{pid?:unknown};if(Number.isInteger(value.pid)&&(value.pid as number)>1)found.push(value.pid as number);}
    return found;
   }catch(error){return(error as NodeJS.ErrnoException).code==="ENOENT"?[]:null;}
  },
  queue:()=>{
   try{
    const folder=join(dirname(warden()),"queue"),found=new Map<number,number>();
    for(const name of readdirSync(folder)){if(!name.endsWith(".json"))continue;try{const value=JSON.parse(readFileSync(join(folder,name),"utf8")) as{pid?:unknown;arrivedAtMs?:unknown};if(Number.isInteger(value.pid)&&(value.pid as number)>1&&typeof value.arrivedAtMs==="number")found.set(value.pid as number,value.arrivedAtMs);}catch{}}
    return found;
   }catch(error){return(error as NodeJS.ErrnoException).code==="ENOENT"?new Map():null;}
  },
  protect:()=>{try{const value=JSON.parse(readFileSync(join(warden(),"protect.json"),"utf8"));return Array.isArray(value)?value.filter((item):item is string=>typeof item==="string"):[];}catch{return[];}},
  startOf:pid=>{const read=readProcessStartV1(pid);return typeof read==="number"?read:undefined;},
  self:()=>{const found=new Set<number>(),parents=new Map((rows??[]).map(row=>[row.pid,row.parent] as const));for(let at:number|undefined=process.pid;at!==undefined&&at>0&&!found.has(at);at=parents.get(at))found.add(at);return found;},
  terminate:async(target,signal)=>{
   signal?.throwIfAborted();
   await terminateOwnedProcessTreeGracefullyV1(target.pid,{rootStartMs:target.startMs,graceMilliseconds:P.leakedProcesses.graceMilliseconds,record:ownedKillRecorderV1("fleet collect leaked-processes",()=>`fleet collect: the owner of ${target.kind} ${target.pid} is gone`)});
   return!processHolderAliveV1({pid:target.pid,startMs:target.startMs});
  },
 });
}

/** 🔄️ The machine as the stale-daemon class asks it: the beat of the replica daemon (`.cache/f/boot/beat.json`, written by its watchdog), the creation time of a process, the pending code of the attestation of this worker in the fleet store (`origins/<origin>/attest.json`; unreadable is `known: false`) and the graceful termination of the daemon tree (`SIGTERM`, the grace of the policy, then `SIGKILL`) pinned by pid and creation time, noted in the kill journal; the supervisor of the machine starts the worktree code afterwards. Cross-platform: the beat, the attestation and the signals are the same on every platform.
 * @see ../🔄️stale-daemon/🟦️.ts */
export function realStaleDaemonPortsV1(context:Readonly<{root:string;environment:NodeJS.ProcessEnv}>):StaleDaemonPortsV1{
 const S=P.staleDaemon;
 return Object.freeze<StaleDaemonPortsV1>({
  now:Date.now,
  beat:()=>{
   try{const value=JSON.parse(readFileSync(join(context.root,...S.beat),"utf8")) as{pid?:unknown;startMs?:unknown};return Number.isInteger(value.pid)&&(value.pid as number)>1&&typeof value.startMs==="number"&&Number.isFinite(value.startMs)?{pid:value.pid as number,startMs:value.startMs}:undefined;}catch{return undefined;}
  },
  alive:pid=>{try{process.kill(pid,0);return true;}catch(error){return(error as NodeJS.ErrnoException).code==="EPERM";}},
  startOf:pid=>{const read=readProcessStartV1(pid);return typeof read==="number"?read:undefined;},
  self:pid=>process.ppid===pid,
  attest:()=>{
   const machine=readFleetMachineV1(context.root),store=context.environment.SEMIO_FLEET_STORE_ROOT??machine?.storeRoot;
   if(machine===undefined||store===undefined||store==="")return{known:false};
   try{
    const attest=JSON.parse(readFileSync(join(store,"v1","origins",machine.originId,"attest.json"),"utf8")) as{pending?:{ok?:unknown;reason?:unknown}};
    return attest.pending===undefined||attest.pending===null?{known:true}:{known:true,pending:{ok:attest.pending.ok===true,reason:String(attest.pending.reason??"")}};
   }catch{return{known:false};}
  },
  spare:()=>{
   try{return outlivingLaunchersV1(context.root,readTopologyV1().sidecars?.children??[]);}catch{return[];}
  },
  terminate:async(target,signal)=>{
   signal?.throwIfAborted();
   await terminateOwnedProcessTreeGracefullyV1(target.pid,{rootStartMs:target.startMs,spare:target.spare,graceMilliseconds:S.graceMilliseconds,record:ownedKillRecorderV1("fleet collect stale-daemon",()=>"fleet collect: the replica daemon ran older code than its worktree and was restarted")});
   return!processHolderAliveV1({pid:target.pid,startMs:target.startMs});
  },
 });
}

/** 🖼️ The machine as the cache-image class asks it: the host volume under the cache images, the images above the limit their platform returns freed blocks from with the host blocks of their backing files, the `repo` of the worker and a child that is killed with the signal. */
export async function realCacheImagePortsV1(context:Readonly<{root:string;environment:NodeJS.ProcessEnv;home?:string}>):Promise<CacheImagePortsV1>{
 const[elastic,{default:policy},{readyRepoBinaryV1}]=await Promise.all([import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📐️elastic/🟦️.ts"),import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json",{with:{type:"json"}}),import("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts")]);
 const repo=readyRepoBinaryV1(context.home??homedir(),context.environment),implementation=realImplementationPortsV1(()=>repo,context.root);
 const host=()=>{try{const row=nativeStatfsSyncV1(machinePathV1(context.root,".cache"));return{freeBytes:Number(row.bavail)*row.bsize,totalBytes:Number(row.blocks)*row.bsize};}catch{return null;}};
 return Object.freeze<CacheImagePortsV1>({
  volume:host,
  store:async()=>{const[{readCasCensusV1},{casRootV1}]=await Promise.all([import("../../🗄️cas/🧹️collector/🟦️.ts"),import("../../🗄️cas/📍️root/🟦️.ts")]);return readCasCensusV1(casRootV1(context.environment,process.platform,context.home??homedir()));},
  oversize:()=>{
   const rows:{partition:string;bytes:number}[]=[],total=host()?.totalBytes;
   for(const partition of P.cacheImages.partitions){
    const directory=(policy.partitions as Record<string,{directory:string}>)[partition]?.directory;
    if(directory===undefined)continue;
    const base=machinePathV1(context.root,directory),file=join(base,P.cacheImages.imageName);
    let allocated=0;try{allocated=statSync(file).blocks*512;}catch{continue;}
    if(elastic.imageOversizeV1(elastic.readImageReceiptBytesV1(base),process.platform,total)||allocated>elastic.imageCapBytesV1(process.platform,total))rows.push({partition,bytes:allocated});
   }
   return rows;
  },
  holders:partitions=>{
   const directories:Record<string,string>={};
   for(const partition of partitions){const directory=(policy.partitions as Record<string,{directory:string}>)[partition]?.directory;if(directory!==undefined)directories[partition]=machinePathV1(context.root,directory);}
   const text=(program:string,args:readonly string[])=>{try{return spawnSync(program,args,{encoding:"utf8",timeout:20000,maxBuffer:33554432}).stdout??"";}catch{return"";}};
   return process.platform==="win32"?[]:[...cacheImageAttachedV1(text("hdiutil",["info"]),directories),...cacheImageHeldV1(text("lsof",["-nP","+L1"]),directories,P.cacheImages.imageName)];
  },
  exists:path=>existsSync(path),
  repo:()=>repo,
  start:implementation.start,
 });
}

const listed=(rows:readonly FleetCollectItemV1[]):readonly FleetCollectItemV1[]=>[...rows].sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1));
const grouped=(rows:Map<string,{count:number;bytes:number}>):readonly FleetCollectKeptV1[]=>[...rows].map(([reason,row])=>({reason,...row})).sort((first,second)=>second.bytes-first.bytes||(first.reason<second.reason?-1:1));

/** 🧺️ The collectors of this worker, one per class of the closed set, each the worker's own: the unit cache of the `r` image (`reclaimUnitStorageNativeV1`, up to `targetBytes`; a dry run answers the estimate of `estimateUnitStorageV1`), the content store (the `cas-lru` writer of the disk recovery), the ticket output (the sweep of idle `🗑️generated` folders with the real volume), the worker overlays and clones of the land base with no write inside for `overlayAgeMilliseconds`, while stage, pool and warm overlays go only by the writer `land-overlays` of the disk recovery (its age limit, comparison, rescue and base lock) (never one that holds the checkout or the store, is or holds a mount point, is in use or names a short-root cache partition), the leaked images, the cache images, the build outputs the replica does not share (`collectBuildOutputsV1`), the repository partitions (`collectRepositoryPartitionsV1`) and the leaked processes (trees of repository work whose owner is gone, never a foreign process). No request names a command or a path; these functions are all a request can reach. */
export function realFleetCollectorsV1(context:Readonly<{root:string;environment:NodeJS.ProcessEnv;home?:string}>):Readonly<Record<string,FleetCollectCollectorV1>>{
 const volume=()=>{try{const row=nativeStatfsSyncV1(machinePathV1(context.root,".cache"));return{freeBytes:Number(row.bavail)*row.bsize,totalBytes:Number(row.blocks)*row.bsize};}catch{return null;}};
 const unitCache:FleetCollectCollectorV1=async({dryRun,signal})=>{
  const[{readyImageStoreV1},{fleetUnitStorageV1}]=await Promise.all([import("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🖼️image-guard/🟦️.ts"),import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🚰️single-flight/🟦️.ts")]),store=readyImageStoreV1(machinePathV1(context.root,".cache","b","r"));
  const{bytes,unsupported}=await fleetUnitStorageV1(store,P.targetBytes,{dryRun,signal,workspace:context.root});
  return{bytes,...unsupported?{kept:[{reason:"hash area not supported by the installed repo program",count:1,bytes:0}]}:{}};
 };
 const contentStore:FleetCollectCollectorV1=async({dryRun,signal,report})=>{
  const{realDiskWritersV1,casRecoveryCollectionV1}=await import("../../🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts"),home=context.home??homedir(),writer=realDiskWritersV1({workspace:context.root,home,tmp:tmpdir(),uid:process.getuid?.()??0,environment:context.environment,language:"both",report,dryRun}).find(row=>row.row.id==="cas-lru");
  return writer===undefined?{bytes:0}:casStoreOutcomeV1(writer.root,await casRecoveryCollectionV1(writer.root,home,{dryRun,signal}));
 };
 const ticketOutput:FleetCollectCollectorV1=async({dryRun,signal})=>{
  const{sweepTicketGeneratedV1}=await import("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🟦️.ts"),findings=await sweepTicketGeneratedV1(context.root,{dryRun,signal,volume,requested:true,language:"both"}),kept=new Map<string,{count:number;bytes:number}>(),keptItems:FleetCollectItemV1[]=[];
  for(const row of findings)if(row.state!=="removed"&&row.state!=="would-remove"){const key=row.reason??row.state,old=kept.get(key)??{count:0,bytes:0};kept.set(key,{count:old.count+1,bytes:old.bytes+row.bytes});keptItems.push({path:row.path,bytes:row.bytes,reason:key});}
  const taken=findings.filter(row=>row.state==="removed"||row.state==="would-remove");
  return{bytes:taken.reduce((sum,row)=>sum+row.bytes,0),kept:grouped(kept),keptItems:listed(keptItems),items:listed(taken.map(row=>({path:row.path,bytes:row.bytes,reason:row.reason??"idle"})))};
 };
 const overlays:FleetCollectCollectorV1=async({dryRun,signal,report})=>{
  const[{landOverlayBaseV1},{readLandPolicyV1},{cleanRemoteRootsV1,remoteCleanProtectedNameV1,remoteWorkerOverlayNameV1,remoteCleanSurveyV1},{REMOTE_OPERATION_POLICY_V1},{toolOverlayV1}]=await Promise.all([import("../../🚉️land/🏠️overlay-base/🟦️.ts"),import("../../🚉️land/🟦️.ts"),import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts"),import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts"),import("../../🚉️land/🎭️stage-run/🧹️retention/🟦️.ts")]);
  const home=context.home??homedir(),base=landOverlayBaseV1(context.root,context.environment,context.home),pattern=new RegExp(REMOTE_OPERATION_POLICY_V1.clean.namePattern,"u"),kept=new Map<string,{count:number;bytes:number}>(),old:string[]=[],staged:{name:string;bytes:number}[]=[],items:FleetCollectItemV1[]=[],keptItems:FleetCollectItemV1[]=[];
  let entries:string[];try{entries=readdirSync(base);}catch{entries=[];}
  for(const name of entries.sort()){
   signal.throwIfAborted();
   if(!pattern.test(name))continue;
   const survey=remoteCleanProtectedNameV1(name)?undefined:await remoteCleanSurveyV1(join(base,name),{signal}),bytes=survey?.bytes??0;
   const foreign=survey!==undefined&&!remoteWorkerOverlayNameV1(name)&&lstatSync(join(base,name),{throwIfNoEntry:false})?.isDirectory()===true&&!toolOverlayV1(base,name);
   if(survey!==undefined&&!remoteWorkerOverlayNameV1(name)&&toolOverlayV1(base,name)){staged.push({name,bytes});continue;}
   const reason=survey===undefined?"protected":survey.blocked??(foreign?"foreign":Date.now()-survey.newestMs<P.overlayAgeMilliseconds?"young":undefined);
   if(reason!==undefined){const row=kept.get(reason)??{count:0,bytes:0};kept.set(reason,{count:row.count+1,bytes:row.bytes+bytes});keptItems.push({path:name,bytes,reason,...reason==="foreign"?{ageHours:Math.floor((Date.now()-survey!.newestMs)/3_600_000)}:{}});}
   else{old.push(name);items.push({path:name,bytes,reason:"aged"});}
  }
  const machine=readFleetMachineV1(context.root),done=await cleanRemoteRootsV1({base,checkout:context.root,stores:machine?.storeRoot===undefined?[]:[machine.storeRoot],names:old,dryRun,signal});
  for(const row of done.kept){const size=items.find(item=>item.path===row.name)?.bytes??0,key=kept.get(row.reason)??{count:0,bytes:0};kept.set(row.reason,{count:key.count+1,bytes:key.bytes+size});keptItems.push({path:row.name,bytes:size,reason:row.reason});}
  const taken=items.filter(item=>done.removed.includes(item.path));
  const{realDiskWritersV1}=await import("../../🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts"),land=staged.length===0||!base.startsWith(join(home,".l")+sep)?undefined:realDiskWritersV1({workspace:context.root,home,tmp:tmpdir(),uid:process.getuid?.()??0,environment:context.environment,language:"both",report,dryRun}).find(row=>row.row.id==="land-overlays"),freed=await land?.collect?.({needBytes:0,signal})??0;
  for(const overlay of staged){
   if(!dryRun&&!existsSync(join(base,overlay.name)))taken.push({path:overlay.name,bytes:overlay.bytes,reason:"land-rule"});
   else{const row=kept.get("land-rule")??{count:0,bytes:0};kept.set("land-rule",{count:row.count+1,bytes:row.bytes+overlay.bytes});keptItems.push({path:overlay.name,bytes:overlay.bytes,reason:"land-rule"});}
  }
  if(dryRun&&freed>0)taken.push({path:"land-overlays",bytes:freed,reason:"land-rule-preview"});
  return{bytes:taken.reduce((sum,item)=>sum+item.bytes,0),kept:grouped(kept),keptItems:listed(keptItems),items:listed(taken)};
 };
 const leakedImages:FleetCollectCollectorV1=async({dryRun,signal,report})=>{
  const{LANE_IMAGES_GO_FROM_ATTACHED_V1,laneImageReclaimPortsV1,laneImageRowsV1,letIdleLaneImagesGoV1,namedLanesV1,sweepLeakedLaneImagesV1}=await import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts"),{readAttachedImagesV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💿️disk-probe/🟦️.ts");
  const root=machinePathV1(context.root,".cache","b","r","m","u"),ports=await laneImageReclaimPortsV1(context.root,signal),rows=new Map(laneImageRowsV1(ports).map(row=>[row.id,row])),state=(id:string)=>rows.get(id)?.state??"not attached",bytes=(id:string)=>rows.get(id)?.bytes??0;
  const lanes=await sweepLeakedLaneImagesV1(context.root,{dryRun,signal}),swept=[...lanes.retired,...lanes.removed],attached=await readAttachedImagesV1();
  const idle=attached===null?[]:(await letIdleLaneImagesGoV1(root,ports,Date.now(),{attached:attached-swept.filter(id=>state(id)==="attached").length,needed:0,from:LANE_IMAGES_GO_FROM_ATTACHED_V1},undefined,dryRun)).gone;
  const gone=[...swept.map(id=>({path:"lane "+id+" ("+state(id)+")",bytes:bytes(id),reason:"creator-gone" as const})),...idle.map(lane=>({path:"idle lane "+lane.id+" ("+state(lane.id)+", "+new Date(lane.lastUseMs).toISOString()+")",bytes:bytes(lane.id),reason:"unreferenced" as const}))],named=namedLanesV1(root).map(lane=>({path:"named lane "+lane.id+" (kept, "+[lane.lastUseMs>0?new Date(lane.lastUseMs).toISOString():"last use unknown",...lane.agent===undefined?[]:["agent "+lane.agent],...lane.workspace===undefined?[]:["workspace "+lane.workspace]].join(", ")+")",bytes:lane.bytes,reason:"cut-named"}));
  for(const row of gone)report(fleetCollectBothV1(dryRun?"item.would-remove":"item.remove",{path:row.path,bytes:formatDiskBytesV1(row.bytes),reason:fleetCollectBothV1(`reason.${row.reason}`)}));
  const found=await collectLeakedImagesV1(context.root,realLeakedImagePortsV1(),{dryRun,signal,report,remove:async path=>{await rm(path,{recursive:true,force:true});}});
  return{...found,bytes:found.bytes+gone.reduce((sum,row)=>sum+row.bytes,0),items:[...gone,...found.items??[]],kept:[...named.length===0?[]:[{reason:"cut-named",count:named.length,bytes:named.reduce((sum,row)=>sum+row.bytes,0)}],...found.kept??[]],keptItems:[...named,...found.keptItems??[]]};
 };
 const leakedProcesses:FleetCollectCollectorV1=({dryRun,signal,report})=>collectLeakedProcessesV1(context.root,realLeakedProcessPortsV1(),{dryRun,signal,report});
 const cacheImages:FleetCollectCollectorV1=async({dryRun,signal,report})=>collectCacheImagesV1(context.root,await realCacheImagePortsV1(context),{dryRun,signal,report,environment:context.environment});
 const implementationPorts=async()=>{
  const{readyRepoBinaryV1}=await import("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts");
  const ports=realImplementationPortsV1(()=>readyRepoBinaryV1(context.home??homedir(),context.environment),context.root),machine=readFleetMachineV1(context.root),store=context.environment.SEMIO_FLEET_STORE_ROOT;
  const replica=()=>{
   if(machine===undefined||store===undefined||store==="")return undefined;
   try{const attest=JSON.parse(readFileSync(join(store,"v1","origins",machine.originId,"attest.json"),"utf8")) as{queue?:{incoming?:number};failures?:{kind?:string;count?:number}[]};return{incoming:Math.max(0,Math.floor(attest.queue?.incoming??0)),failures:(attest.failures??[]).map(row=>({kind:String(row.kind??"unknown"),count:Math.max(0,Math.floor(row.count??0))}))};}catch{return undefined;}
  };
  const errors=()=>{
   if(machine===undefined||store===undefined||store==="")return undefined;
   try{const record=JSON.parse(readFileSync(join(store,"v1","origins",machine.originId,"replica-errors.json"),"utf8")) as{errors?:{key?:string;message?:string}[]};return(record.errors??[]).map(row=>({key:String(row.key??""),message:String(row.message??"")}));}catch{return undefined;}
  };
  return{...ports,replica,errors};
 };
 const implementation:FleetCollectCollectorV1=async({dryRun,signal,report})=>collectImplementationV1(context.root,await implementationPorts(),{dryRun,signal,report,environment:context.environment});
 const implementationRefresh:FleetCollectCollectorV1=async({dryRun,signal,report})=>{
  const[resident,{hostImplementationV1},ports]=await Promise.all([import("../../🏡️resident/🟨️.mjs"),import("../../🧭️invocation/🛰️plan/🟦️.ts"),implementationPorts()]);
  const runtime=resident.hostEndpointsV1(hostImplementationV1(context.root,context.environment),context.environment,undefined,undefined,context.root);
  return collectImplementationRefreshV1(context.root,{...ports,now:()=>Date.now(),generations:()=>resident.liveGenerationsV1({directory:runtime.directory,identity:runtime.identity}),retire:async(row,stop)=>(await resident.retireHostServiceV1({implementation:row.implementation,root:context.root,environment:context.environment,signal:stop,timeoutMilliseconds:P.implementationRefresh.retireTimeoutMilliseconds,only:row.pid}).catch(()=>({retired:false}))).retired},{dryRun,signal,report,environment:context.environment});
 };
 const buildOutputs:FleetCollectCollectorV1=({dryRun,unattended,signal,advance})=>collectBuildOutputsV1(context.root,realBuildOutputsPortsV1(context.root),{dryRun,signal,advance,policy:buildOutputsPolicyV1(unattended===true)});
 const worktreeCache:FleetCollectCollectorV1=({dryRun,signal,report,advance})=>collectWorktreeCacheV1(context.root,realWorktreeCachePortsV1(()=>volume()?.freeBytes??null,context.environment),{dryRun,signal,report,advance,environment:context.environment});
const repositoryPartitions:FleetCollectCollectorV1=({dryRun,signal,report,advance})=>collectRepositoryPartitionsV1(context.root,realRepositoryPartitionsPortsV1(()=>volume()?.freeBytes??null,context.environment),{dryRun,signal,report,advance});
 const staleDaemon:FleetCollectCollectorV1=({dryRun,signal,report})=>collectStaleDaemonV1(realStaleDaemonPortsV1(context),{dryRun,signal,report});
 const fsmonitorDaemons:FleetCollectCollectorV1=({dryRun,signal,report})=>collectFsmonitorDaemonsV1(systemHelperReapPortsV1(),{dryRun,signal,report});
 const sourceSnapshots:FleetCollectCollectorV1=async({dryRun,signal,advance})=>{
  const[{collectSourceSnapshotsV1,sourceSnapshotOpenPathsV1,sourceCutSizeV1},{snapshotBaseV1,snapshotMountsV1},{checkoutSnapshotBaseV1,checkoutSnapshotProtocolV1}]=await Promise.all([import("../🗂️source-snapshots/🟦️.ts"),import("../../📸️snapshot/🪨️lane-store/🟦️.ts"),import("../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")]);
  const workspace=context.environment.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT??context.root,protocol=checkoutSnapshotProtocolV1();
  return collectSourceSnapshotsV1({workspace,environment:context.environment,lanes:()=>snapshotBaseV1(workspace,context.environment,undefined,context.home),cuts:()=>checkoutSnapshotBaseV1(workspace,context.environment),retired:()=>protocol.retiredDirectories.map(name=>join(machinePathV1(workspace,protocol.stateDirectory),name)),openPaths:sourceSnapshotOpenPathsV1,mounts:snapshotMountsV1,free:()=>volume()?.freeBytes??null,size:sourceCutSizeV1,now:()=>Date.now()},{dryRun,signal,advance});
 };
 const setupFolder:FleetCollectCollectorV1=async({dryRun,signal,report})=>{
  const[{protectSetupFolderV1},{entryDirectoryV1}]=await Promise.all([import("../🛟️setup-folder/🟦️.ts"),import("../../../../🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs")]);
  const entry=entryDirectoryV1(context.environment);
  return protectSetupFolderV1({home:context.home??homedir(),origin:readFleetMachineV1(context.root)?.originId,installed:context.environment.SEMIO_FLEET_MESH_DIR??join(entry,"..","mesh"),sealed:join(entry,"gate"),lstat:path=>lstatSync(path,{throwIfNoEntry:false}),realpath:path=>realpathSync(path),read:path=>{try{return readFileSync(path);}catch{return undefined;}},mkdir:path=>{mkdirSync(path,{mode:0o700});}},{dryRun,signal,report});
 };
 return Object.freeze({"unit-cache":unitCache,"content-store":contentStore,"ticket-output":ticketOutput,overlays,"leaked-images":leakedImages,"leaked-processes":leakedProcesses,"worktree-cache":worktreeCache,"cache-images":cacheImages,"build-outputs":buildOutputs,implementation,"implementation-refresh":implementationRefresh,"stale-daemon":staleDaemon,"fsmonitor-daemons":fsmonitorDaemons,"repository-partitions":repositoryPartitions,"source-snapshots":sourceSnapshots,"setup-folder":setupFolder});
}

/** 🔒️ Reports a locked CAS with its observed holder and rejects unfinished preview scans. */
export function casCollectionOutcomeV1(result:Pick<CasCollectionV1,"status"|"lockedBy"|"partial"|"dryRun"|"freedBytes">):FleetCollectClassOutcomeV1{
 if(result.status==="locked")throw new FleetCollectCasBusyV1(result.lockedBy);
 if(result.dryRun&&result.partial)return {bytes:0,refusal:fleetCollectRefusalV1("cas-preview-incomplete")};
 return {bytes:result.freedBytes};
}

/** 🗄️ The outcome of a collection plus what stayed: first the store itself (its status, the bytes of its objects, its root as the one kept item), then objects and bytes per protection class. */
export function casStoreOutcomeV1(root:string,result:CasCollectionV1):FleetCollectClassOutcomeV1{
 const outcome=casCollectionOutcomeV1(result),classes=Object.entries(result.classes??{}).filter(([,row])=>row.objects>0).map(([reason,row])=>({reason:reason==="held"?"unit-cache-held":reason,count:row.objects,bytes:row.bytes}));
 if(result.classes===undefined||outcome.refusal!==undefined)return outcome;
 const reason=`store-${result.status}`,bytes=classes.reduce((sum,row)=>sum+row.bytes,0);
 return{...outcome,kept:[{reason,count:1,bytes},...classes.sort((first,second)=>second.bytes-first.bytes)],keptItems:[{path:root,bytes,reason}]};
}

/** 🗄️ Collects only the CAS root actually opened by the fleet cache host. */
export function cacheHostFleetCollectorsV1(root:string,home?:string):Readonly<Record<string,FleetCollectCollectorV1>>{
 const collector=(preview:boolean):FleetCollectCollectorV1=>async({dryRun,signal,advance})=>{
  if(preview&&!dryRun)return{bytes:0,refusal:fleetCollectRefusalV1("cas-preview-incomplete")};
  const[{collectCasV1,readCasUsageHintV1},{measureCasPartitionV1,casPartitionPolicyForV1},{CAS_POLICY_V1},{casHostAreasV1}]=await Promise.all([
   import("../../🗄️cas/🧹️collector/🟦️.ts"),import("../../🗄️cas/🌡️partition/🟦️.ts"),
   import("../../🗄️cas/🧬️schema/🟦️.ts"),import("../../🗄️cas/📂️areas/🟦️.ts"),
  ]);
  const partition=measureCasPartitionV1(root);
  if(partition===undefined)throw refuseBuildV1("invalid","fleet-collect.cache-host-cas-partition-could-not-be");
  const usage=await readCasUsageHintV1(root),policy=casPartitionPolicyForV1(CAS_POLICY_V1,partition,usage?.bytes);
  let scanned=0,freed=0,timer:ReturnType<typeof setTimeout>|undefined;
  const scanDeadline=new AbortController();
  const expired=()=>({bytes:0,refusal:fleetCollectRefusalV1("cas-preview-scan-timeout",{seconds:P.unreferencedPreviewScanMilliseconds/1000})});
  try{
   const result=await collectCasV1({root,policy,partition,role:"cache-host",areas:preview?[]:await casHostAreasV1(home),dryRun,
    signal:preview?AbortSignal.any([signal,scanDeadline.signal]):signal,
    waitMs:preview?Math.min(policy.lockWaitMs,P.unreferencedPreviewLockMilliseconds):policy.lockWaitMs,
    ...preview?{unreferencedOnly:true,requireLock:true,onLockAcquired:()=>{
     timer=setTimeout(()=>scanDeadline.abort(),P.unreferencedPreviewScanMilliseconds);
     timer.unref?.();
    }}:{},progress:row=>{
     if(row.entries<=scanned&&row.freedBytes<=freed)return;
     scanned=row.entries;freed=row.freedBytes;advance();
    }});
   if(scanDeadline.signal.aborted&&!signal.aborted)return expired();
   const outcome=preview?casCollectionOutcomeV1(result):casStoreOutcomeV1(root,result);
   return preview&&outcome.refusal===undefined?{...outcome,unreferencedPreview:{objects:result.evicted,bytes:outcome.bytes}}:outcome;
  }catch(error){
   if(scanDeadline.signal.aborted&&!signal.aborted)return expired();
   throw error;
  }finally{if(timer!==undefined)clearTimeout(timer);}
 };
 return Object.freeze({"content-store":collector(false),[P.unreferencedPreviewClass]:collector(true)});
}

/** 🧒️ The child program as the live checkout of the worker has it: a role runs from the sealed snapshot it started with, so its own `import.meta.dir` is as old as the role; the same file below the checkout root is what the replica brought last (the framework folder of the path is the anchor), and the host's own copy is used only when the checkout has none.
 * @see ../🧒️isolated/🧪️tests/🟦️.ts */
export function liveFleetCollectEntryV1(root:string,hostEntry:string):string{
 const anchor="🧰️framework",at=hostEntry.lastIndexOf(anchor);
 if(at<0)return hostEntry;
 const live=join(root,hostEntry.slice(at));
 try{return statSync(live).isFile()?live:hostEntry;}catch{return hostEntry;}
}

/** 🧒️ The collectors of this worker as the host runs them: each class of the real collectors (or, for the cache host, of its one CAS root) answers through a fresh child process of the current code (`isolatedFleetCollectorV1`), so the long-lived role that hosts the pickup never runs collector code from the day it started and never blocks its event loop on the walks of a collection (the cache host serves health, get and put from that loop). */
export function isolatedFleetCollectorsV1(context:Readonly<{root:string;environment:NodeJS.ProcessEnv;home?:string;cacheHostCasRoot?:string}>):Readonly<Record<string,FleetCollectCollectorV1>>{
 const entry=liveFleetCollectEntryV1(context.root,join(import.meta.dir,"..","🧒️isolated","🧿️entry","🟦️.ts")),classes=context.cacheHostCasRoot===undefined?realFleetCollectorsV1(context):cacheHostFleetCollectorsV1(context.cacheHostCasRoot,context.home);
 return Object.freeze(Object.fromEntries(Object.keys(classes).map(name=>[name,isolatedFleetCollectorV1({spec:{class:name,root:context.root,...context.cacheHostCasRoot===undefined?{}:{cacheHostCasRoot:context.cacheHostCasRoot},...context.home===undefined?{}:{home:context.home}},entry,environment:context.environment})])));
}

/** 🧠️ The machine-local file of the last self-started collection: an absent, torn or foreign file reads as none, the write is atomic. */
export function fleetCollectPressureFileV1(file:string):NonNullable<Parameters<typeof createFleetCollectPickupV1>[0]["pressureRecord"]>{
 return Object.freeze({
  read:()=>{try{const value=JSON.parse(readFileSync(file,"utf8")) as unknown;return fleetCollectProblemV1("PressureRun",value)===undefined?value as FleetCollectPressureRunV1:undefined;}catch{return undefined;}},
  write:(run:FleetCollectPressureRunV1)=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file+"."+process.pid,JSON.stringify(run));renameSync(file+"."+process.pid,file);},
 });
}

/** 🛎️ The pickup of this worker's own role: the requests of the fleet store addressed to `origin`, verified with the fleet identity, run with the real collectors of this machine; `undefined` for a machine without a fleet store. `busy` names a reason to refuse; `draining` says the role is restarting, so a request is left for the pickup of the next process instead of being refused for good. */
export function createRealFleetCollectPickupV1(input:Readonly<{root:string;environment:NodeJS.ProcessEnv;origin:string;say(line:string):void;signal:AbortSignal;busy?():string|null;draining?():boolean;cacheHostCasRoot?:string}>):FleetCollectPickupV1|undefined{
 const store=input.environment.SEMIO_FLEET_STORE_ROOT;
 if(store===undefined||store==="")return undefined;
 return createFleetCollectPickupV1({origin:input.origin,io:fleetCollectFilesV1(store),signing:realFleetCollectSigningV1(input.root,store),now:Date.now,busy:input.busy??(()=>null),...input.draining===undefined?{}:{draining:input.draining},collectors:isolatedFleetCollectorsV1({root:input.root,environment:input.environment,...input.cacheHostCasRoot===undefined?{}:{cacheHostCasRoot:input.cacheHostCasRoot,...input.environment.HOME===undefined?{}:{home:input.environment.HOME}}}),report:input.say,signal:input.signal,pressure:()=>{try{const row=nativeStatfsSyncV1(machinePathV1(input.root,".cache")),total=Number(row.blocks)*row.bsize;return{freeBytes:Number(row.bavail)*row.bsize,floorBytes:cacheImageReserveBytesV1(total),stepBytes:casPartitionBudgetV1(total).cushionBytes};}catch{return null;}},pressureRecord:fleetCollectPressureFileV1(machinePathV1(input.root,".cache","f","fleet-collect-pressure.json"))});
}
