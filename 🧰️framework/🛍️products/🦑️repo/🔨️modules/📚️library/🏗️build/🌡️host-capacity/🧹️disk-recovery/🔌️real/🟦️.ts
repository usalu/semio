import {bootstrapRepoCommandV1,type RepoExecutableV1} from "../../../📥️caller/🚪️command/🟦️.ts";
import {collectDeadPrivateOverlaysV1} from "./🪟️private-overlay/🟦️.ts";
import {spawn} from "node:child_process";
import {INODE_PRESSURE_V1,inodePressureFactsV1,type InodePressureV1} from "../../../🧹️cache-gc/🔢️inode-pressure/🟦️.ts";
import {processRecordAliveV1,readProcessStartV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {hostBootAtV1,hostCapacityDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {lstatSync,readdirSync,statSync} from "node:fs";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {readdir,rm,rmdir} from "node:fs/promises";
import {join} from "node:path";
import {readRunRecordV1,RUN_RECORD_POLICY_V1,selectRunRecordsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import resetSchema from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧬️schema/🔣️.json" with {type:"json"};
import {planNativeShardReliefV1,readNativeShardsV1,relieveNativeShardsV1} from "../🧱️native-shards/🟦️.ts";
import {nativeShardHoldV1} from "../🧱️native-shards/🔒️hold/🟦️.ts";
import {freeSpaceSyncV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/🟦️.ts";
import {handleTextV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {formatDiskBytesV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import {DISK_RECOVERY_POLICY_V1,DISK_RECOVERY_TEXTS_V1,DISK_WRITERS_V1,diskReliefV1,relieveVolumeFloorV1,requireDiskWritersV1,type DiskLanguageV1,type DiskWriterRowV1,type DiskWriterV1} from "../🟦️.ts";
import {sweepWorkspaceSandboxImagesV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🧹️image-sweep/🟦️.ts";
import {ownerPoolStagingIoV1,ownerPoolStagingSweepV1} from "../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🧹️staging-sweep/🟦️.ts";
import {casHostAreasV1} from "../../../🗄️cas/📂️areas/🟦️.ts";
import type {ImageReclaimOutcomeV1} from "../🖼️image-slack/🟦️.ts";
import {readReplicaStoreRoleV1,type ReplicaCompactionV1} from "../🗃️replica-store/🟦️.ts";
import {collectCasV1,type CasCollectionV1} from "../../../🗄️cas/🧹️collector/🟦️.ts";
import {casPartitionPolicyForV1,measureCasPartitionV1} from "../../../🗄️cas/🌡️partition/🟦️.ts";
import {CAS_POLICY_V1} from "../../../🗄️cas/🧬️schema/🟦️.ts";
import {casUsageV1} from "../../../🗄️cas/🗃️store/📏️usage/🟦️.ts";
import {LAND_CHECKOUT_PROTOCOL_V1,landCheckoutRecordPathV1,landOverlayBaseLockedV1,landOverlayBaseOrphanedV1} from "../../../🚉️land/🏷️checkout/🟦️.ts";
import {retireCompiledCacheV1} from "../🧺️bounds/📦️compiled-cache/🟦️.ts";
import {cacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {applyBoundV1,boundedBytesV1,DISK_BOUNDS_V1,finishedReadVerdictV1,selectExpiredV1,selectRotatedV1,selectTemporaryV1,sweepLaneCodegenLeftoversV1} from "../🧺️bounds/🟦️.ts";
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

export type RealDiskContextV1=Readonly<{unknown?:typeof import("../../../🧺️fleet-collect/🌳️worktree-cache/🟦️.ts").unknownCacheEntriesV1;workspace:string;home:string;tmp:string;uid:number;environment:Readonly<Record<string,string|undefined>>;now?:()=>number;alive?:(pid:number)=>boolean;dryRun?:boolean;background?:boolean;ledger?:(signal?:AbortSignal,reclaimBytes?:number,areas?:string,dryRun?:boolean)=>Promise<void>;inodeFacts?:(target:InodePressureV1)=>number|null;inodeLedger?:(target:InodePressureV1,signal?:AbortSignal)=>Promise<void>;imageBacked?:boolean;language?:DiskLanguageV1;report?:(line:string)=>void;pressure?:VolumePressureV1;reclaimPressure?:VolumePressureV1&Readonly<{freeBytes:()=>number|undefined}>;free?:()=>number|undefined}>;

/** 💽️ The volume path and required free bytes of a recovery request. */
type VolumePressureV1=Readonly<{path:string;requiredFreeBytes:number}>;

const expand=(template:string,context:RealDiskContextV1):string=>template.replaceAll("{store}",readReplicaStoreRoleV1(context.workspace).storeRoot??"").replaceAll("{workspace}",context.workspace).replaceAll("{home}",context.home).replaceAll("{tmp}",context.tmp.replace(/\/+$/u,"")).replaceAll("{uid}",String(context.uid));
const aliveByDefault=(pid:number):boolean=>processRecordAliveV1(pid);

/** 🗄️ The one collection of the disk recovery on the store at `root`: the whole result, so a caller can say what was kept or that the store was locked. The limit is asked for with the bytes the store holds, else it ignores the free room of the volume and entries a unit cache holds never go, however full the disk is; the lock is waited for, because the slices of a cache host hold it most of the time.
 * @see ../../../🗄️cas/🌡️partition/🟦️.ts `casEffectiveCapBytesV1` */
export async function casRecoveryCollectionV1(root:string,home:string,request:Readonly<{dryRun:boolean;signal?:AbortSignal}>,ports:Readonly<{partition?:typeof measureCasPartitionV1;usage?:typeof casUsageV1;collect?:typeof collectCasV1}>={}):Promise<CasCollectionV1>{
 const partition=(ports.partition??measureCasPartitionV1)(root),held=(await(ports.usage??casUsageV1)(root,request.signal)).bytes;
 return(ports.collect??collectCasV1)({root,policy:casPartitionPolicyForV1(CAS_POLICY_V1,partition,held),role:"recovery",areas:await casHostAreasV1(home),partition,waitMs:CAS_POLICY_V1.lockWaitMs,...request});
}

/** 🪪️ Reads the birth metadata only from a physical run manifest. */
function readPhysicalRunRecordV1(directory:string):ReturnType<typeof readRunRecordV1>{
 try{return lstatSync(join(directory,RUN_RECORD_POLICY_V1.recordFile)).isFile()?readRunRecordV1(directory):null;}catch{return null;}
}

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

/** 🗃️ No writer of the recovery calls this: clearing the replica store is no reaction to a full disk (law `../🗃️replica-store/🧪️tests/🚫️never-by-itself`). Compacts the replica store through the native `repo replica compaction --apply --json` (the binary of `SEMIO_REPO_BINARY`, else `repo` of the path), which reads the compaction settings of the topology itself; the child is killed with the signal, which leaves the store whole (a blob it had set aside is put back by the next run), and exit 0 and 1 both carry the JSON answer (1 is `locked`, `refused` or `aborted`). */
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
    return(await applyBoundV1({directory:root,limit,dryRun,signal,select:entries=>{
     const protectedIds=new Set<string>();
     const records=entries.filter(entry=>entry.directory).map(entry=>{
      signal?.throwIfAborted();
      const directory=join(root,entry.name);
      const record=readPhysicalRunRecordV1(directory);
      if(record===null||record.id!==entry.name||Object.hasOwn(record,"ticket")||typeof record.command!=="string"||!Number.isSafeInteger(record.pid)||record.pid<1||!Number.isSafeInteger(record.startedAtMs)||record.startedAtMs<0)protectedIds.add(entry.name);
      return {...entry,record};
     });
     return selectRunRecordsV1(records,at,bounds.runRecords,birth,bootAtMs,protectedIds);
    }})).freedBytes;
   }};
   case "ticket-output":return{...base,measure:async()=>0,collect:async({signal})=>{
    const{sweepTicketGeneratedV1}=await import("../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🟦️.ts");
    const found=await sweepTicketGeneratedV1(context.workspace,{requested:true,dryRun,language:context.language??"both",...signal===undefined?{}:{signal},...context.report===undefined?{}:{report:context.report}});
    return found.reduce((sum,item)=>item.state==="removed"?sum+item.bytes:sum,0);
   }};
   case "land-overlays":
   case "land-overlays-cas":return{...base,measure:async signal=>(await(await import("../../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts")).remoteCleanSurveyV1(root,signal===undefined?{}:{signal})).bytes,collect:async({signal})=>{
    const {remoteCleanProtectedNameV1,remoteWorkerOverlayNameV1,remoteCleanSurveyV1,remoteCleanRefusalV1,remoteCleanOpenedV1}=await import("../../../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts");
    const {toolOverlayV1}=await import("../../../🚉️land/🎭️stage-run/🧹️retention/🟦️.ts"),opened=remoteCleanOpenedV1(signal);
    const children=await readdir(root,{withFileTypes:true}).catch(()=>[]),names=new Set(children.map(child=>child.name));
    const{stageFolderV1,stageRemoverV1,stageCleanerLockV1,stageTrashV1}=await import("../../../🧹️cache-gc/🪣️stage-sweep/🟦️.ts"),{stageOverlayPartsV1}=await import("../../../🚉️land/🎭️stage-run/🧹️retention/🟦️.ts"),rescueRoot=join(context.home,".l",".r");
    let freed=0;
    for(const child of children){
     signal?.throwIfAborted();
     const name=child.name,base=join(root,name);
     if(name.endsWith(LAND_CHECKOUT_PROTOCOL_V1.recordSuffix)){if(!names.has(name.slice(0,-LAND_CHECKOUT_PROTOCOL_V1.recordSuffix.length))&&!dryRun)await rm(base,{force:true});continue;}
     if(!child.isDirectory()||base===rescueRoot||landOverlayBaseLockedV1(base,alive))continue;
     const release=dryRun?()=>{}:stageCleanerLockV1(base,rescueRoot);
     if(release===undefined)continue;
     try{
     const orphaned=landOverlayBaseOrphanedV1(base,alive),overlays=new Map<string,number>();
     const stem=(entry:string):string|undefined=>{const parts=stageOverlayPartsV1(entry);return parts!==undefined&&stageFolderV1(parts.stem)&&(parts.form===undefined||parts.form===".real")?parts.stem:undefined;};
     const remover=await stageRemoverV1({folder:base,nowMs:now(),stageRoot:join(context.home,".local","share","semio"),rescue:{root:rescueRoot},...signal===undefined?{}:{signal},...context.report===undefined?{}:{write:context.report}});
     if(!dryRun)for(const name of stageTrashV1(base))await remover.trash(name);
     freed+=(await applyBoundV1({
      directory:base,limit,dryRun,signal,
      read:path=>remoteCleanSurveyV1(path,{...signal===undefined?{}:{signal},...orphaned?{}:{recentMs:bounds.landOverlays.maximumAgeMilliseconds}}),
      refuse:async path=>await remoteCleanRefusalV1(path,{opened,...signal===undefined?{}:{signal}})!==undefined,
      candidate:entry=>!remoteCleanProtectedNameV1(entry.name)&&!remoteWorkerOverlayNameV1(entry.name)&&toolOverlayV1(base,entry.name),
      select:entries=>(orphaned?entries.map(entry=>entry.name):selectExpiredV1(entries,now(),bounds.landOverlays)).filter(chosen=>{
       const overlay=stem(chosen);
       if(overlay===undefined)return true;
       if(chosen===overlay||!entries.some(entry=>entry.name===overlay))overlays.set(overlay,entries.filter(entry=>stem(entry.name)===overlay).reduce((sum,entry)=>sum+entry.bytes,0));
       return false;
      }),
     })).freedBytes;
     for(const[overlay,bytes]of overlays){
      if(await remoteCleanRefusalV1(join(base,overlay),{opened,...signal===undefined?{}:{signal}})!==undefined){if(!dryRun)remover.refuse(overlay,"open");continue;}
      if(dryRun||await remover.remove(overlay,orphaned?"checkout gone":"older than the bound"))freed+=bytes;
     }
     freed+=await collectDeadPrivateOverlaysV1(base,{dryRun,...signal===undefined?{}:{signal},size:async path=>(await remoteCleanSurveyV1(path,signal===undefined?{}:{signal})).bytes,refuse:async path=>await remoteCleanRefusalV1(path,{opened,...signal===undefined?{}:{signal}})!==undefined});
     if(orphaned&&!dryRun){
      const removed=await rmdir(base).then(()=>true,error=>{
       if(error?.code==="ENOENT"||error?.code==="ENOTEMPTY"||error?.code==="EEXIST")return false;
       throw error;
      });
      if(removed)await rm(landCheckoutRecordPathV1(base),{force:true});
     }
     }finally{release();}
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
   case "lane-codegen-leftovers":return{...base,collect:async({signal})=>sweepLaneCodegenLeftoversV1({directory:root,limit,dryRun,signal,now:now(),bound:bounds.laneCodegenLeftovers})};
   case "obsolete-code-snapshots":return{...base,collect:async({signal})=>(await applyBoundV1({directory:root,limit,dryRun,signal,select:entries=>selectExpiredV1(entries,now(),bounds.obsoleteCodeSnapshots)})).freedBytes};
   case "typecheck-state":{
    const state=async()=>await import("../🧺️bounds/🔬️typecheck-state/🟦️.ts"),place=async():Promise<string>=>(await state()).typecheckStateRootV1(context.environment,context.home);
    return{...base,describe:async()=>({root:await place()}),measure:async signal=>tree(await place())(signal),collect:async({signal})=>{const{typecheckStateOrphanedV1}=await state(),directory=await place();return(await applyBoundV1({directory,limit,dryRun,signal,candidate:entry=>entry.directory,select:entries=>selectExpiredV1(entries,now(),bounds.typecheckState),refuse:async path=>!typecheckStateOrphanedV1(path,path.slice(directory.length+1))})).freedBytes;}};
   }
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
    return{...base,root:staging??"",measure:async signal=>{let bytes=0;if(!await fleetStoreAnswersV1(context,storeRoot))return 0;if(staging!==undefined)for(const name of await readdir(staging).catch(()=>[] as string[]))bytes+=(await boundedBytesV1(join(staging,name),limit,signal)).bytes;return bytes;},describe:async()=>({root:staging??"",command:row.command.replaceAll("{store}",storeRoot??"")})};
   }
   case "nx-native-data":return{...base,measure:async()=>readNativeShardsV1(context.workspace).reduce((sum,fact)=>sum+planNativeShardReliefV1([fact]).reduce((bytes,item)=>bytes+item.bytes,0),0),collect:async({signal})=>(await relieveNativeShardsV1({facts:readNativeShardsV1(context.workspace),hold:nativeShardHoldV1(context.workspace),language:context.language??"both",dryRun,signal})).freedBytes};
   case "leaked-births":return{...base,measure:async()=>{const{readLeakedBirthCandidatesV1,leakedBirthVerdictV1}=await import("../🥚️leaked-births/🟦️.ts");return readLeakedBirthCandidatesV1(context.workspace).filter(row=>row.shape&&!row.declared&&!row.claimed&&row.entries==="known"&&leakedBirthVerdictV1({shape:true,declared:false,entries:"known",claimed:false,attached:false,device:false,holders:"free",idleMs:row.idleMs}).action==="remove").reduce((sum,row)=>sum+row.bytes,0);},collect:async({signal})=>{
    if(process.platform!=="darwin")return 0;
    const{sweepLeakedBirthsV1,realLeakedBirthPortsV1}=await import("../🥚️leaked-births/🟦️.ts");
    return(await sweepLeakedBirthsV1(context.workspace,realLeakedBirthPortsV1(signal),{dryRun,language:context.language??"both",...context.report===undefined?{}:{report:context.report},...signal===undefined?{}:{signal}})).filter(row=>row.result==="removed").reduce((sum,row)=>sum+row.bytes,0);
   }};
   case "image-compaction":return{...base,measure:async()=>0,collect:async({signal})=>{
    const{compactSparseImagesV1,realImageCompactionPortsV1}=await import("../🗜️image-compaction/🟦️.ts");
    const pressure=context.pressure??context.reclaimPressure;
    return(await compactSparseImagesV1(context.workspace,realImageCompactionPortsV1(signal),{dryRun,language:context.language??"both",...pressure===undefined?{}:{pressure},...context.report===undefined?{}:{report:context.report},...signal===undefined?{}:{signal}})).filter(row=>row.result==="compacted").reduce((sum,row)=>sum+Math.max(0,row.beforeBytes-row.afterBytes),0);
   }};
   case "leaked-images":return{...base,measure:async()=>0,collect:async({signal})=>{if(process.platform==="darwin"&&!dryRun)await sweepWorkspaceSandboxImagesV1(context.workspace,signal);return 0;}};
   case "cas-lru":return{...base,measure:async signal=>(await casUsageV1(root,signal)).bytes,collect:async({signal})=>(await casRecoveryCollectionV1(root,context.home,{dryRun,signal})).freedBytes};
   case "replica-store":{const role=readReplicaStoreRoleV1(context.workspace);return{...base,root:role.storeRoot??"",measure:async signal=>{if(role.kind!=="server"||!await fleetStoreAnswersV1(context,role.storeRoot))return 0;const{storeReportV1,compactionDefaultsV1}=await import("../../../../../🤝️shared-worktree/🗜️compaction/🟦️.ts"),report=await storeReportV1(role.storeRoot!,compactionDefaultsV1,now(),signal,true);return report.reclaimable.bytes+(report.reclaimable.blobs?.bytes??0);},describe:async()=>({root:role.storeRoot??"",command:role.kind==="worker"?"on "+role.groupId+"-server: "+row.command:row.command})};}
   case "bun-cache":return{...base,collect:async({signal})=>{
    signal?.throwIfAborted();
    if(dryRun||!lstatSync(root,{throwIfNoEntry:false})?.isDirectory())return 0;
    await runLedgerCollectorV1(context.workspace,context.environment,signal,undefined,"dependencies",{...collectorMarks,[DISK_RECOVERY_POLICY_V1.environmentBunCache]:"1"});
    return 0;
   }};
   case "worktree-cache-sweep":return{...base,collect:async({signal})=>{
    if(dryRun)return 0;
    const {emergencyPortsV1}=await import("../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs"),{meshCollectLedgerV1,meshDirectoryV1,meshPolicyV1}=await import("../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs"),policy=meshPolicyV1.disk;
    const free=context.free??context.reclaimPressure?.freeBytes??(()=>freeSpaceSyncV1(context.workspace)?.availableBytes),measure=()=>free()??null,environment=context.environment as Record<string,string|undefined>;
    const reach=emergencyPortsV1(policy.emergency,measure,environment),mounts=():readonly{path:string}[]=>(reach.mounts()??[]) as readonly{path:string}[],ports={free:measure,mounted:(path:string)=>mounts().some(mount=>mount.path===path),nested:(path:string)=>mounts().map(mount=>mount.path).filter((mount:string)=>mount.startsWith(path+"/")).sort((first:string,second:string)=>second.length-first.length),emergency:reach},cancelled=()=>signal?.aborted===true,now=Date.now(),deadline=now+DISK_RECOVERY_POLICY_V1.collectorBudgetMilliseconds,directory=meshDirectoryV1(environment);
    const before=measure()??0;meshCollectLedgerV1(directory,context.workspace,now,deadline,ports,cancelled,true);
    const freed=Math.max(0,(measure()??before)-before),cancel=signal??new AbortController().signal;
    try{const{nameUnknownCacheEntriesV1}=await import("../../../🧺️fleet-collect/🌳️worktree-cache/🟦️.ts");await nameUnknownCacheEntriesV1(context.workspace,policy.cacheLedger,cancel,now,deadline,line=>context.report?.(line),context.unknown);}
    catch(error){cancel.throwIfAborted();context.report?.(`unknown-folder: ${String((error as Error)?.message??error).slice(0,200)}`);}
    return freed;
   }};
   case "retired-overlay-volume":return{...base,collect:async()=>{
    if(process.platform!=="darwin")return 0;
    const {emergencyPortsV1}=await import("../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs"),{reclaimOverlayVolumeV1,reclaimPortsV1}=await import("../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧽️reclaim/🟨️.mjs"),{meshPolicyV1}=await import("../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs"),policy=meshPolicyV1.disk.emergency;
    return reclaimOverlayVolumeV1({policy,home:context.home,platform:process.platform,dryRun,deadline:Date.now()+policy.reclaimMilliseconds,cancelled:()=>false},reclaimPortsV1(emergencyPortsV1(policy,()=>freeSpaceSyncV1(context.workspace)?.availableBytes??null,context.environment),policy)).bytes;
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
    const base=await directory(),constrained=snapshotBackingKindV1(base,pressure.path);
    await snapshotPruneBackingV1(base,pressure.path,now(),{targetAvailableBytes,quietMs,availableBytes},{signal});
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

/** 🌊️ Relieves the partition holding the cache using the ordinary floor collectors. */
export async function relieveMachineVolumeV1(context:RealDiskContextV1,request:Readonly<{root:string;targetFreeBytes:number;signal?:AbortSignal}>):Promise<void>{
 const facts=()=>{const partition=measureCasPartitionV1(request.root);return partition===undefined?undefined:{partition:partition.partition,totalBytes:partition.totalBytes,freeBytes:partition.freeBytes};};
 await relieveVolumeFloorV1({facts,targetFreeBytes:request.targetFreeBytes,language:context.language??"both",writers:realDiskWritersV1(context),...context.report===undefined?{}:{report:context.report},...request.signal===undefined?{}:{signal:request.signal}});
}

/** 🧺️ Applies the in-process bounds of the machine (waves, footprint logs, read verdicts, staging and temporary directories, the files the replica overwrote) as `repo cache gc` does after the ledger: each bound answers the bytes it freed, or would free in a dry run, and the line that says so in the language asked for. */
export async function collectMachineBoundsV1(context:RealDiskContextV1,language:"en"|"de",signal?:AbortSignal,progress?:(stage:string)=>Promise<void>):Promise<Readonly<{lines:readonly string[];freed:Readonly<Record<string,number>>}>>{
 const lines:string[]=[],freed:Record<string,number>={};
 for(const writer of realDiskWritersV1(context).filter(item=>(item.row.relief==="host"||item.row.collector==="native-shards")&&["age-prune","log-rotate","staging-sweep","native-shards","retired-volume"].includes(item.row.collector)&&item.collect!==undefined).sort((first,second)=>first.row.priority-second.row.priority)){
  signal?.throwIfAborted();await progress?.("bound-"+writer.row.id);
  const bytes=await writer.collect!({needBytes:0,signal}).catch(()=>0);
  freed[writer.row.id]=bytes;lines.push(handleTextV1(DISK_RECOVERY_TEXTS_V1,context.dryRun===true?"bounds.dry":"bounds.freed",language,{id:writer.row.id,freed:formatDiskBytesV1(bytes)}));
 }
 return{lines,freed};
}
