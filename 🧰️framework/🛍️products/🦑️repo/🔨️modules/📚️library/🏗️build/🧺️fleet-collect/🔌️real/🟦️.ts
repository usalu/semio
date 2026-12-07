import type {CasCollectionV1} from "../../🗄️cas/🧹️collector/🟦️.ts";
import{execFile}from"node:child_process";
import{lstatSync,readdirSync,statfsSync}from"node:fs";
import{rm}from"node:fs/promises";
import{homedir,tmpdir}from"node:os";
import{join}from"node:path";
import{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{createFleetRegistryV1,readFleetMachineV1,signFleetDocumentV1,verifyFleetDocumentV1,type FleetRegistryV1,type FleetRoleV1}from"../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import{FLEET_COLLECT_POLICY_V1 as P,FleetCollectCasBusyV1,fleetCollectRefusalV1,type FleetCollectClassOutcomeV1,type FleetCollectPickupV1,createFleetCollectPickupV1,fleetCollectFilesV1,type FleetCollectCollectorV1,type FleetCollectItemV1,type FleetCollectKeptV1,type FleetCollectSigningV1}from"../🟦️.ts";
import{collectLeakedImagesV1,type LeakedImagePortsV1}from"../🧹️leaked-images/🟦️.ts";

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
   return verifyFleetDocumentV1(registry,origin,role as FleetRoleV1,label,text,signature);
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
  detach:async(devices,signal)=>{
   if(devices.length===0||process.platform!=="darwin"&&process.platform!=="linux")return false;
   for(const device of devices)if((await run(process.platform==="darwin"?"hdiutil":"losetup",process.platform==="darwin"?["detach",device]:["-d",device],signal)).code!==0)return false;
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

const listed=(rows:readonly FleetCollectItemV1[]):readonly FleetCollectItemV1[]=>[...rows].sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1));
const treeBytes=(path:string,budget:number=200000):number=>{let bytes=0;const stack=[path];while(stack.length>0&&budget>0){const current=stack.pop()!;let stats;try{stats=lstatSync(current);}catch{continue;}if(stats.isDirectory()){try{for(const name of readdirSync(current)){stack.push(join(current,name));budget--;}}catch{}}else bytes+=stats.size;}return bytes;};
const grouped=(rows:Map<string,{count:number;bytes:number}>):readonly FleetCollectKeptV1[]=>[...rows].map(([reason,row])=>({reason,...row})).sort((first,second)=>second.bytes-first.bytes||(first.reason<second.reason?-1:1));

/** 🧺️ The collectors of this worker, one per class of the closed set, each the worker's own: the unit cache of the `r` image (`reclaimUnitStorageV1`, up to `targetBytes`; a dry run answers the estimate of `estimateUnitStorageV1`), the content store (the `cas-lru` writer of the disk recovery), the ticket output (the sweep of idle `🗑️generated` folders with the real volume), the overlays and clones of the land base older than `overlayAgeMilliseconds` (never one that holds the checkout or the store), and the leaked images. No request names a command or a path; these functions are all a request can reach. */
export function realFleetCollectorsV1(context:Readonly<{root:string;environment:NodeJS.ProcessEnv;home?:string}>):Readonly<Record<string,FleetCollectCollectorV1>>{
 const volume=()=>{try{const row=statfsSync(machinePathV1(context.root,".cache"));return{freeBytes:Number(row.bavail)*row.bsize,totalBytes:Number(row.blocks)*row.bsize};}catch{return null;}};
 const unitCache:FleetCollectCollectorV1=async({dryRun,signal})=>{
  const[{readyImageStoreV1},{estimateUnitStorageV1,reclaimUnitStorageV1}]=await Promise.all([import("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🖼️image-guard/🟦️.ts"),import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts")]),store=readyImageStoreV1(machinePathV1(context.root,".cache","b","r"));
  return{bytes:await(dryRun?estimateUnitStorageV1:reclaimUnitStorageV1)(store,P.targetBytes,{signal})};
 };
 const contentStore:FleetCollectCollectorV1=async({dryRun,signal,report})=>{
  const{realDiskWritersV1}=await import("../../🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts"),writer=realDiskWritersV1({workspace:context.root,home:context.home??homedir(),tmp:tmpdir(),uid:process.getuid?.()??0,environment:context.environment,language:"both",report,dryRun}).find(row=>row.row.id==="cas-lru");
  return writer?.collect===undefined?{bytes:0}:{bytes:await writer.collect({needBytes:P.targetBytes,signal})};
 };
 const ticketOutput:FleetCollectCollectorV1=async({dryRun,signal})=>{
  const{sweepTicketGeneratedV1}=await import("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🟦️.ts"),findings=await sweepTicketGeneratedV1(context.root,{dryRun,signal,volume,requested:true,language:"both"}),kept=new Map<string,{count:number;bytes:number}>(),keptItems:FleetCollectItemV1[]=[];
  for(const row of findings)if(row.state!=="removed"&&row.state!=="would-remove"){const key=row.reason??row.state,old=kept.get(key)??{count:0,bytes:0};kept.set(key,{count:old.count+1,bytes:old.bytes+row.bytes});keptItems.push({path:row.path,bytes:row.bytes,reason:key});}
  const taken=findings.filter(row=>row.state==="removed"||row.state==="would-remove");
  return{bytes:taken.reduce((sum,row)=>sum+row.bytes,0),kept:grouped(kept),keptItems:listed(keptItems),items:listed(taken.map(row=>({path:row.path,bytes:row.bytes,reason:row.reason??"idle"})))};
 };
 const overlays:FleetCollectCollectorV1=async({dryRun,signal})=>{
  const[{landOverlayBaseV1,readLandPolicyV1},{cleanRemoteRootsV1,remoteCleanProtectedNameV1},{REMOTE_OPERATION_POLICY_V1}]=await Promise.all([import("../../🚉️land/🟦️.ts"),import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts"),import("../../🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts")]);
  const base=landOverlayBaseV1(context.root,context.environment,readLandPolicyV1()),pattern=new RegExp(REMOTE_OPERATION_POLICY_V1.clean.namePattern,"u"),kept=new Map<string,{count:number;bytes:number}>(),old:string[]=[],items:FleetCollectItemV1[]=[],keptItems:FleetCollectItemV1[]=[];
  let entries:string[];try{entries=readdirSync(base);}catch{return{bytes:0};}
  for(const name of entries.sort()){
   signal.throwIfAborted();
   if(!pattern.test(name))continue;
   let at:number;try{at=lstatSync(join(base,name)).mtimeMs;}catch{continue;}
   const protectedName=remoteCleanProtectedNameV1(name),bytes=protectedName?0:treeBytes(join(base,name));
   const reason=protectedName?"protected":Date.now()-at<P.overlayAgeMilliseconds?"young":undefined;
   if(reason!==undefined){const row=kept.get(reason)??{count:0,bytes:0};kept.set(reason,{count:row.count+1,bytes:row.bytes+bytes});keptItems.push({path:name,bytes,reason});}
   else{old.push(name);items.push({path:name,bytes,reason:"aged"});}
  }
  const machine=readFleetMachineV1(context.root),done=await cleanRemoteRootsV1({base,checkout:context.root,stores:machine?.storeRoot===undefined?[]:[machine.storeRoot],names:old,dryRun});
  for(const row of done.kept){const size=items.find(item=>item.path===row.name)?.bytes??0,key=kept.get(row.reason)??{count:0,bytes:0};kept.set(row.reason,{count:key.count+1,bytes:key.bytes+size});keptItems.push({path:row.name,bytes:size,reason:row.reason});}
  const taken=items.filter(item=>done.removed.includes(item.path));
  return{bytes:taken.reduce((sum,item)=>sum+item.bytes,0),kept:grouped(kept),keptItems:listed(keptItems),items:listed(taken)};
 };
 const leakedImages:FleetCollectCollectorV1=({dryRun,signal,report})=>collectLeakedImagesV1(context.root,realLeakedImagePortsV1(),{dryRun,signal,report,remove:async path=>{await rm(path,{recursive:true,force:true});}});
 return Object.freeze({"unit-cache":unitCache,"content-store":contentStore,"ticket-output":ticketOutput,overlays,"leaked-images":leakedImages});
}

/** 🔒️ Reports a locked CAS with its observed holder and rejects unfinished preview scans. */
export function casCollectionOutcomeV1(result:Pick<CasCollectionV1,"status"|"lockedBy"|"partial"|"dryRun"|"freedBytes">):FleetCollectClassOutcomeV1{
 if(result.status==="locked")throw new FleetCollectCasBusyV1(result.lockedBy);
 if(result.dryRun&&result.partial)return {bytes:0,refusal:fleetCollectRefusalV1("cas-preview-incomplete")};
 return {bytes:result.freedBytes};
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
  if(partition===undefined)throw Error("Cache host CAS partition could not be measured");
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
   const outcome=casCollectionOutcomeV1(result);
   return preview&&outcome.refusal===undefined?{...outcome,unreferencedPreview:{objects:result.evicted,bytes:outcome.bytes}}:outcome;
  }catch(error){
   if(scanDeadline.signal.aborted&&!signal.aborted)return expired();
   throw error;
  }finally{if(timer!==undefined)clearTimeout(timer);}
 };
 return Object.freeze({"content-store":collector(false),[P.unreferencedPreviewClass]:collector(true)});
}

/** 🛎️ The pickup of this worker's own role: the requests of the fleet store addressed to `origin`, verified with the fleet identity, run with the real collectors of this machine; `undefined` for a machine without a fleet store. `busy` names a reason to refuse (a restart of the role). */
export function createRealFleetCollectPickupV1(input:Readonly<{root:string;environment:NodeJS.ProcessEnv;origin:string;say(line:string):void;signal:AbortSignal;busy?():string|null;cacheHostCasRoot?:string}>):FleetCollectPickupV1|undefined{
 const store=input.environment.SEMIO_FLEET_STORE_ROOT;
 if(store===undefined||store==="")return undefined;
 return createFleetCollectPickupV1({origin:input.origin,io:fleetCollectFilesV1(store),signing:realFleetCollectSigningV1(input.root,store),now:Date.now,busy:input.busy??(()=>null),collectors:input.cacheHostCasRoot===undefined?realFleetCollectorsV1({root:input.root,environment:input.environment}):cacheHostFleetCollectorsV1(input.cacheHostCasRoot,input.environment.HOME),report:input.say,signal:input.signal});
}
