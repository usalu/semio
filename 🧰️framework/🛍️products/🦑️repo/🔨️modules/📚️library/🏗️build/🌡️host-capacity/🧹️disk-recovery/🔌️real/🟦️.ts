import {bootstrapRepoCommandV1,type RepoExecutableV1} from "../../../📥️caller/🚪️command/🟦️.ts";
import {spawn} from "node:child_process";
import {INODE_PRESSURE_V1,inodePressureFactsV1,type InodePressureV1} from "../../../🧹️cache-gc/🔢️inode-pressure/🟦️.ts";
import {processRecordAliveV1,readProcessStartV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {hostBootAtV1,hostCapacityDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {lstatSync,readFileSync,readdirSync,statSync} from "node:fs";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {readdir,rm,rmdir} from "node:fs/promises";
import {dirname,join} from "node:path";
import {readRunRecordV1,runReferencedIdsV1,selectRunRecordsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {IMAGE_RECOVERY_VOLUME_ENV_V1,type ImageRecoveryVolumeV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧭️volume/🟦️.ts";
import resetSchema from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧬️schema/🔣️.json" with {type:"json"};
import {requestCasVolumeCompactionV1} from "../../../🗄️cas/🧊️volume/🗜️compact/🟦️.ts";
import {planNativeShardReliefV1,readNativeShardsV1,relieveNativeShardsV1} from "../🧱️native-shards/🟦️.ts";
import {nativeShardHoldV1} from "../🧱️native-shards/🔒️hold/🟦️.ts";
import {freeSpaceSyncV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/🟦️.ts";
import {handleTextV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {formatDiskBytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import {DISK_RECOVERY_POLICY_V1,DISK_RECOVERY_TEXTS_V1,DISK_WRITERS_V1,collectInOrderV1,diskReliefV1,relieveVolumeFloorV1,requireDiskWritersV1,type DiskLanguageV1,type DiskWriterRowV1,type DiskWriterV1} from "../🟦️.ts";
import {sweepWorkspaceSandboxImagesV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🧹️image-sweep/🟦️.ts";
import {ownerPoolStagingIoV1,ownerPoolStagingSweepV1} from "../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🧹️staging-sweep/🟦️.ts";
import {casHostAreasV1} from "../../../🗄️cas/📂️areas/🟦️.ts";
import {collectImageSlackV1,describeImageSlackV1,measureImagesV1,type ImageOutcomeV1,type ImageReclaimOutcomeV1} from "../🖼️image-slack/🟦️.ts";
import {collectReplicaStoreV1,readReplicaStoreRoleV1,type ReplicaCompactionV1} from "../🗃️replica-store/🟦️.ts";
import {collectCasV1} from "../../../🗄️cas/🧹️collector/🟦️.ts";
import {casMeasuredPathV1,casPartitionPolicyForV1,casReserveBytesV1,measureCasPartitionV1} from "../../../🗄️cas/🌡️partition/🟦️.ts";
import {volumeMountOfV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/💽️disk-full/🟦️.ts";
import {CAS_POLICY_V1} from "../../../🗄️cas/🧬️schema/🟦️.ts";
import {casUsageV1} from "../../../🗄️cas/🗃️store/📏️usage/🟦️.ts";
import {LAND_CHECKOUT_PROTOCOL_V1,landCheckoutRecordPathV1,landOverlayBaseLockedV1,landOverlayBaseOrphanedV1} from "../../../🚉️land/🏷️checkout/🟦️.ts";
import {retireCompiledCacheV1} from "../🧺️bounds/📦️compiled-cache/🟦️.ts";
import {cacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {applyBoundV1,boundedBytesV1,DISK_BOUNDS_V1,finishedReadVerdictV1,selectExpiredV1,selectRotatedV1,selectTemporaryV1} from "../🧺️bounds/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🔌️ Where the real writers live and what they may touch: the workspace, the home of the user, the temporary directory, the user id, the clock, the liveness of a process and the one spawn of the product's own collector; tests replace every one of them. */
/** 🚪️ Asks the shared fleet store at the gate before an area touches it: `true` while it answers, otherwise the reason is reported in the language of the run (both when none is chosen) and the area counts nothing and frees nothing, so `repo cache gc` never waits on a volume that holds its opens.
 * @see ../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts */
async function fleetStoreAnswersV1(context:Readonly<{language?:DiskLanguageV1;report?:(line:string)=>void}>,storeRoot:string|undefined):Promise<boolean>{
 if(storeRoot===undefined||storeRoot==="")return false;
 await storeGateV1.settle(storeRoot);
 const skipped=storeGateV1.skip(storeRoot);
 if(skipped===undefined)return true;
 const language=context.language??"both";
 context.report?.(language==="en"?skipped.en:language==="de"?skipped.de:`${skipped.en} / ${skipped.de}`);
 return false;
}

export type RealDiskContextV1=Readonly<{workspace:string;home:string;tmp:string;uid:number;environment:Readonly<Record<string,string|undefined>>;now?:()=>number;alive?:(pid:number)=>boolean;dryRun?:boolean;background?:boolean;ledger?:(signal?:AbortSignal,reclaimBytes?:number,areas?:string,dryRun?:boolean)=>Promise<void>;inodeFacts?:(target:InodePressureV1)=>number|null;inodeLedger?:(target:InodePressureV1,signal?:AbortSignal)=>Promise<void>;imageBacked?:boolean;language?:DiskLanguageV1;report?:(line:string)=>void;pressure?:ImagePressureV1;reclaimPressure?:ImagePressureV1&Readonly<{freeBytes:()=>number|undefined}>;retire?:(partition:string,signal?:AbortSignal,recovery?:ImageRecoveryVolumeV1)=>Promise<ImageOutcomeV1>;reclaim?:(partition:string,signal?:AbortSignal,recovery?:ImageRecoveryVolumeV1)=>Promise<ImageReclaimOutcomeV1>;compact?:(storeRoot:string,originId:string,signal?:AbortSignal)=>Promise<ReplicaCompactionV1>;free?:()=>number|undefined}>;

/** 💽️ The path whose measured host pressure selects the image volume and target bytes. */
type ImagePressureV1=Readonly<{path:string;requiredFreeBytes:number}>;

const expand=(template:string,context:RealDiskContextV1):string=>template.replaceAll("{store}",readReplicaStoreRoleV1(context.workspace).storeRoot??"").replaceAll("{workspace}",context.workspace).replaceAll("{home}",context.home).replaceAll("{tmp}",context.tmp.replace(/\/+$/u,"")).replaceAll("{uid}",String(context.uid));
const aliveByDefault=(pid:number):boolean=>processRecordAliveV1(pid);

/** 🚀️ Runs `repo cache gc` of this workspace as the product's own collector and waits for it, in a clean environment that marks it as a child of the recovery so that it never starts a recovery itself. */
export async function runLedgerCollectorV1(workspace:string,environment:Readonly<Record<string,string|undefined>>,signal?:AbortSignal,reclaimBytes?:number,areas?:string,marks:Readonly<Record<string,string>>={},executable?:RepoExecutableV1,dryRun:boolean=false,inodePressure?:InodePressureV1):Promise<void>{
 signal?.throwIfAborted();
 if(environment[DISK_RECOVERY_POLICY_V1.environmentChild]==="1")return;
 const{graphCollectorEnvironmentV1}=await import("../../../🧹️cache-gc/🚀️launch/🟦️.ts");
 await new Promise<void>((accept,reject)=>{
  const [command,args,env]=bootstrapRepoCommandV1(workspace,["cache","gc",...areas===undefined?[]:["--area="+areas],...reclaimBytes!==undefined&&reclaimBytes>0?["--reclaim="+Math.ceil(reclaimBytes)]:[],...dryRun?["--dry-run"]:[]],{...graphCollectorEnvironmentV1(environment),[INODE_PRESSURE_V1.environment]:inodePressure===undefined?undefined:JSON.stringify(inodePressure),...inodePressure===undefined?{}:{[INODE_PRESSURE_V1.developmentEnvironment]:"1"},[DISK_RECOVERY_POLICY_V1.environmentChild]:"1",...marks},executable??[environment.SEMIO_REPO_BINARY||"repo"]);
  const child=spawn(command,args,{cwd:workspace,env,stdio:"ignore",windowsHide:true,signal});
  child.on("error",reject);child.on("exit",code=>code===0?accept():reject(refuseBuildV1("failed","host-capacity.repo-cache-gc-exited-with",{code:String(code)})));
 });
}

/** 🚀️ Binds image recovery targets to the build launcher and a clean workspace environment. */
export async function imageRecoveryCommandV1(workspace:string,action:"regrow"|"reclaim",partition:string,environment:Readonly<Record<string,string|undefined>>,recovery?:ImageRecoveryVolumeV1,deferred=false){
 const {graphCollectorEnvironmentV1}=await import("../../../🧹️cache-gc/🚀️launch/🟦️.ts");
 return bootstrapRepoCommandV1(workspace,["run",`repo-cache-reset:cache-${action}-${partition}`],{...graphCollectorEnvironmentV1(environment),[DISK_RECOVERY_POLICY_V1.environmentChild]:"1",...deferred?{[DISK_RECOVERY_POLICY_V1.environmentDeferred]:"1"}:{},...(recovery?{[IMAGE_RECOVERY_VOLUME_ENV_V1]:JSON.stringify(recovery)}:{})},[environment.SEMIO_REPO_BINARY||"repo"]);
}

/** 🖼️ Retires one idle elastic image through the product's own exclusive non-waiting regrow (`repo run repo-cache-reset:cache-regrow-<partition>`), in a clean environment that marks the child of the recovery; the child prints one JSON line with the outcome (`retired`, `held` while a command holds the image mapped, `journal` when the journal does not admit whole retirement) and is killed with the signal, which leaves the image whole or retired, never half. */
export async function runImageRegrowV1(workspace:string,partition:string,environment:Readonly<Record<string,string|undefined>>,signal?:AbortSignal,recovery?:ImageRecoveryVolumeV1,deferred=false):Promise<ImageOutcomeV1>{
 const [command,args,env]=await imageRecoveryCommandV1(workspace,"regrow",partition,environment,recovery,deferred);
 return new Promise<ImageOutcomeV1>(accept=>{
  let out="";const child=spawn(command,args,{cwd:workspace,env,stdio:["ignore","pipe","ignore"],windowsHide:true,signal});
  child.stdout!.on("data",chunk=>{out=(out+String(chunk)).slice(-4096);});
  child.on("error",error=>accept({kind:"failed",message:error.message}));
  child.on("close",code=>{
   if(code!==0){accept({kind:"failed",message:"regrow exited with "+code});return;}
   const line=out.split("\n").reverse().find(item=>item.includes('"repository-cache-regrow"'));
   try{
    const receipt=JSON.parse(line??"null") as {version?:number;kind?:string;partition?:string;outcome?:string}|null,kind=receipt?.outcome;
    if(receipt?.version===1&&receipt.kind==="repository-cache-regrow"&&receipt.partition===partition&&(kind==="retired"||kind==="held"||kind==="journal"||kind==="skipped")){accept({kind});return;}
   }catch{}
   accept({kind:"failed",message:"regrow answered no exact outcome"});
  });
 });
}

/** 🔎️ Interprets a terminal receipt for the requested image; only a settled, measured cycle can establish that it returned no backing blocks. */
export function readImageReclaimReceiptV1(value:unknown,partition:string):ImageReclaimOutcomeV1{
 if(validateJsonSchemaSubset({$defs:resetSchema.$defs,$ref:"#/$defs/ImageReclaimReceipt"},value).length)return{kind:"unconfirmed"};
 type SkipReason=(typeof resetSchema.$defs.ImageReclaimSkipReason.enum)[number];
 const receipt=value as Readonly<{partition:string;outcome:"skipped"|"reclaimed";reason?:SkipReason;settled:boolean;beforeBytes:number;afterBytes:number}>,{beforeBytes,afterBytes,reason}=receipt;
 if(receipt.partition!==partition)return{kind:"unconfirmed"};
 if(receipt.outcome==="skipped")return reason!==undefined&&(resetSchema.$defs.ImageReclaimSkipReason.enum as readonly string[]).includes(reason)&&!receipt.settled&&beforeBytes===0&&afterBytes===0?{kind:"skipped",reason}:{kind:"unconfirmed"};
 if(reason!==undefined)return{kind:"unconfirmed"};
 if(!receipt.settled||beforeBytes===0||afterBytes>beforeBytes)return{kind:"unconfirmed"};
 return{kind:afterBytes<beforeBytes?"reclaimed":"unchanged"};
}

/** ♻️ Returns the blocks of one idle bloated image in place through the product's own exclusive non-waiting reclaim (`repo run repo-cache-reset:cache-reclaim-<partition>`: detach, attach once through the UNMAP-capable stack, settle, detach), in a clean environment that marks the child of the recovery; the child prints one JSON line (`reclaimed`, or `skipped` with the observed reason) and is killed with the signal, which leaves the image detached and whole. */
export async function runImageReclaimV1(workspace:string,partition:string,environment:Readonly<Record<string,string|undefined>>,signal?:AbortSignal,recovery?:ImageRecoveryVolumeV1,deferred=false):Promise<ImageReclaimOutcomeV1>{
 const [command,args,env]=await imageRecoveryCommandV1(workspace,"reclaim",partition,environment,recovery,deferred);
 return new Promise<ImageReclaimOutcomeV1>(accept=>{
  let out="";const child=spawn(command,args,{cwd:workspace,env,stdio:["ignore","pipe","ignore"],windowsHide:true,signal});
  child.stdout!.on("data",chunk=>{out=(out+String(chunk)).slice(-4096);});
  child.on("error",error=>accept({kind:"failed",message:error.message}));
  child.on("close",code=>{
    if(code!==0){accept({kind:"failed",message:"reclaim exited with "+code});return;}
    const line=out.split("\n").reverse().find(item=>item.includes('"repository-cache-reclaim"'));
    try{accept(readImageReclaimReceiptV1(JSON.parse(line??"null"),partition));}catch{accept({kind:"unconfirmed"});}
   });
 });
}

/** 🗃️ Compacts the replica store through the native `repo replica compaction --apply --json` (the binary of `SEMIO_REPO_BINARY`, else `repo` of the path), which reads the compaction settings of the topology itself; the child is killed with the signal, which leaves the store whole (a blob it had set aside is put back by the next run), and exit 0 and 1 both carry the JSON answer (1 is `locked`, `refused` or `aborted`). */
export function compactReplicaStoreV1(storeRoot:string,originId:string,signal?:AbortSignal,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<ReplicaCompactionV1>{
 return new Promise((accept,fail)=>{
  let out="";
  const child=spawn(environment.SEMIO_REPO_BINARY||"repo",["replica","compaction","--apply","--json","--origin",originId,"--store",storeRoot,"--language","en"],{env:{...environment} as NodeJS.ProcessEnv,stdio:["ignore","pipe","ignore"],windowsHide:true,signal});
  child.stdout!.on("data",chunk=>{out+=String(chunk);});
  child.on("error",fail);
  child.on("close",code=>{
   try{
    const line=out.split("\n").reverse().find(item=>item.startsWith("{")),result=JSON.parse(line??"null") as {skipped:ReplicaCompactionV1["skipped"];blobBytes:number;segmentBytes:number}|null;
    if(code!==null&&code<=1&&result!==null&&typeof result.blobBytes==="number"&&typeof result.segmentBytes==="number"){accept({skipped:result.skipped,bytes:result.blobBytes+result.segmentBytes});return;}
   }catch{}
   fail(Error("replica compaction answered no exact outcome (exit "+String(code)+")"));
  });
 });
}

/** 🗂️ Binds the registry to the real collectors of this machine: the in-process ones (rotation, age bounds, staging sweep, image sweep, the host store) and the one spawn of `repo cache gc` that serves every ledger row once; the manual rows stay without a collector and are only listed. */
export function realDiskWritersV1(context:RealDiskContextV1,rows:readonly DiskWriterRowV1[]=requireDiskWritersV1(DISK_WRITERS_V1)):readonly DiskWriterV1[]{
 const now=context.now??Date.now,alive=context.alive??aliveByDefault,dryRun=context.dryRun===true,limit=DISK_RECOVERY_POLICY_V1.measureEntryLimit,bounds=DISK_BOUNDS_V1;
 const ledgerRan=new Set<string>();
 const collectorMarks=context.background===true?{[DISK_RECOVERY_POLICY_V1.environmentDeferred]:"1"}:{};
 const ledger=async(signal?:AbortSignal,reclaimBytes?:number,requested?:string):Promise<number>=>{let areas=requested;if(context.background===true){const{ledgerOverBudgetAreasV1}=await import("../../../🧹️cache-gc/📏️pressure/🟦️.ts"),over=await ledgerOverBudgetAreasV1(context.workspace),wanted=requested===undefined?over:requested.split(",").filter(area=>over.includes(area));if(!wanted.length)return 0;areas=wanted.join(",");}const key=areas??"*";if(ledgerRan.has(key))return 0;ledgerRan.add(key);await(context.ledger??((abort,need,only,dry)=>runLedgerCollectorV1(context.workspace,context.environment,abort,need,only,collectorMarks,undefined,dry)))(signal,reclaimBytes,areas,dryRun);return 0;};
 const imageBacked=context.imageBacked??process.platform==="darwin";
 const tree=(root:string)=>async(signal?:AbortSignal)=>(await boundedBytesV1(root,limit,signal)).bytes;
 const temporaryRoot=context.tmp;
 const bind=(declared:DiskWriterRowV1):DiskWriterV1=>{
  const row:DiskWriterRowV1={...declared,relief:diskReliefV1(declared,imageBacked)},root=expand(row.root,context),base:DiskWriterV1={row,root,measure:tree(root)};
  switch(row.id){
   case "run-records":return{...base,collect:async({signal})=>{
    const at=now();let bootAtMs=0;
    if(context.alive===undefined)try{bootAtMs=hostBootAtV1(hostCapacityDirectoryV1(context.environment),at,undefined,false);}catch{}
    const birth=context.alive===undefined?readProcessStartV1:(pid:number)=>alive(pid)?"unknown" as const:"gone" as const;
    const {ticketGeneratedFoldersV1}=await import("../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🟦️.ts"),{localOutputTicketStatusV1}=await import("../../../../🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts"),referenced=new Set<string>();
    for(const folder of await ticketGeneratedFoldersV1(context.workspace)){
     let status:string;try{status=localOutputTicketStatusV1(readFileSync(join(dirname(folder),"🎫️ticket.json"),"utf8"));}catch{status="unknown";}
     if(status==="closed")continue;
     try{for(const id of runReferencedIdsV1(readFileSync(join(folder,"run-references.jsonl"),"utf8")))referenced.add(id);}catch{}
    }
    return(await applyBoundV1({directory:root,limit,dryRun,signal,select:entries=>selectRunRecordsV1(entries.map(entry=>({...entry,record:readRunRecordV1(join(root,entry.name))})),at,bounds.runRecords,birth,bootAtMs,referenced)})).freedBytes;
   }};
   case "ticket-output":return{...base,measure:async()=>0,collect:async({signal})=>{
    const{sweepTicketGeneratedV1}=await import("../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🟦️.ts");
    const found=await sweepTicketGeneratedV1(context.workspace,{requested:true,dryRun,language:context.language??"both",...signal===undefined?{}:{signal},...context.report===undefined?{}:{report:context.report}});
    return found.reduce((sum,item)=>item.state==="removed"?sum+item.bytes:sum,0);
   }};
   case "land-overlays":
   case "land-overlays-cas":return{...base,collect:async({signal})=>{
    const {remoteCleanProtectedNameV1,remoteWorkerOverlayNameV1}=await import("../../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts");
    const children=await readdir(root,{withFileTypes:true}).catch(()=>[]),names=new Set(children.map(child=>child.name));
    let freed=0;
    for(const child of children){
     signal?.throwIfAborted();
     const name=child.name,base=join(root,name);
     if(name.endsWith(LAND_CHECKOUT_PROTOCOL_V1.recordSuffix)){if(!names.has(name.slice(0,-LAND_CHECKOUT_PROTOCOL_V1.recordSuffix.length))&&!dryRun)await rm(base,{force:true});continue;}
     if(!child.isDirectory()||landOverlayBaseLockedV1(base,alive))continue;
     const orphaned=landOverlayBaseOrphanedV1(base,alive);
     freed+=(await applyBoundV1({
      directory:base,limit,dryRun,signal,recentMs:orphaned?undefined:bounds.landOverlays.maximumAgeMilliseconds,
      candidate:entry=>!remoteCleanProtectedNameV1(entry.name)&&!remoteWorkerOverlayNameV1(entry.name),
      select:entries=>orphaned?entries.map(entry=>entry.name):selectExpiredV1(entries,now(),bounds.landOverlays),
     })).freedBytes;
     if(orphaned&&!dryRun){
      const removed=await rmdir(base).then(()=>true,error=>{
       if(error?.code==="ENOENT"||error?.code==="ENOTEMPTY"||error?.code==="EEXIST")return false;
       throw error;
      });
      if(removed)await rm(landCheckoutRecordPathV1(base),{force:true});
     }
    }
    return freed;
   }};
   case "stale-waves":return{...base,collect:async({signal})=>(await applyBoundV1({directory:root,limit,dryRun,signal,select:entries=>selectExpiredV1(entries,now(),bounds.waves)})).freedBytes};
   case "task-views":{
    const place=async():Promise<string>=>{const{taskViewsDirectoryV1}=await import("../../../🏞️task-view/🟦️.ts");return taskViewsDirectoryV1(context.workspace);};
    return{...base,describe:async()=>({root:await place()}),measure:async signal=>(await boundedBytesV1(await place(),limit,signal)).bytes,collect:async({signal})=>{const{collectTaskViewsV1}=await import("../../../🏞️task-view/🟦️.ts");return (await collectTaskViewsV1({directory:await place(),dryRun,signal,now,alive})).freedBytes;}};
   }
   case "test-scratch":{
    const unmounted=(entry:{name:string})=>{try{const own=statSync(join(root,entry.name)).dev;return readdirSync(join(root,entry.name),{withFileTypes:true}).every(child=>!child.isDirectory()||statSync(join(root,entry.name,child.name)).dev===own);}catch{return false;}};
    return{...base,collect:async({signal})=>(await applyBoundV1({directory:root,limit,dryRun,signal,candidate:unmounted,select:entries=>selectExpiredV1(entries.filter(unmounted),now(),bounds.testScratch)})).freedBytes};
   }
   case "replica-lost":return{...base,collect:async({signal})=>(await applyBoundV1({directory:root,limit,dryRun,signal,select:entries=>selectExpiredV1(entries,now(),bounds.replicaLost)})).freedBytes};
   case "footprint-logs":return{...base,collect:async({signal})=>(await applyBoundV1({directory:root,limit,dryRun,signal,select:entries=>selectRotatedV1(entries,now(),bounds.footprintLogs)})).freedBytes};
   case "read-verdicts":return{...base,collect:async({signal})=>{
    const candidate=finishedReadVerdictV1(now(),bounds.readVerdicts,alive);
    return (await applyBoundV1({directory:root,limit,dryRun,signal,candidate,select:entries=>entries.filter(candidate).map(entry=>entry.name)})).freedBytes;
   }};
   case "leaked-staging":return{...base,measure:async signal=>{let bytes=0;for(const name of await readdir(temporaryRoot).catch(()=>[] as string[]))if(name.startsWith(bounds.temporaryDirectories.prefix))bytes+=(await boundedBytesV1(join(temporaryRoot,name),limit,signal)).bytes;return bytes;},collect:async({signal})=>{
    if(!dryRun)ownerPoolStagingSweepV1({parents:[temporaryRoot],own:"",io:ownerPoolStagingIoV1});
    const idle=(entry:Parameters<typeof selectTemporaryV1>[0][number])=>selectTemporaryV1([entry],now(),bounds.temporaryDirectories,alive).length>0;
    return (await applyBoundV1({directory:temporaryRoot,limit,dryRun,signal,candidate:idle,select:entries=>selectTemporaryV1(entries,now(),bounds.temporaryDirectories,alive)})).freedBytes;
   }};
   case "wasmtime-compiled-cache":{
    const cache=join(context.environment.SEMIO_HOME??context.home,".semio","cache","wasmtime");
    return{...base,root:cache,measure:tree(cache),collect:async({signal})=>(await retireCompiledCacheV1(cache,{now:now(),dryRun,signal,limit,bound:bounds.compiledCache})).bytes};
   }
   case "fleet-store-staging":{
    const storeRoot=readReplicaStoreRoleV1(context.workspace).storeRoot,staging=storeRoot===undefined?undefined:join(storeRoot,"v1","tmp");
    return{...base,root:staging??"",measure:async signal=>{let bytes=0;if(!await fleetStoreAnswersV1(context,storeRoot))return 0;if(staging!==undefined)for(const name of await readdir(staging).catch(()=>[] as string[]))bytes+=(await boundedBytesV1(join(staging,name),limit,signal)).bytes;return bytes;},collect:async({signal})=>{
     if(storeRoot===undefined||!await fleetStoreAnswersV1(context,storeRoot))return 0;
     const{reclaimStagingTreesV1,STAGING_TREES_POLICY_V1}=await import("../../../../../🤝️shared-worktree/📒️journal/🧹️staging-trees/🟦️.ts"),{reclaimStagingV1}=await import("../../../../../🤝️shared-worktree/📒️journal/🟦️.ts"),originId=readReplicaStoreRoleV1(context.workspace).originId;
     const trees=await reclaimStagingTreesV1(storeRoot,{...originId===undefined?{}:{originId},now:now(),dryRun,signal});
     const files=dryRun?{bytes:0}:await reclaimStagingV1(storeRoot,{olderThanMilliseconds:STAGING_TREES_POLICY_V1.fileGraceMilliseconds,now:now()});
     return trees.bytes+files.bytes;
    }};
   }
   case "nx-native-data":return{...base,measure:async()=>readNativeShardsV1(context.workspace).reduce((sum,fact)=>sum+planNativeShardReliefV1([fact]).reduce((bytes,item)=>bytes+item.bytes,0),0),collect:async({signal})=>(await relieveNativeShardsV1({facts:readNativeShardsV1(context.workspace),hold:nativeShardHoldV1(context.workspace),language:context.language??"both",dryRun,signal})).freedBytes};
   case "leaked-images":return{...base,measure:async()=>0,collect:async({signal})=>{if(process.platform==="darwin"&&!dryRun)await sweepWorkspaceSandboxImagesV1(context.workspace,signal);return 0;}};
   case "cas-lru":return{...base,measure:async signal=>(await casUsageV1(root,signal)).bytes,collect:async({signal})=>{
    const partition=measureCasPartitionV1(root);
    return (await collectCasV1({root,policy:casPartitionPolicyForV1(CAS_POLICY_V1,partition),role:"recovery",areas:await casHostAreasV1(context.home),partition,signal,dryRun})).freedBytes;
   }};
   case "cas-volume":return{...base,measure:async()=>0,collect:async({signal})=>{
    if(process.platform!=="darwin"||dryRun)return 0;
    requestCasVolumeCompactionV1(root);
    return 0;
   }};
   case "image-slack":return{...base,measure:async()=>process.platform==="darwin"?describeImageSlackV1(measureImagesV1(context.workspace)).bytes:0,describe:async()=>{const detail=describeImageSlackV1(measureImagesV1(context.workspace));return{root:detail.root,command:detail.command};},collect:async({needBytes,signal})=>{
    if(process.platform!=="darwin"||dryRun)return 0;
    const pressure=context.pressure??context.reclaimPressure;
    let recovery:ImageRecoveryVolumeV1|undefined;
    if(pressure)try{recovery={version:1,device:statSync(pressure.path).dev,requiredFreeBytes:pressure.requiredFreeBytes};}catch{return 0;}
    const retirement=context.pressure===undefined?undefined:recovery;
    const free=context.free??context.reclaimPressure?.freeBytes??(()=>freeSpaceSyncV1(pressure?.path??machinePathV1(context.workspace,".cache"))?.availableBytes);
    if(context.reclaimPressure!==undefined&&free()===undefined)return 0;
    const retire=(partition:string,abort?:AbortSignal)=>context.retire?.(partition,abort,retirement)??runImageRegrowV1(context.workspace,partition,context.environment,abort,retirement,context.background===true);
    const reclaim=(partition:string,abort?:AbortSignal)=>context.reclaim?.(partition,abort,recovery)??runImageReclaimV1(context.workspace,partition,context.environment,abort,recovery,context.background===true);
    return (await collectImageSlackV1({rows:measureImagesV1(context.workspace),targetFreeBytes:recovery?.requiredFreeBytes??(free()??0)+needBytes,pressureDevice:recovery?.device,inspectDetached:retirement!==undefined,freeBytes:free,reclaim,retire,language:context.language??"both",report:context.report,signal})).freedBytes;
   }};
   case "replica-store":{const role=readReplicaStoreRoleV1(context.workspace);return{...base,root:role.storeRoot??"",measure:async signal=>{if(role.kind!=="server"||!await fleetStoreAnswersV1(context,role.storeRoot))return 0;const{storeReportV1,compactionDefaultsV1}=await import("../../../../../🤝️shared-worktree/🗜️compaction/🟦️.ts"),report=await storeReportV1(role.storeRoot!,compactionDefaultsV1,now(),signal,true);return report.reclaimable.bytes+(report.reclaimable.blobs?.bytes??0);},describe:async()=>({root:role.storeRoot??"",command:role.kind==="worker"?"on "+role.groupId+"-server: "+row.command:row.command}),collect:async({signal})=>{
    if(dryRun||!await fleetStoreAnswersV1(context,role.storeRoot))return 0;
    const free=context.free??(()=>freeSpaceSyncV1(context.workspace)?.availableBytes),before=free()??0;
    await collectReplicaStoreV1({role,compact:context.compact??compactReplicaStoreV1,language:context.language??"both",report:context.report,signal});
    return Math.max(0,(free()??before)-before);
   }};}
   case "bun-cache":return{...base,collect:async({signal})=>{
    signal?.throwIfAborted();
    if(dryRun||!lstatSync(root,{throwIfNoEntry:false})?.isDirectory())return 0;
    await runLedgerCollectorV1(context.workspace,context.environment,signal,undefined,"dependencies",{...collectorMarks,[DISK_RECOVERY_POLICY_V1.environmentBunCache]:"1"});
    return 0;
   }};
   case "source-snapshots":{
    const directory=async()=>{const {snapshotBaseV1}=await import("../../../📸️snapshot/🪨️lane-store/🟦️.ts");return snapshotBaseV1(context.environment.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT??context.workspace,context.environment,undefined,context.home);};
    return{...base,measure:async signal=>tree(await directory())(signal),describe:async()=>({root:await directory()}),collect:async({needBytes,signal})=>{
    const pressure=context.pressure??context.reclaimPressure;
    if(dryRun||pressure===undefined||needBytes<=0)return 0;
    const measure=context.free??context.reclaimPressure?.freeBytes??(()=>freeSpaceSyncV1(pressure.path)?.availableBytes);
    const availableBytes=()=>measure()??null;
    const before=availableBytes(),targetAvailableBytes=pressure.requiredFreeBytes;
    if(before===null||before>=targetAvailableBytes)return 0;
    const quietMs=cacheLedgerV1().areas.find(area=>area.id==="source-snapshots")?.collect?.quietMs;
    if(quietMs===undefined)return 0;
    const {snapshotBackingKindV1,snapshotPruneBackingV1}=await import("../../../📸️snapshot/🪨️lane-store/🟦️.ts");
    const {default:watermark}=await import("../../🧹️disk-watermark/🔣️.json",{with:{type:"json"}}),hosted=watermark.floor.sparseImages.map(image=>({mount:image.mount.replace("{home}",context.home),backing:image.backing.replace("{home}",context.home)}));
    const base=await directory(),constrained=snapshotBackingKindV1(base,pressure.path,{hosted});
    await snapshotPruneBackingV1(base,pressure.path,now(),{targetAvailableBytes,quietMs,availableBytes},{signal,hosted});
    if(constrained!==undefined&&(availableBytes()??before)<targetAvailableBytes){const {pruneCheckoutSnapshotsV1}=await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");await pruneCheckoutSnapshotsV1({workspace:context.environment.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT??context.workspace,environment:context.environment,retained:3,maximumTotalBytes:Number.MAX_SAFE_INTEGER,minimumFreeBytes:0,quietMs}).catch(()=>[]);}
    return Math.max(0,(availableBytes()??before)-before);
   }};
   }
   case "compile-caches":return{...base,collect:async({needBytes,inodePressure,signal})=>{
    await ledger(signal,needBytes);
    if(inodePressure!==undefined&&!dryRun){signal?.throwIfAborted();const free=(context.inodeFacts??inodePressureFactsV1)(inodePressure);if(free!==null&&free<inodePressure.floor)await(context.inodeLedger??((target,abort)=>runLedgerCollectorV1(context.workspace,context.environment,abort,undefined,INODE_PRESSURE_V1.owner,collectorMarks,undefined,false,target)))(inodePressure,signal);}
    return 0;
   }};
   default:return row.collector==="ledger"&&(row.relief==="host"||row.relief==="image")?{...base,collect:({needBytes,signal})=>ledger(signal,needBytes,/--area=([a-z0-9,-]+)/u.exec(row.command)?.[1])}:base;
  }
 };
 return Object.freeze(rows.map(bind));
}

function deviceOf(path:string):number|undefined{
 try{return statSync(path,{throwIfNoEntry:false})?.dev;}catch{return undefined;}
}

/** 🌊️ Relieves the cache volume with the ordinary floor collectors, then the bounded backing-floor writers on the image's own filesystem if its reserve is still short. */
export async function relieveMachineVolumeV1(context:RealDiskContextV1,request:Readonly<{root:string;targetFreeBytes:number;signal?:AbortSignal}>):Promise<void>{
 const initial=measureCasPartitionV1(request.root);
 if(initial===undefined||initial.freeBytes>=request.targetFreeBytes)return;
 const imageReserve=casReserveBytesV1(CAS_POLICY_V1,initial);
 const backingPath=initial.ownedVolume===undefined?undefined:casMeasuredPathV1(request.root);
 const backing=backingPath!==undefined&&initial.hostTotalBytes!==undefined&&request.targetFreeBytes>imageReserve?{
  path:backingPath,
  partition:volumeMountOfV1(backingPath),
  targetFreeBytes:casReserveBytesV1(CAS_POLICY_V1,{totalBytes:initial.hostTotalBytes,...initial.role===undefined?{}:{role:initial.role}})+request.targetFreeBytes-imageReserve,
 }:undefined;
 let first:ReturnType<typeof measureCasPartitionV1>=initial;
 const facts=()=>{
  const partition=first??measureCasPartitionV1(request.root);
  first=undefined;
  if(partition===undefined)return undefined;
  if(backing===undefined)return{partition:partition.partition,totalBytes:partition.totalBytes,freeBytes:partition.freeBytes};
  if(partition.ownedVolume===undefined||partition.hostTotalBytes===undefined)return undefined;
  return{partition:backing.partition,totalBytes:partition.hostTotalBytes,freeBytes:partition.ownedVolume.backingFreeBytes};
 };
 const control={facts,targetFreeBytes:backing?.targetFreeBytes??request.targetFreeBytes,language:context.language??"both",...context.report===undefined?{}:{report:context.report},...request.signal===undefined?{}:{signal:request.signal}} as const;
 const registered=realDiskWritersV1(backing===undefined?context:{...context,pressure:{path:backing.path,requiredFreeBytes:backing.targetFreeBytes},free:()=>facts()?.freeBytes});
 const floor=await relieveVolumeFloorV1({...control,writers:registered});
 if(floor.reached||backing===undefined)return;
 const current=facts(),device=deviceOf(backing.path);
 if(current===undefined||current.freeBytes>=backing.targetFreeBytes||device===undefined)return;
 const writers:DiskWriterV1[]=[];
 for(const writer of registered){
  if(!writer.row.backingFloor||writer.row.relief!=="host"||writer.collect===undefined)continue;
  request.signal?.throwIfAborted();
  const description=writer.describe===undefined?undefined:await writer.describe(request.signal).catch(()=>null);
  request.signal?.throwIfAborted();
  if(description===null)continue;
  const root=description?.root??writer.root,collect=writer.collect;
  if(deviceOf(root)===device)writers.push({...writer,collect:input=>deviceOf(root)===device?collect(input):Promise.resolve(0)});
 }
 if(writers.length>0)await collectInOrderV1({...control,current,writers,steps:[]});
}

/** 🧺️ Applies the in-process bounds of the machine (waves, footprint logs, read verdicts, staging and temporary directories, the files the replica overwrote) as `repo cache gc` does after the ledger: each bound answers the bytes it freed, or would free in a dry run, and the line that says so in the language asked for. */
export async function collectMachineBoundsV1(context:RealDiskContextV1,language:"en"|"de",signal?:AbortSignal,progress?:(stage:string)=>Promise<void>):Promise<Readonly<{lines:readonly string[];freed:Readonly<Record<string,number>>}>>{
 const lines:string[]=[],freed:Record<string,number>={};
 for(const writer of realDiskWritersV1(context).filter(item=>(item.row.relief==="host"||item.row.collector==="native-shards")&&["age-prune","log-rotate","staging-sweep","native-shards"].includes(item.row.collector)&&item.collect!==undefined).sort((first,second)=>first.row.priority-second.row.priority)){
  signal?.throwIfAborted();await progress?.("bound-"+writer.row.id);
  const bytes=await writer.collect!({needBytes:0,signal}).catch(()=>0);
  freed[writer.row.id]=bytes;lines.push(handleTextV1(DISK_RECOVERY_TEXTS_V1,context.dryRun===true?"bounds.dry":"bounds.freed",language,{id:writer.row.id,freed:formatDiskBytesV1(bytes)}));
 }
 return{lines,freed};
}
