import {existsSync,lstatSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {NATIVE_IMAGE_ROTATION_V1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔄️rotation/🟦️.ts";
import {tmpdir} from "node:os";
import {resolve} from "node:path";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {INODE_PRESSURE_V1,parseInodePressureV1} from "../🔢️inode-pressure/🟦️.ts";
import {readFile,stat} from "node:fs/promises";
import {repositoryCacheBudgetV1,RepositoryCacheImageAbsentErrorV1,type RepositoryCachePartitionIdV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import budgetPolicy from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import {join} from "node:path";
import {CACHE_GC_LIMITS_V1} from "../🧬️schema/🟦️.ts";
import {runCacheWithinV1} from "../🏃️runner/⏱️within/🟦️.ts";
import {cacheSizeChargeV1,CACHE_RUNTIME_V1,cacheAreaDirectoryV1,cacheLedgerV1,cacheRootDirectoryV1,cacheTextV1,formatCacheBytesV1,formatCacheReportV1,type CacheLanguageV1,type CacheLedgerV1,type CachePartitionBudgetsV1,type CacheSizeRecordV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import type {MemberScanControlV1,MemberVerifyReportV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts";
import {formatMachinePlanV1,machineHostReserveV1,machinePolicyV1,parseMachineBytesV1,planMachineBudgetV1,resolveMachineTotalV1,type MachinePolicyV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts";
import {dedupeTreeV1} from "../👯️dedupe/🟦️.ts";
import {collectMachineBoundsV1} from "../../🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts";
import {cacheRunnerPortsV1,collectCacheV1,createCacheImagesV1,loadCacheSizesV1,machineHostFreeBytesV1,machineHostTotalBytesV1,machineUsesV1,removeCacheTreeV1,reportCacheLedgerV1,type CacheRunnerPortsV1} from "../🏃️runner/🟦️.ts";
import type {CargoGcControlV1} from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/📏️tree/🟦️.ts";
import type {MachinePlanV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {CATALOG_LANGUAGES_V1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {writeResultLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {createNativeImageSharedReaderV1,withNativeImageSharedReadV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤲️shared-read/🟦️.ts";
import {nativeFreeSpaceSyncV1,nativeImageRootV1,nativeStorageBackendOfDirectoryV1,requireNativeImagePublicationSettledV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** ⏱️ One bounded collection (`--within=<seconds>`): the areas best first, each its own collection with its own time share and signal, so what an area frees is gone before the next one starts and the run ends once the reclaim target is met or the time is spent; what is left waits for the next run. The merged result reads like the one of an unbounded collection.
 * @see ../🏃️runner/⏱️within/🟦️.ts */
async function collectCacheWithinV1(withinMilliseconds:number,...[workspace,ledger,request,ports,output,partitions]:Parameters<typeof collectCacheV1>):Promise<Awaited<ReturnType<typeof collectCacheV1>>>{
 const stages=[...ledger.areas.filter(area=>request.except?.has(area.id)!==true&&(area.collect!==undefined||area.managed!==undefined&&area.kind!=="partition"&&area.kind!=="control")).map(area=>({id:area.id,managed:area.managed!==undefined})),{id:"retired",managed:true},{id:"undeclared",managed:true}];
 const merged={plans:[] as Awaited<ReturnType<typeof collectCacheV1>>["plans"][number][],removed:[] as Awaited<ReturnType<typeof collectCacheV1>>["removed"][number][],kept:0,failed:[] as Awaited<ReturnType<typeof collectCacheV1>>["failed"][number][],freedBytes:0,delegated:[] as Awaited<ReturnType<typeof collectCacheV1>>["delegated"][number][],machine:null as Awaited<ReturnType<typeof collectCacheV1>>["machine"],fleetStatePartial:false,sizeUpdates:{} as Record<string,never>,seconds:{} as Record<string,number>};
 const hostFree=():number=>machineHostFreeBytesV1(workspace)??0,start=hostFree(),target=request.reclaimBytes??Number.POSITIVE_INFINITY;
 const outcomes=await runCacheWithinV1({stages,withinMilliseconds,targetBytes:target,now:Date.now,freed:()=>Math.max(merged.freedBytes,hostFree()-start),signal:ports.signal,
  run:async(id,signal)=>{
   const managed=stages.find(stage=>stage.id===id)!.managed,result=await collectCacheV1(workspace,ledger,{...request,only:new Set([id]),...managed?{machine:undefined}:{}} as typeof request,{...ports,signal:AbortSignal.any([ports.signal,signal])},output,partitions);
   merged.plans.push(...result.plans);merged.removed.push(...result.removed);merged.kept+=result.kept;merged.failed.push(...result.failed);merged.freedBytes+=result.freedBytes;merged.delegated.push(...result.delegated);merged.machine=result.machine??merged.machine;merged.fleetStatePartial||=result.fleetStatePartial;Object.assign(merged.sizeUpdates,result.sizeUpdates);Object.assign(merged.seconds,result.seconds);
  }});
 for(const row of outcomes)output.write(cacheTextV1(output.language,"gc.within."+row.outcome,{id:row.id,seconds:(row.milliseconds/1000).toFixed(1),freed:formatCacheBytesV1(row.freedBytes)}));
 return Object.freeze({dryRun:request.dryRun,...merged});
}

/** 📝️ The closed arguments of `repo cache status|gc|verify`. */
export type CacheArgumentsV1=Readonly<{operation:"status"|"gc"|"verify"|"dedupe";json:boolean;deep:boolean;remote:boolean;repair:boolean;dryRun:boolean;only:ReadonlySet<string>|undefined;except:ReadonlySet<string>|undefined;within?:number|undefined;language:string|undefined;budget:string|undefined;resource:"bytes"|"inodes";reclaimBytes?:number|undefined;reclaimFiles?:number|undefined}>;
const both=(key:string,variables:Readonly<Record<string,string|number>>={}):string=>cacheTextV1("en",key,variables)+"\n"+cacheTextV1("de",key,variables);
const valued=Object.freeze(["--area","--except","--within","--language","--budget","--reclaim","--resource"]),plain=Object.freeze(["--json","--dry-run","--deep","--remote","--repair"]);

/** 🧷️ Reads `status|gc|verify` with its options; every unknown or repeated option is refused in both languages. */
export function cacheArgumentsV1(args:readonly string[],ledger:CacheLedgerV1=cacheLedgerV1(),declared:MachinePolicyV1=machinePolicyV1()):CacheArgumentsV1{
 const operation=args[0];if(operation!=="status"&&operation!=="gc"&&operation!=="verify"&&operation!=="dedupe")throw Error(both("error.syntax"));
 const seen=new Set<string>(),values:Record<string,string>={};let json=false,dryRun=false,deep=false,remote=false,repair=false;
 for(let index=1;index<args.length;index++){
  const argument=args[index]!,cut=argument.indexOf("="),name=cut<0?argument:argument.slice(0,cut);
  if(seen.has(name))throw Error(both("error.repeated",{option:name}));
  seen.add(name);
  if(valued.includes(name)&&!(operation==="verify"&&(name==="--area"||name==="--budget"))&&!(operation==="dedupe"&&name==="--budget")&&!((name==="--except"||name==="--within")&&operation!=="gc")&&!((name==="--reclaim"||name==="--resource")&&operation!=="gc")){const value=cut<0?args[++index]:argument.slice(cut+1);if(!value||value.startsWith("--"))throw Error(both("error.value",{option:name}));values[name]=value;}
  else if(plain.includes(name)&&cut<0&&(name!=="--dry-run"||operation==="gc"||operation==="dedupe")&&(name!=="--deep"||operation!=="gc"&&operation!=="dedupe")&&((name!=="--remote"&&name!=="--repair")||operation==="verify")){if(name==="--json")json=true;else if(name==="--deep")deep=true;else if(name==="--remote")remote=true;else if(name==="--repair")repair=true;else dryRun=true;}
  else throw Error(both("error.option",{option:argument}));
 }
 if(operation==="verify"&&!deep&&!remote)throw Error(both("error.verify"));
 if(repair&&!remote)throw Error(both("error.option",{option:"--repair"}));
 const ids=new Set(operation==="dedupe"?declared.dedupe.map(target=>target.id):[...ledger.areas.map(area=>area.id),"retired","undeclared"]),only=values["--area"]?new Set(values["--area"].split(",")):undefined;
 const except=values["--except"]?new Set(values["--except"].split(",")):undefined;if(except&&only)throw Error(both("error.option",{option:"--except"}));
 for(const id of [...only??[],...except??[]]){if(!id)throw Error(both("error.areaEmpty"));if(!ids.has(id))throw Error(both("error.area",{id}));}
 if(values["--within"]!==undefined&&(!/^[1-9][0-9]{0,6}$/u.test(values["--within"])||only))throw Error(both("error.option",{option:"--within="+values["--within"]}));
 const resource=values["--resource"]??"bytes";
 if(resource!=="bytes"&&resource!=="inodes")throw Error(both("error.option",{option:"--resource="+resource}));
 if(resource==="inodes"&&values["--reclaim"]!==undefined&&!/^[1-9][0-9]{0,15}$/u.test(values["--reclaim"]))throw Error(both("error.option",{option:"--reclaim="+values["--reclaim"]}));
 return Object.freeze({operation,json,deep,remote,repair,dryRun,only,except,...values["--within"]===undefined?{}:{within:Number(values["--within"])*1000},language:values["--language"],budget:values["--budget"],resource,...values["--reclaim"]===undefined?{}:resource==="inodes"?{reclaimFiles:Number(values["--reclaim"])}:{reclaimBytes:parseMachineBytesV1(values["--reclaim"])}});
}

/** 🎛️ What the command needs besides the runner ports: the workspace, the environment, the output and the ledger. */
export type CacheCommandContextV1=Readonly<{workspace:string;environment:Readonly<Record<string,string|undefined>>;write(line:string):void;ledger?:CacheLedgerV1;partitions?:CachePartitionBudgetsV1;verify?(control:MemberScanControlV1):Promise<MemberVerifyReportV1>;verifyRemote?(control:Readonly<{repair:boolean;signal:AbortSignal;progress(stage:string):unknown}>):Promise<Readonly<{report:Readonly<{cancelled:boolean;partial:number;dangling:number}>;text(language:"en"|"de"):readonly string[]}>>;machinePolicy?:MachinePolicyV1;freeBytes?(path:string):number|undefined;clone?(source:string,destination:string):Promise<boolean>;leaseDirectory?:string}>;

/** 💰️ Resolves the disk budget of this machine from `--budget`, the environment and the machine file inside the repository cache root, in that order, falling back to the declared default. */
async function machineTotalV1(context:CacheCommandContextV1,parsed:CacheArgumentsV1,ledger:CacheLedgerV1){
 const fileText=await readFile(join(cacheRootDirectoryV1(context.workspace,ledger,"repository"),machinePolicyV1().file),"utf8").catch(()=>undefined);
 return resolveMachineTotalV1({...parsed.budget!==undefined?{argument:parsed.budget}:{},environment:context.environment,...fileText!==undefined?{fileText}:{}});
}

/** 👯️ Looks for identical large files in every declared place of the machine budget and, unless only planning, replaces each duplicate by a copy-on-write clone of one canonical file; a place whose image is not mounted is skipped. */
async function runDedupeV1(context:CacheCommandContextV1,parsed:CacheArgumentsV1,language:CacheLanguageV1,ports:CacheRunnerPortsV1):Promise<number>{
 const declared=context.machinePolicy??machinePolicyV1(),budgets:CachePartitionBudgetsV1=context.partitions??budgetPolicy.partitions,rows:Record<string,unknown>[]=[];let replaced=0,freed=0,skipped=0,failed=0,gained=0,unmeasured=0;
 const free=context.freeBytes??((path:string):number|undefined=>nativeFreeSpaceSyncV1(path)?.availableBytes);
 for(const target of declared.dedupe){
  if(parsed.only&&!parsed.only.has(target.id))continue;
  const partition=budgets[target.partition],base=partition?join(context.workspace,partition.directory,"m",...(target.directory?.split("/")??[])):undefined;
  if(partition===undefined||base===undefined){if(!parsed.json)context.write(cacheTextV1(language,"dedupe.absent",{id:target.id,directory:target.directory??target.partition}));continue;}
  if(context.leaseDirectory===undefined)throw Error(cacheTextV1(language,"dedupe.leaseRequired"));
  const reader=createNativeImageSharedReaderV1({leaseDirectory:context.leaseDirectory,imageDirectory:join(context.workspace,partition.directory),signal:ports.signal,timeoutMs:CACHE_GC_LIMITS_V1.imageReadLeaseWaitMilliseconds});
  try{
   await ports.progress("dedupe:lease "+target.id);
   const present=await reader.run(()=>stat(base).then(row=>row.isDirectory(),()=>false));
   if(!present){if(!parsed.json)context.write(cacheTextV1(language,"dedupe.absent",{id:target.id,directory:target.directory??target.partition}));continue;}
   if(!parsed.json)context.write(cacheTextV1(language,"dedupe.target",{id:target.id,directory:base}));
   await ports.progress("dedupe:"+target.id);const before=parsed.dryRun?undefined:free(base);
   let outcome:Awaited<ReturnType<typeof dedupeTreeV1>>;
   try{outcome=await dedupeTreeV1({base,reader,minimumBytes:target.minimumBytes,quietMs:target.quietMs,maximumFiles:target.maximumFiles,dryRun:parsed.dryRun,language,write:parsed.json?()=>{}:context.write},ports,context.clone);}
   catch(error){
    if(ports.signal.aborted)throw error;
    const reason=String((error as Error).message??error);failed++;
    if(!parsed.json)context.write(cacheTextV1(language,"dedupe.failedTarget",{id:target.id,reason}));
    rows.push({id:target.id,directory:base,groups:0,files:0,clones:false,plannedReplacements:0,reclaimableBytes:0,replaced:0,freedBytes:0,volumeGainBytes:null,skipped:0,failed:[reason],partial:false});continue;
   }
   if(outcome.partial&&!parsed.json)context.write(cacheTextV1(language,"dedupe.partial",{id:target.id,count:target.maximumFiles}));
   const after=parsed.dryRun?undefined:free(base),gain=before!==undefined&&after!==undefined?Math.max(0,after-before):null;
   if(gain!==null)gained+=gain;else if(!parsed.dryRun&&outcome.clones){unmeasured++;if(!parsed.json)context.write(cacheTextV1(language,"dedupe.freeUnknown",{directory:base}));}
   replaced+=outcome.replaced;freed+=outcome.freedBytes;skipped+=outcome.skipped;failed+=outcome.failed.length;
   for(const message of outcome.failed)if(!parsed.json)context.write(target.id+": "+message);
   rows.push({id:target.id,directory:base,groups:outcome.plan.groups,files:outcome.plan.files,clones:outcome.clones,plannedReplacements:outcome.plan.replacements.length,reclaimableBytes:outcome.plan.reclaimableBytes,replaced:outcome.replaced,freedBytes:outcome.freedBytes,volumeGainBytes:parsed.dryRun?0:gain,skipped:outcome.skipped,failed:outcome.failed,partial:outcome.partial});
  }finally{await reader.close();}
 }
 const planned=rows.reduce((sum,row)=>sum+(row.plannedReplacements as number),0),reclaimable=rows.reduce((sum,row)=>sum+(row.reclaimableBytes as number),0);
 if(parsed.json)context.write(JSON.stringify({version:1,dryRun:parsed.dryRun,targets:rows},null,2));
 else context.write(parsed.dryRun?cacheTextV1(language,"dedupe.summary.plan",{replaced:planned,freed:formatCacheBytesV1(reclaimable)}):cacheTextV1(language,unmeasured>0?"dedupe.summary.unmeasured":"dedupe.summary",{replaced,gained:formatCacheBytesV1(gained),freed:formatCacheBytesV1(freed),skipped,failed}));
 return failed?1:0;
}

/** 👯️ Whether a collection must also deduplicate: some store with a declared dedupe place is over its quota, so identical large files there are turned into clones of one canonical file and the freed blocks can go back to the host with the image reclaim. */
export function cacheDedupePressedV1(machine:MachinePlanV1|null,declared:MachinePolicyV1):boolean{
 return machine!==null&&machine.stores.some(plan=>plan.excessBytes>0&&declared.dedupe.some(target=>declared.stores.find(store=>store.id===plan.id)?.partition===target.partition));
}

/** 🎯️ Whether a collection is a targeted recovery that must free what it was asked for now (`--reclaim`): it then skips the adoption and the automatic dedupe, which spend time and I/O before any byte is freed. */
function cacheTargetedRecoveryV1(parsed:Pick<CacheArgumentsV1,"reclaimBytes"|"reclaimFiles">):boolean{return parsed.reclaimBytes!==undefined||parsed.reclaimFiles!==undefined;}

/** 🧲️ Runs the adoption of the shared store and then its collection: a targeted recovery skips the adoption (`adoption` is `null`), and a cancellation stops before the next phase.
 * @see ./🧪️tests/pressure-adoption.test.ts */
export async function runCasCollectionPhasesV1<A,C>(parsed:Pick<CacheArgumentsV1,"reclaimBytes"|"reclaimFiles">,signal:AbortSignal,adopt:()=>Promise<A>,collect:()=>Promise<C>):Promise<Readonly<{adoption:A|null;collection:C}>>{
 const adoption=cacheTargetedRecoveryV1(parsed)?null:await adopt();
 signal.throwIfAborted();
 return{adoption,collection:await collect()};
}

/** 👯️ Runs the automatic dedupe of a collection unless the collection is a targeted recovery, and answers its exit code (0 when it was skipped).
 * @see ./🧪️tests/pressure-adoption.test.ts */
export async function runCacheDedupePhaseV1(parsed:Pick<CacheArgumentsV1,"reclaimBytes"|"reclaimFiles">,dedupe:()=>Promise<number>):Promise<number>{
 return cacheTargetedRecoveryV1(parsed)?0:dedupe();
}

/** 🚀️ Runs `repo cache status|gc|verify|dedupe`: status reads the ledger without any lease and without walking a tree (statfs of the partitions plus the size ledger; `--deep` walks everything with progress and cancellation and records the sizes); gc collects retired roots, undeclared entries and over-budget areas under the lease-aware runner; `verify --deep` reads every indexed optional graph leaf and every content-addressed closure inventory again and reports what disagrees with its recorded hash or name, with progress and cancellation. Returns the process exit code. */
export async function runCacheLedgerCommandV1(args:readonly string[],context:CacheCommandContextV1,ports:CacheRunnerPortsV1):Promise<number>{
 if(args[0]==="cas"){
  const {runCasCommandV1}=await import("../../🗄️cas/⌨️command/🟦️.ts"),command=args.slice(1);
  if(command[0]==="status"&&!command.some(flag=>flag.startsWith("--language=")))command.push("--language="+resolveLanguageV1(CATALOG_LANGUAGES_V1,args,context.environment).language);
  return runCasCommandV1(command,context,ports);
 }
 if(args[0]==="disk"){
  const {runDiskDiagnosticV1}=await import("../../🌡️host-capacity/🧹️disk-recovery/🩺️diagnostic/🟦️.ts");
  return runDiskDiagnosticV1(args.slice(1),{workspace:context.workspace,environment:context.environment,language:resolveLanguageV1(CATALOG_LANGUAGES_V1,args,context.environment).language,write:context.write},ports);
 }
 const ledger=context.ledger??cacheLedgerV1(),parsed=cacheArgumentsV1(args,ledger,context.machinePolicy),language:CacheLanguageV1=resolveLanguageV1(CATALOG_LANGUAGES_V1,args,context.environment).language;
 try{
  if(parsed.operation==="status"){
   const report=await reportCacheLedgerV1(context.workspace,ledger,ports,context.partitions,parsed.only,{deep:parsed.deep}),total=await machineTotalV1(context,parsed,ledger),machine=planMachineBudgetV1({totalBytes:total.bytes,hostFreeBytes:machineHostFreeBytesV1(context.workspace),hostTotalBytes:machineHostTotalBytesV1(context.workspace),uses:machineUsesV1(report)});
   if(parsed.json)context.write(JSON.stringify({...report,machine:{...machine,source:total.source}},null,2));else{for(const line of formatCacheReportV1(language,report,ledger))context.write(line);context.write("");for(const line of formatMachinePlanV1(language,machine,total.source))context.write(line);}
   return 0;
  }
  if(parsed.operation==="verify"&&parsed.remote){
   if(!context.verifyRemote){context.write(cacheTextV1(language,"verify.unavailable"));return 1;}
   const outcome=await context.verifyRemote({repair:parsed.repair,signal:ports.signal,progress:stage=>ports.progress(stage)});
   if(parsed.json)context.write(JSON.stringify(outcome.report,null,2));else for(const line of outcome.text(language))context.write(line);
   return outcome.report.cancelled?130:!parsed.repair&&outcome.report.partial+outcome.report.dangling>0?1:0;
  }
  if(parsed.operation==="verify"){
   if(!context.verify){context.write(cacheTextV1(language,"verify.unavailable"));return 1;}
   let announced=false;
   const report=await context.verify({cancelled:()=>ports.signal.aborted,progress:(label,done,total)=>{if(!announced&&!parsed.json){announced=true;context.write(cacheTextV1(language,"verify.start",{groups:total}));}return ports.progress(cacheTextV1(language,"verify.group",{id:label,done,total}));}});
   if(report.cancelled){context.write(cacheTextV1(language,"error.cancelled"));return 130;}
   if(parsed.json)context.write(JSON.stringify({version:1,...report},null,2));
   else{for(const path of report.mismatched)context.write(cacheTextV1(language,"verify.mismatch",{path}));for(const path of report.closureMismatched)context.write(cacheTextV1(language,"verify.closureMismatch",{path}));context.write(cacheTextV1(language,"verify.summary",{verified:report.verified,bytes:formatCacheBytesV1(report.bytes),groups:report.groups,closures:report.closures,mismatches:report.mismatches,inventorymismatches:report.closureMismatches,stale:report.stale,unindexed:report.unindexed,vanished:report.vanished}));}
   return report.mismatches||report.closureMismatches?1:0;
  }
  if(parsed.operation==="dedupe")return runDedupeV1(context,parsed,language,ports);
  const pressureText=context.environment[INODE_PRESSURE_V1.environment],inodePressure=pressureText===undefined?undefined:parseInodePressureV1(pressureText,[machinePathV1(context.workspace,".cache"),tmpdir()].map(path=>resolve(path)));
  if(inodePressure!==undefined&&(context.environment[INODE_PRESSURE_V1.developmentEnvironment]!=="1"||parsed.dryRun||parsed.only?.size!==1||!parsed.only.has(INODE_PRESSURE_V1.owner)||parsed.reclaimBytes!==undefined))throw refuseBuildV1("invalid","cache-gc.invalid-inode-pressure-scope");
  const total=inodePressure===undefined?await machineTotalV1(context,parsed,ledger):undefined,result=await(parsed.within===undefined?collectCacheV1:(...input:Parameters<typeof collectCacheV1>)=>collectCacheWithinV1(parsed.within!,...input))(context.workspace,ledger,{dryRun:parsed.dryRun,only:parsed.only,...parsed.except===undefined?{}:{except:parsed.except},...parsed.reclaimBytes===undefined?{}:{reclaimBytes:parsed.reclaimBytes},...parsed.reclaimFiles===undefined?{}:{reclaimFiles:parsed.reclaimFiles},...inodePressure===undefined?{}:{inodePressure},...total===undefined?{}:{machine:{totalBytes:total.bytes,source:total.source}}},ports,{language,write:parsed.json?()=>{}:context.write},context.partitions);
  const pruned=parsed.resource==="inodes"&&!parsed.dryRun&&parsed.reclaimFiles!==undefined&&(parsed.only===undefined||parsed.only.has("source-snapshots"))?await pruneSnapshotLanesForInodesV1(context,ledger,parsed.reclaimFiles,ports.signal):[];
  if(pruned.length>0&&!parsed.json)context.write(cacheTextV1(language,"gc.lanesRetired",{lanes:pruned.join(", ")}));
  const dedupeCode=parsed.only===undefined&&context.leaseDirectory!==undefined&&cacheDedupePressedV1(result.machine,context.machinePolicy??machinePolicyV1())?await runCacheDedupePhaseV1(parsed,()=>runDedupeV1(parsed.json?{...context,write:()=>{}}:context,parsed,language,ports)):0;
  const host=parsed.only===undefined&&parsed.within===undefined?await collectHostStoreV1(context,ledger,language,parsed,ports,result.sizeUpdates):undefined,bounds=parsed.only===undefined&&parsed.within===undefined?await collectMachineBoundsOfCommandV1(context,language,parsed,ports):undefined;
  if(parsed.json)context.write(JSON.stringify({version:1,dryRun:result.dryRun,freedBytes:result.freedBytes,kept:result.kept,removed:result.removed,failed:result.failed,delegated:result.delegated,machine:result.machine,...result.fleetStatePartial?{fleetStatePartial:true}:{},plans:result.plans,hostStore:host,machineBounds:bounds?.freed},null,2));
  else{for(const failure of result.failed)context.write(failure.target+"/"+failure.name+": "+failure.message);if(host)context.write(host.line);for(const line of bounds?.lines??[])context.write(line);}
  return result.failed.length||dedupeCode?1:0;
 }catch(error){
  if(ports.signal.aborted){context.write(cacheTextV1(language,"error.cancelled"));return 130;}
  throw error;
 }
}

/** 📇️ `--resource=inodes`: retires idle source snapshot lanes, oldest first and never a held one, until the volume of the snapshot folder has `reclaimFiles` more free inodes than at the start (or no idle lane is left). */
async function pruneSnapshotLanesForInodesV1(context:CacheCommandContextV1,ledger:CacheLedgerV1,reclaimFiles:number,signal:AbortSignal):Promise<readonly string[]>{
 const quietMs=ledger.areas.find(area=>area.id==="source-snapshots")?.collect?.quietMs;
 if(quietMs===undefined)return [];
 const{snapshotBaseV1,snapshotPruneInodesV1}=await import("../../📸️snapshot/🪨️lane-store/🟦️.ts"),{readFreeSpaceV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/🟦️.ts");
 const base=await snapshotBaseV1(context.environment.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT??context.workspace,context.environment),free=()=>{const facts=readFreeSpaceV1(base,{nearest:true});return facts.known?facts.freeInodes:null;},start=free();
 return start===null?[]:snapshotPruneInodesV1(base,Date.now(),{targetFreeInodes:start+reclaimFiles,quietMs,freeInodes:free},{signal});
}

/** 🗄️ Applies host-wide collection after workspace owners finish. The shared store and graph memos age out and are cut oldest-first; workspace source inventories and fixed images count toward the host cap. */
async function collectHostStoreV1(context:CacheCommandContextV1,ledger:CacheLedgerV1,language:CacheLanguageV1,parsed:CacheArgumentsV1,ports:CacheRunnerPortsV1,sizeUpdates:Readonly<Record<string,CacheSizeRecordV1|null>>):Promise<{line:string;result:unknown}|undefined>{
 const{collectCasV1,formatCasCollectionV1}=await import("../../🗄️cas/🧹️collector/🟦️.ts"),{adoptCasV1,casPlacesOfWorkspaceV1}=await import("../../🗄️cas/🧲️adopt/🟦️.ts"),{casHomeOfV1,casJudgementV1,formatCasAdoptionV1}=await import("../../🗄️cas/⌨️command/🟦️.ts"),{casAreasOfWorkspaceV1}=await import("../../🗄️cas/📂️areas/🟦️.ts"),{measureCasPartitionV1}=await import("../../🗄️cas/🌡️partition/🟦️.ts"),{casRootV1}=await import("../../🗄️cas/🗃️store/🟦️.ts"),home=casHomeOfV1(context.environment);
 if(home===undefined)return undefined;
 const sizes=await loadCacheSizesV1(context.workspace,ledger),records={...sizes.records};
 for(const [id,record] of Object.entries(sizeUpdates)){if(record===null)delete records[id];else records[id]=record;}
 const external=cacheSizeChargeV1(ledger,{...sizes,records});
 const root=casRootV1(context.environment,process.platform,home),phases=await runCasCollectionPhasesV1(parsed,ports.signal,()=>adoptCasV1({root,places:casPlacesOfWorkspaceV1(context.workspace),signal:ports.signal,dryRun:parsed.dryRun,progress:event=>ports.progress("cas-adopt-"+event.entries+"-files-"+Math.round(event.savedBytes/1048576)+"-MiB-shared")}),async()=>{const partition=measureCasPartitionV1(root),{policy}=await casJudgementV1(root,partition);return{policy,result:await collectCasV1({root,policy,areas:await casAreasOfWorkspaceV1(context.workspace,home),externalBytes:external,partition,signal:ports.signal,dryRun:parsed.dryRun})};});
 return{line:(phases.adoption===null?"":formatCasAdoptionV1(phases.adoption,language)+"\n")+formatCasCollectionV1(phases.collection.result,phases.collection.policy,language),result:{adoption:phases.adoption,collection:phases.collection.result}};
}

/** 🧺️ Applies the in-process bounds of the machine after the host store: the owner-pool waves, the footprint logs, the read verdicts, the staging and temporary directories of gone owners and the files the replica overwrote, each by its declared age and count; a dry run only reports what would go. A bound that fails is skipped, never the command. @see ../../🌡️host-capacity/🧹️disk-recovery/🧺️bounds/🟦️.ts */
async function collectMachineBoundsOfCommandV1(context:CacheCommandContextV1,language:CacheLanguageV1,parsed:CacheArgumentsV1,ports:CacheRunnerPortsV1):Promise<{lines:readonly string[];freed:Readonly<Record<string,number>>}|undefined>{
 const{homedir,tmpdir}=await import("node:os");
 try{return await collectMachineBoundsV1({workspace:context.workspace,home:context.environment.HOME??(context.environment===process.env?homedir():context.workspace),tmp:context.environment.TMPDIR??(context.environment===process.env?tmpdir():machinePathV1(context.workspace,".cache","scratch")),uid:process.getuid?.()??0,environment:context.environment,dryRun:parsed.dryRun},language,ports.signal,stage=>ports.progress(stage));}
 catch(error){if(ports.signal.aborted)throw error;return undefined;}
}

/** 🚰️ Binds the graph reclaim to the real retained graph partition, its free space and the two shared scoped recoveries. */
async function graphReclaim(root:string,dryRun:boolean,language:CacheLanguageV1,phaseControl:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts").ResourceLeaseControl,leases:typeof import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts"),opening:typeof import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"),partitions:typeof import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts"),headroom:typeof import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧹️headroom/🟦️.ts")):Promise<string>{
 const{reclaimGraphOptionalV1,graphProducerPublicationsV1,graphStaleBuildJournalsV1}=await import("../🚰️reclaim/🟦️.ts"),{nativeImageSpaceV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts"),directory=opening.repositoryLeaseDirectoryV1(root);
 type Image=Awaited<ReturnType<typeof partitions.openRepositoryCachePartitionV1>>;
 const exclusive=async(resource:string)=>{try{return await leases.acquireResourceLease({directory,resource,mode:"exclusive",signal:phaseControl.signal,control:phaseControl,timeoutMs:0});}catch(error){if(/timed out/iu.test(String((error as Error).message)))return undefined;throw error;}};
 return reclaimGraphOptionalV1(root,cacheLedgerV1(),dryRun,language,{
  exclusive,
  exists:()=>{const graph=repositoryCacheBudgetV1(root).partitions.graph.directory;return existsSync(join(graph,nativeStorageBackendOfDirectoryV1(graph).backingFilename));},open:()=>partitions.openRepositoryCachePartitionV1(root,"graph",phaseControl,"existing"),
  supersede:async(image,dryRun)=>{const scan=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),{buildGraphWriterResourceV1}=await import("../../📥️inputs/💾️storage/🔒️writer/🟨️.mjs");return scan.supersedeBuildGraphObservationBlocksV1((image as Image).root,{lease:(kind,identity)=>exclusive(buildGraphWriterResourceV1(root,kind,identity))},{cancelled:()=>phaseControl.signal.aborted,progress:()=>{}},{dryRun});},
  index:async image=>{const scan=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),{buildGraphWriterResourceV1}=await import("../../📥️inputs/💾️storage/🔒️writer/🟨️.mjs"),{resolve}=await import("node:path"),imageRoot=(image as Image).root;return scan.indexBuildGraphMembersV1(imageRoot,{lease:(kind,identity)=>exclusive(kind==="canonical"?"repository-graph-facts:"+resolve(root):buildGraphWriterResourceV1(root,kind,identity)),read:scan.closureReadChildPortV1(imageRoot,phaseControl)},{cancelled:()=>phaseControl.signal.aborted,progress:()=>{}});},
  closures:async(image,dryRun)=>{const scan=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),{buildGraphWriterResourceV1}=await import("../../📥️inputs/💾️storage/🔒️writer/🟨️.mjs"),{resolve}=await import("node:path"),imageRoot=(image as Image).root;const resourceOf=(kind:"selection"|"dataset"|"canonical",identity:string)=>kind==="canonical"?"repository-graph-facts:"+resolve(root):buildGraphWriterResourceV1(root,kind,identity);return scan.supersedeBuildGraphClosuresV1(imageRoot,{lease:(kind,identity)=>exclusive(resourceOf(kind,identity)),read:scan.closureReadChildPortV1(imageRoot,phaseControl)},{cancelled:()=>phaseControl.signal.aborted,progress:()=>{}},{dryRun});},
  closureStores:async image=>{const{readdir}=await import("node:fs/promises"),{join}=await import("node:path"),{collectClosureStoreV1}=await import("../../🕸️graph/📥️inference/🧭️script-inputs/🧹️retention/🟨️.mjs"),{INFERENCE_LIMITS_V1}=await import("../../🕸️graph/📥️inference/🧬️schema/🟨️.mjs"),base=join((image as Image).root,"inference","selections"),total={stores:0,entries:0,layers:0,values:0,kept:0,bytes:0,graceMilliseconds:INFERENCE_LIMITS_V1.closureStoreGraceMilliseconds,cancelled:false};for(const id of await readdir(base).catch(()=>[] as string[])){const report=await collectClosureStoreV1({directory:join(base,id,"ce"),graceMilliseconds:INFERENCE_LIMITS_V1.closureStoreGraceMilliseconds,dryRun,cancelled:()=>phaseControl.signal.aborted});if(report.cancelled){total.cancelled=true;break;}total.stores++;total.entries+=report.removed!.entries;total.layers+=report.removed!.layers;total.values+=report.removed!.values;total.kept+=report.kept!.entries;total.bytes+=report.bytes!;}return total;},
  publications:async(image,dryRun)=>graphProducerPublicationsV1((image as Image).root,dryRun,phaseControl.signal),
  journals:async(image,dryRun)=>graphStaleBuildJournalsV1((image as Image).root,dryRun,phaseControl.signal),
  lru:async(image,dryRun)=>{const scan=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),{buildGraphWriterResourceV1}=await import("../../📥️inputs/💾️storage/🔒️writer/🟨️.mjs"),{resolve}=await import("node:path");return scan.retireBuildGraphOptionalGroupsLruV1((image as Image).root,{lease:(kind,identity)=>exclusive(kind==="canonical"?"repository-graph-facts:"+resolve(root):buildGraphWriterResourceV1(root,kind,identity))},{cancelled:()=>phaseControl.signal.aborted,progress:()=>{}},{dryRun});},
  selections:async(image,dryRun)=>{const scan=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),{buildGraphWriterResourceV1}=await import("../../📥️inputs/💾️storage/🔒️writer/🟨️.mjs");return scan.retireBuildGraphSelectionsLruV1((image as Image).root,{async hold(kind,identity,body){const lease=await exclusive(buildGraphWriterResourceV1(root,kind,identity));if(!lease)return{held:false};try{return{held:true,value:await body()};}finally{lease.release();}}},{cancelled:()=>phaseControl.signal.aborted,progress:()=>{}},{dryRun});},
  free:async image=>{const space=nativeImageSpaceV1((image as Image).root,(image as Image).filesystemBytes);return space.bavail*space.bsize;},
  selected:(image,request)=>headroom.recoverRepositoryCachePartitionSelectedHeadroomV1(root,image as Image,phaseControl,request)
 });
}

const CACHE_IMAGE_ORDER_V1:readonly RepositoryCachePartitionIdV1[]=Object.freeze(["rust","dependencies","graph","products","tools","diagnostics","nx"]);
/** 🕳️ The images whose areas a selected collection touched (a background collection leaves the rust image to the runs that name `rust` or one of its Cargo areas, never to its temporary areas), in the order the images are compacted: the blocks that collecting inside an image freed go back to the host after the run, not only after a whole collection; no selection is every image. */
export function cacheSelectedImagesV1(ledger:CacheLedgerV1,only:ReadonlySet<string>|undefined,background?:string):readonly RepositoryCachePartitionIdV1[]{
 const explicitRust=only===undefined||background!=="1"||["rust",...CARGO_IMAGE_AREAS_V1].some(id=>only.has(id));
 return Object.freeze(CACHE_IMAGE_ORDER_V1.filter(partition=>(partition!=="rust"||explicitRust)&&(only===undefined||only.has(partition)||ledger.areas.some(area=>area.partition===partition&&only.has(area.id)))));
}

/** 🧭️ Which cargo area answers for the rust image reclaim of one run: the first selected of the areas the image holds (`unit-cache`, `cargo-store`) runs it and every other leaves it to that one, so selecting only `unit-cache` reclaims the image as the whole run does and selecting both never reclaims twice; any other area is not the image's. */
export function cacheCargoRouteV1(id:string,claimed:Set<string>):"reclaim"|"leave"|"other"{
 if(!CARGO_IMAGE_AREAS_V1.includes(id))return"other";
 if(claimed.has("cargo"))return"leave";
 claimed.add("cargo");return"reclaim";
}
const CARGO_IMAGE_AREAS_V1:readonly string[]=Object.freeze(["unit-cache","cargo-store"]);

/** 🌱️ Collects (or, in a dry run, only reports) what the mounted rust image can give back, least recently used first, with the same single-flight reclaim the automatic gate of the Cargo admission runs (`collectRustImageV1`, under the claim it shares); lock-aware (compiler locks, build leases, running builds). It frees what the image needs to reach its free-space target and what its machine quota exceeds (`machine`), whichever is more, the pressure rule measured on the honest available space of the image. */
async function cargoIncrementalReclaim(root:string,dryRun:boolean,language:CacheLanguageV1,ports:CacheRunnerPortsV1,phase:ResourceLeaseControl,machine:MachinePlanV1|null,reclaimBytes:number):Promise<string>{
 const rust=repositoryCacheBudgetV1(root).partitions.rust;
 const receipt=join(rust.directory,"image.json"),absent=cacheTextV1(language,"gc.imageAbsent",{id:"cargo-store"});
 if(!lstatSync(receipt,{throwIfNoEntry:false}))return absent;
 const [{withExistingRepositoryLeaseNamespaceV1},{captureMountedNativeImagePublicationV1}]=await Promise.all([
  import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"),
  import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/📸️observation/🟦️.ts")
 ]);
 return await withExistingRepositoryLeaseNamespaceV1(root,phase,leaseDirectory=>withNativeImageSharedReadV1({leaseDirectory,imageDirectory:rust.directory,signal:phase.signal,control:phase,timeoutMs:CACHE_GC_LIMITS_V1.imageReadLeaseWaitMilliseconds},async()=>{
  checkResourceLeaseControl(phase);
  if(!lstatSync(receipt,{throwIfNoEntry:false}))return absent;
  requireNativeImagePublicationSettledV1(rust.directory);
  const witness=await captureMountedNativeImagePublicationV1({directory:rust.directory,maximumPhysicalBytes:rust.capacityBytes},()=>checkResourceLeaseControl(phase),phase);
  if(witness.initialState!=="mounted")return absent;
  return collectMountedCargoImageV1(nativeImageRootV1(rust.directory),rust.capacityBytes,dryRun,language,ports,machine,reclaimBytes);
 }))??absent;
}

async function collectMountedCargoImageV1(store:string,capacityBytes:number,dryRun:boolean,language:CacheLanguageV1,ports:CacheRunnerPortsV1,machine:MachinePlanV1|null,reclaimBytes:number):Promise<string>{
 const{collectRustImageV1,autoReclaimTextV1,RUST_IMAGE_RECLAIM_POLICY_V1}=await import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/♻️auto-reclaim/🟦️.ts"),{createHonestMeasureV1}=await import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🟦️.ts"),{tryClaimV1}=await import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts"),{UNIT_CACHE_POLICY_V1}=await import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts");
 const honest=createHonestMeasureV1(),measure=()=>honest(store,1),quotaBytes=machine?.stores.find(row=>row.id==="rust")?.evictBytes??0,lines:string[]=[];
 const control=(collector:string):CargoGcControlV1=>{
  let sequence=0;
  const last=new Map<string,number>();
  const progress=async(stage:string)=>{
   ports.signal.throwIfAborted();
   const now=performance.now();
   if(now-(last.get(stage)??-Infinity)<CACHE_RUNTIME_V1.progressIntervalMs)return;
   last.set(stage,now);
   await ports.progress(`cargo:${collector}:${stage}:${++sequence}`);
  };
  return {signal:ports.signal,progress:(_done,_total,stage)=>progress(stage),remove:path=>removeCacheTreeV1(path,{...ports,progress},"deleting")};
 };
 const run=()=>collectRustImageV1(store,{dryRun,language,demandBytes:reclaimBytes,quotaBytes,measure,control,write:line=>{lines.push(line);}});
 if(dryRun){await run();return lines.join("\n");}
 const claim=tryClaimV1(join(store,"u",UNIT_CACHE_POLICY_V1.layout.locks),RUST_IMAGE_RECLAIM_POLICY_V1.claim);
 if(!claim)return autoReclaimTextV1("joined",{free:(measure().freeBytes/1024**3).toFixed(1)},language);
 try{await run();}finally{claim.release();}
 return lines.join("\n");
}

/** 🧪️ Retires the per-run test folders whose run has ended (no live task or run reader lease), oldest first, once the diagnostics image is above its high-water mark; a dry run only reports. */
async function testRunsReclaim(root:string,dryRun:boolean,language:CacheLanguageV1,phaseControl:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts").ResourceLeaseControl,invocation:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation):Promise<string>{
 const storage=await import("../../../../🧪️test/📦️packages/🟦️typescript/💾️storage/🟦️.ts"),policy=(await import("../../../../🧪️test/📦️packages/🟦️typescript/💾️storage/🔣️policy/🔣️json/🟦️.ts")).default;
 const outcome=await storage.retainRepositoryTestArtifactsV1(root,invocation,phaseControl,{...policy,version:1},undefined,{dryRun});
 return storage.repositoryTestRetentionReportV1(language,outcome,dryRun);
}

/** 🧶️ Bounds the Nx toolkit generations of the tools image: the newest few stay, the current activation and every generation a live reader holds always stay, the rest is retired oldest first (a limited number per run) inside the whole-image exclusive scope, which never waits for running commands (a busy image is a plain verdict, the next run asks again); a dry run only plans. */
async function nxToolingReclaim(root:string,dryRun:boolean,language:CacheLanguageV1,phaseControl:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts").ResourceLeaseControl,invocation:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation,machine:MachinePlanV1|null,selected:boolean):Promise<string>{
 const{runNxToolingStoreBoundV1,censusNxToolingStoreV1,formatNxToolingStoreBoundV1}=await import("../../../⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/🎚️store-bound/🏃️run/🟦️.ts"),{probeNxToolingHeldV1,probeNxToolingImageIdleV1}=await import("../../../⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/🎚️store-bound/🏃️run/🔌️host/🟦️.ts"),{resolveNxToolingStoreBoundPolicyV1}=await import("../../../⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/🎚️store-bound/🟦️.ts"),opening=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"),routing=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const area=cacheLedgerV1().areas.find(row=>row.id==="nx-tooling")!,policy=selected?resolveNxToolingStoreBoundPolicyV1(process.env):{...resolveNxToolingStoreBoundPolicyV1({}),idleWaitMs:0},mount=join(root,budgetPolicy.partitions.tools.directory,"m"),leaseDirectory=opening.repositoryLeaseDirectoryV1(root),signal=phaseControl.signal;
 const progress=(stage:string)=>routing.advanceScriptInvocation(invocation,"cache:"+stage,"running"),free=async():Promise<number|null>=>nativeFreeSpaceSyncV1(mount)?.availableBytes??null;
 let pressure:boolean|undefined;
 const leases=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts");
 let single:Awaited<ReturnType<typeof leases.acquireResourceLease>>;
 try{single=await leases.acquireResourceLease({directory:leaseDirectory,resource:"repository-nx-tooling-collector:"+root,mode:"exclusive",signal,control:phaseControl,timeoutMs:0});}catch(error){if(/timed out/iu.test(String((error as Error).message)))return cacheTextV1(language,"nxTooling.running");throw error;}
 const pressed=async():Promise<boolean>=>pressure??=((await free())??Infinity)<area.reclaim!.softAvailableBytes||(machine?.stores.find(store=>store.id==="tools")?.excessBytes??0)>0;
 const retire=async(identities:readonly string[],limit:number,onIdentity:(identity:string,index:number,total:number)=>Promise<void>)=>{
  const{withRepositoryCacheStoreMaintenanceV1}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts"),{retireQuiescentManagedToolingGenerationsV1}=await import("../../../⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🟦️.ts"),request={version:1 as const,mode:"count-bound" as const,identities,limit};
  const scope=(store:Parameters<typeof retireQuiescentManagedToolingGenerationsV1>[1],actual:typeof phaseControl)=>retireQuiescentManagedToolingGenerationsV1(root,store,actual,request,onIdentity);
  try{const result=await withRepositoryCacheStoreMaintenanceV1(root,"tools",invocation,phaseControl,scope);return{retired:result.retired,held:result.held,kept:result.kept};}
  catch(error){if(String((error as Error).message).includes("quiescent-pre-pin-cache-storage-admission-required"))return "busy" as const;throw error;}
 };
 const ports={signal,now:()=>Date.now(),progress,census:()=>withNativeImageSharedReadV1({leaseDirectory,imageDirectory:join(root,budgetPolicy.partitions.tools.directory),signal,timeoutMs:CACHE_GC_LIMITS_V1.imageReadLeaseWaitMilliseconds},()=>censusNxToolingStoreV1(root,mount,{signal,progress})),held:(identity:string)=>probeNxToolingHeldV1(leaseDirectory,identity,signal),pressure:pressed,freeBytes:free,idle:()=>probeNxToolingImageIdleV1(leaseDirectory,join(root,budgetPolicy.partitions.tools.directory),signal),sleep:async(milliseconds:number)=>{await sleepUnlessAborted(milliseconds,signal);signal.throwIfAborted();},...dryRun?{}:{retire}};
 try{return formatNxToolingStoreBoundV1(language,await runNxToolingStoreBoundV1(dryRun,ports,policy)).join("\n");}finally{single.release();}
}

/** 🏗️ Binds the command to the running build CLI: its invocation for progress and cancellation, and the lease directory of the leases partition for the area leases. */
export async function runCacheLedgerV1(root:string,args:readonly string[],invocation:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation,phaseControl:import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts").ResourceLeaseControl):Promise<void>{
 const routing=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),leases=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts"),opening=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"),partitions=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts"),maintenance=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts"),headroom=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧹️headroom/🟦️.ts"),directory=opening.repositoryLeaseDirectoryV1(root);
 const claimed=new Set<string>(),images=createCacheImagesV1({workspace:root,partitions:budgetPolicy.partitions,leaseDirectory:directory,signal:invocation.control.signal,timeoutMs:CACHE_GC_LIMITS_V1.imageReadLeaseWaitMilliseconds});
 const{repositoryCacheChargeDriftsV1}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🎟️reservation/🟦️.ts");
 const ports:CacheRunnerPortsV1=cacheRunnerPortsV1({
  signal:invocation.control.signal,
  images,
  progress:stage=>routing.advanceScriptInvocation(invocation,"cache:"+stage,"running"),
  exclusive:async resource=>{
   try{return await leases.acquireResourceLease({directory,resource,mode:"exclusive",signal:phaseControl.signal,control:phaseControl,timeoutMs:0});}
   catch(error){if(/timed out/iu.test(String((error as Error).message)))return undefined;throw error;}
  },
  charges:()=>repositoryCacheChargeDriftsV1(root),
  delegate:(owner,id,dryRun,language,context)=>{
   if(owner==="nx-tooling"&&id==="nx-tooling")return nxToolingReclaim(root,dryRun,language,phaseControl,invocation,context?.machine??null,context?.selected??false).catch(error=>{if(invocation.control.signal.aborted)throw error;return "failed: "+String((error as Error).message);});
   if(owner==="graph"&&id==="graph-inference")return routing.withRequestedIssuedResourceControlV1(phaseControl,CACHE_GC_LIMITS_V1.phaseBudgetMilliseconds,control=>graphReclaim(root,dryRun,language,control,leases,opening,partitions,headroom));
   if(owner==="cargo"&&cacheCargoRouteV1(id,claimed)==="reclaim")return cargoIncrementalReclaim(root,dryRun,language,{...ports,signal:phaseControl.signal},phaseControl,context?.machine??null,context?.reclaimBytes??0).catch(error=>{if(phaseControl.signal.aborted)throw error;return "failed: "+String((error as Error).message);});
   if(owner==="test-evidence"&&id==="test-runs")return testRunsReclaim(root,dryRun,language,phaseControl,invocation).catch(error=>"failed: "+String((error as Error).message));
   if(owner==="remote-execution")return import("../../🌐️remote-execution/👷️worker/🟦️.ts").then(module=>module.collectRemoteExecutionForLedgerV1(root,dryRun,phaseControl.signal,id,images)).catch(error=>"failed: "+String((error as Error).message));
   if(owner==="remote-cache")return import("../../🌐️remote-cache/⌨️command/🟦️.ts").then(module=>module.collectRemoteCacheForLedgerV1(root,dryRun,context?.signal===undefined?phaseControl.signal:AbortSignal.any([phaseControl.signal,context.signal]))).catch(error=>"failed: "+String((error as Error).message));
   return import("../../🔌️backends/🟦️.ts").then(async registry=>registry.buildBackendIdsV1().includes(owner)?routing.withRequestedIssuedResourceControlV1(phaseControl,CACHE_GC_LIMITS_V1.phaseBudgetMilliseconds,async control=>(await(await import("../../🔌️backends/🚚️loading/🟦️.ts")).loadBuildBackendV1(owner)).collectCache?.({root,invocation,phase:control,dryRun,signal:control.signal,area:id,language})):undefined);
  }
 });
 const verify=async(control:import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts").MemberScanControlV1)=>{const scan=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),image=await partitions.openRepositoryCachePartitionV1(root,"graph",phaseControl,"existing").catch(error=>{if(error instanceof RepositoryCacheImageAbsentErrorV1)return undefined;throw error;});if(image===undefined)return Object.freeze({groups:0,verified:0,bytes:0,mismatched:[],mismatches:0,stale:0,unindexed:0,vanished:0,closures:0,closureMismatched:[],closureMismatches:0,cancelled:false});try{return await scan.verifyBuildGraphMembersDeepV1(image.root,control,invocation.control.signal);}finally{await image.close();}};
 const wholeGc=args[0]==="gc"&&!args.some(arg=>arg==="--area"||arg.startsWith("--area="));
 const dependencyArea=args.some(arg=>arg.startsWith("--area=")&&arg.slice(7).split(",").includes("dependencies")),purgeBunCache=async(dryRun:boolean):Promise<void>=>{
  const{concurrentLeaseResourceV1}=await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🟦️.ts"),{purgeJavascriptDependencyBunCacheV1}=await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts"),{concurrentStoreIdentityV1}=await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/💾️storage/🟦️.ts"),store=join(root,...budgetPolicy.partitions.dependencies.directory.split("/"),"m");
  if(!existsSync(join(store,"bun-cache")))return;
  let lease:{release():void|Promise<void>}|null=null;
  try{lease=await leases.acquireResourceLease({directory,resource:concurrentLeaseResourceV1("build",concurrentStoreIdentityV1(store)),mode:"exclusive",signal:invocation.control.signal,control:phaseControl,timeoutMs:0});}
  catch(error){if(!/timed out/iu.test(String((error as Error).message)))throw error;}
  if(lease===null){writeResultLineV1("Bun package cache kept: an install holds the build lease / Bun-Paketcache behalten: ein Install hält die Build-Sperre");return;}
  try{
   if(dryRun){writeResultLineV1("Would remove the Bun package cache / Der Bun-Paketcache würde entfernt");return;}
   const removed=await purgeJavascriptDependencyBunCacheV1(store,async count=>{invocation.control.signal.throwIfAborted();routing.advanceScriptInvocation(invocation,"cache:bun-cache-"+count,"running");});
   writeResultLineV1("Removed the Bun package cache ("+removed+" entries) / Bun-Paketcache entfernt ("+removed+" Einträge)");
  }catch(error){if(invocation.control.signal.aborted)throw error;writeResultLineV1("Bun package cache not removed: "+String((error as Error).message)+" / Bun-Paketcache nicht entfernt: "+String((error as Error).message));}
  finally{await lease.release();}
 },
 collectDependencies=async(dryRun:boolean,bounded:boolean):Promise<void>=>{
  const{DISK_RECOVERY_POLICY_V1:recoveryPolicy}=await import("../../🌡️host-capacity/🧹️disk-recovery/🟦️.ts");
  if(process.env[recoveryPolicy.environmentBunCache]==="1")return purgeBunCache(dryRun);
  const{collectUnpinnedDependencyGenerationsV1}=await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🟦️.ts"),{concurrentPinResourceV1}=await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🟦️.ts"),{concurrentStoreIdentityV1}=await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/💾️storage/🟦️.ts"),store=join(root,...budgetPolicy.partitions.dependencies.directory.split("/"),"m");
  if(!existsSync(store))return;
  try{
   const result=await withNativeImageSharedReadV1({leaseDirectory:directory,imageDirectory:join(root,...budgetPolicy.partitions.dependencies.directory.split("/")),signal:invocation.control.signal,timeoutMs:CACHE_GC_LIMITS_V1.imageReadLeaseWaitMilliseconds},()=>collectUnpinnedDependencyGenerationsV1(store,{dryRun,signal:invocation.control.signal,...bounded?{maximumMilliseconds:CACHE_GC_LIMITS_V1.idleCompactionMaximumMilliseconds}:{},progress:row=>routing.advanceScriptInvocation(invocation,"cache:dependencies-"+row.phase+"-"+row.done+"-"+row.total+"-"+row.entries,"running"),acquire:async key=>{try{return await leases.acquireResourceLease({directory,resource:concurrentPinResourceV1(concurrentStoreIdentityV1(store),key),mode:"exclusive",signal:invocation.control.signal,control:phaseControl,timeoutMs:0});}catch(error){if(/timed out/iu.test(String((error as Error).message)))return null;throw error;}}}));
   if(result.refused!==undefined)writeResultLineV1("Dependency generations kept: "+result.refused+" / Abhängigkeits-Generationen behalten: "+result.refused);
   else if(result.retired.length>0||result.finished.length>0){const finished=result.finished.length>0?" and "+(dryRun?"would finish ":"finished ")+result.finished.length+" interrupted removal(s)":"",fertig=result.finished.length>0?" und "+result.finished.length+" unterbrochene Entfernung(en) "+(dryRun?"würden beendet":"beendet"):"";writeResultLineV1((dryRun?"Would retire ":"Retired ")+result.retired.length+" dependency generation(s)"+finished+(result.pressure?" (image under pressure)":"")+" / "+result.retired.length+" Abhängigkeits-Generation(en) "+(dryRun?"würden entfernt":"entfernt")+fertig+(result.pressure?" (Image unter Druck)":""));}
   if(result.more)writeResultLineV1("More dependency generations follow in the next pass / Weitere Abhängigkeits-Generationen folgen im nächsten Durchgang");
  }catch(error){if(invocation.control.signal.aborted)throw error;writeResultLineV1("Dependency generations not collected: "+String((error as Error).message)+" / Abhängigkeits-Generationen nicht gesammelt: "+String((error as Error).message));}
 };
 const rustPinsV1=async()=>{
  const{CACHE_GC_TOOL_PINS_V1}=await import("../🛡️tool-pins/🟦️.ts");
  return{CACHE_GC_TOOL_PINS_V1,imageRoot:nativeImageRootV1(repositoryCacheBudgetV1(root).partitions[CACHE_GC_TOOL_PINS_V1.partition as "rust"].directory)};
 };
 const verifyToolsAfterCollection=async():Promise<void>=>{
  const{cacheGcPinsMissingV1,verifyToolsAfterGcV1}=await import("../🛡️tool-pins/🟦️.ts"),{runToolsVerifyV1,runToolchainsSetupV1}=await import("../../🧰️tool-setup/⌨️command/🟦️.ts"),{existsSync:present}=await import("node:fs"),pins=await rustPinsV1();
  const ready=await verifyToolsAfterGcV1({
   missing:()=>present(pins.imageRoot)?cacheGcPinsMissingV1(pins.imageRoot):[],
   verifyRegistry:async()=>(await runToolsVerifyV1(root,phaseControl,[],()=>{},pins.CACHE_GC_TOOL_PINS_V1.setupExcluded))===0,
   repair:async()=>{await runToolchainsSetupV1(root,invocation,phaseControl,pins.CACHE_GC_TOOL_PINS_V1.setupSelection,pins.CACHE_GC_TOOL_PINS_V1.setupExcluded,false);},
   write:writeResultLineV1
  });
  if(!ready)process.exitCode=1;
 };
 const idleOnly=args.includes("--idle"),{cacheImageRetirementModeV1}=await import("../🛌️idle/🟦️.ts"),retirementMode=cacheImageRetirementModeV1(idleOnly,process.env.SEMIO_CACHE_BACKGROUND),reclaimImages=async(requested:readonly RepositoryCachePartitionIdV1[],dryRun=args.includes("--dry-run"))=>{
  const rustBusy=await(async():Promise<boolean>=>{
   if(!requested.includes("rust"))return false;
   const{compilersActiveV1}=await import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🛡️compilers/🟦️.ts"),{repositoryCacheBudgetV1:budgetOf,repositoryPartitionDrainMillisecondsV1:drainFor}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts");
   if(retirementMode==="foreground"&&drainFor(root,"rust",(await import("../../🧺️fleet-collect/🖼️cache-images/🟦️.ts")).cacheImageReserveBytesV1(machineHostTotalBytesV1(root)))>0)return false;
   if(!compilersActiveV1(join(budgetOf(root).partitions.rust.directory,"m")))return false;
   writeResultLineV1("Image rust is not retired, relaid out, detached or refreshed while a compiler runs below it; only the online return of its freed blocks runs / Image rust wird nicht entfernt, umgelegt, abgehängt oder aufgefrischt, solange unter ihm ein Compiler läuft; nur die Online-Rückgabe seiner freien Blöcke läuft");
   return true;
  })();
  const order=rustBusy?requested.filter(partition=>partition!=="rust"):requested;
  const reclaimDue=(await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts")).repositoryPartitionReclaimDueV1,{createHash}=await import("node:crypto"),{tmpdir}=await import("node:os"),{mkdirSync,readFileSync,writeFileSync}=await import("node:fs"),{compactOnIdleV1,oversizeRetirementDeferralV1,retireOversizeImagesV1}=await import("../🛌️idle/🟦️.ts");
  const stamps=join(tmpdir(),"semio-idle-compaction-"+createHash("sha256").update(root).digest("hex").slice(0,16));
  const budgetModule=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts"),reserve=(await import("../../🧺️fleet-collect/🖼️cache-images/🟦️.ts")).cacheImageReserveBytesV1(machineHostTotalBytesV1(root)),overBudget=await(async()=>{const{nativeImageHostFloorBytesV1,nativeImageSwapReserveBytesV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts");try{const host=nativeStatfsSyncV1(root);return host.bavail*host.bsize<Math.max(reserve,nativeImageHostFloorBytesV1(host.blocks*host.bsize))+nativeImageSwapReserveBytesV1((await import("node:os")).totalmem())?new Set<string>(budgetModule.repositoryImageBudgetV1(root,["graph","rust","products","dependencies"]).retire):new Set<string>();}catch{return new Set<string>();}})(),oversize=(partition:string)=>["graph","rust","products","dependencies"].includes(partition)&&(budgetModule.repositoryPartitionOversizeV1(root,partition as RepositoryCachePartitionIdV1)||overBudget.has(partition)),drainOf=(partition:string)=>retirementMode==="idle"?0:overBudget.has(partition)?Math.max(budgetModule.repositoryPartitionDrainMillisecondsV1(root,partition as RepositoryCachePartitionIdV1,reserve),NATIVE_IMAGE_ROTATION_V1.drainMilliseconds):budgetModule.repositoryPartitionDrainMillisecondsV1(root,partition as RepositoryCachePartitionIdV1,reserve);
  if(dryRun){for(const partition of order){if(oversize(partition))writeResultLineV1("Would retire the oversize image "+partition+" whole and birth it again within the 32 GiB unmap limit"+(drainOf(partition)>0?", draining running commands first because the host is below its free-space reserve":"")+" / Image "+partition+" über dem 32-GiB-Rückgabelimit würde ganz entfernt und darunter neu angelegt"+(drainOf(partition)>0?", laufende Befehle würden zuvor abgewartet, weil der Host unter seiner Reserve an freiem Platz liegt":""));if(reclaimDue(root,partition))writeResultLineV1("Would reclaim the host blocks of image "+partition);}return;}
  for(const row of await retireOversizeImagesV1({partitions:order,mode:retirementMode,signal:invocation.control.signal,ports:{oversize,pressureDrain:drainOf,dismantle:async(partition,wait)=>(await maintenance.dismantleRepositoryPartitionShardsIfQuiescentV1(invocation,phaseControl,partition as RepositoryCachePartitionIdV1,wait)).status,regrow:(partition,wait)=>maintenance.regrowElasticImageOutcomeV1(invocation,phaseControl,partition as "graph"|"rust"|"products"|"dependencies",false,undefined,wait)}})){
   const partition=row.partition;
   if(row.result==="retired")writeResultLineV1("Retired the oversize image "+partition+"; the next opener births it within the 32 GiB unmap limit / Image "+partition+" über dem 32-GiB-Rückgabelimit entfernt; der nächste Öffner legt es darunter neu an");
   else if(row.result==="kept"&&row.message==="linked"&&await(async()=>{
    const relink=await import("../🔁️relink/🟦️.ts");
    if(!(relink.RELINK_POLICY_V1.partitions as readonly string[]).includes(partition))return false;
    const{spawnSync}=await import("node:child_process"),directory=join(root,budgetModule.repositoryCacheBudgetV1(root).partitions[partition as "dependencies"].directory),link=join(root,relink.RELINK_POLICY_V1.linkName);
    const ports=relink.realRelinkPortsV1({link,imageRoots:[directory],lsof:()=>spawnSync("lsof",[...relink.RELINK_POLICY_V1.lsofArguments,join(directory,"m")],{encoding:"utf8",timeout:relink.RELINK_POLICY_V1.lsofMilliseconds,maxBuffer:33554432}).stdout??"",retire:()=>maintenance.regrowElasticImageOutcomeV1(invocation,phaseControl,"dependencies",false,undefined,0)});
    const outcome=await relink.relinkAndRetireV1({partition,link,replacement:relink.relinkReplacementV1(directory,partition,Date.now()),ports,signal:invocation.control.signal});
    writeResultLineV1(outcome.message!==""?outcome.message:"Oversize image "+partition+" kept ("+outcome.reason+") / Image "+partition+" über dem Limit behalten ("+outcome.reason+")");
    return true;
   })()){}
   else if(row.result==="kept"&&row.message==="linked")writeResultLineV1("Oversize image "+partition+" kept: a live link of the checkout points into it, so it is not retired while the link exists; the collection goes on / Image "+partition+" über dem Limit behalten: ein lebender Link des Checkouts zeigt hinein, es wird nicht entfernt, solange der Link besteht; die Sammlung läuft weiter");
   else if(row.result==="kept"&&oversizeRetirementDeferralV1(row.message??"")==="never")writeResultLineV1("Oversize image "+partition+" kept ("+row.message+"): its journal does not admit whole retirement (persistent state, foreign charges or a failed retirement), so it is not retired by waiting; idle lanes, units and sessions inside it are evicted instead / Image "+partition+" über dem Limit behalten ("+row.message+"): sein Journal lässt keine vollständige Entfernung zu (dauerhafter Zustand, fremde Belastungen oder eine fehlgeschlagene Entfernung), Warten entfernt es nicht; untätige Spuren, Einheiten und Sitzungen darin werden stattdessen verdrängt");
   else if(row.result==="kept")writeResultLineV1("Oversize image "+partition+" kept ("+row.message+"): it retires at the next quiescent moment"+(drainOf(partition)>0?", but no quiescent turn came within the drain bound while the host is below its free-space reserve: evicting inside the image frees no host space":"")+" / Image "+partition+" über dem Limit behalten ("+row.message+"): es wird beim nächsten ruhigen Moment entfernt"+(drainOf(partition)>0?", doch innerhalb der Wartegrenze kam kein ruhiger Moment, während der Host unter seiner Reserve liegt: Entfernen im Image gibt keinen Host-Platz frei":""));
   else writeResultLineV1("Oversize image "+partition+" kept, retirement refused: "+row.message+"; the collection goes on / Image "+partition+" über dem Limit behalten, Entfernung verweigert: "+row.message+"; die Sammlung läuft weiter");
  }
  {
   const{sweepOrphanImagesV1,realOrphanImagePortsV1}=await import("../🧟️orphan-images/🟦️.ts");
   for(const row of await sweepOrphanImagesV1(root,realOrphanImagePortsV1(invocation.control.signal),{dryRun,signal:invocation.control.signal})){
    const devices=row.device??"no device";
    if(row.result==="detached"||row.result==="forced")writeResultLineV1("Detached the orphan image "+row.image+" ("+devices+") "+(row.result==="forced"?"by force":"politely")+": its file is gone, so its host blocks are free again / Verwaistes Image "+row.image+" ("+devices+") "+(row.result==="forced"?"mit Gewalt":"höflich")+" abgehängt: seine Datei fehlt, seine Hostblöcke sind wieder frei");
    else if(row.reason==="dry-run")writeResultLineV1("Would detach the orphan image "+row.image+" ("+devices+"): its file is gone / Verwaistes Image "+row.image+" ("+devices+") würde abgehängt: seine Datei fehlt");
    else writeResultLineV1("Orphan image "+row.image+" ("+devices+") kept ("+row.reason+"): its file is gone but it stays attached / Verwaistes Image "+row.image+" ("+devices+") behalten ("+row.reason+"): seine Datei fehlt, es bleibt angehängt");
   }
  }
  {
   const{sweepOrphanStateRootsV1,realOrphanStateRootPortsV1}=await import("../🧟️orphan-state-roots/🟦️.ts");
   for(const row of await sweepOrphanStateRootsV1(realOrphanStateRootPortsV1({signal:invocation.control.signal,...process.env.SEMIO_MACHINE_STATE_DIRECTORY===undefined?{}:{own:process.env.SEMIO_MACHINE_STATE_DIRECTORY}}),{dryRun,signal:invocation.control.signal})){
    if(row.result==="removed")writeResultLineV1("Removed the orphan state root "+row.root+" ("+row.images+" images detached, no write for more than a day) / Verwaistes Zustandsverzeichnis "+row.root+" entfernt ("+row.images+" Images abgehängt, seit über einem Tag nicht beschrieben)");
    else if(row.result==="would-remove")writeResultLineV1("Would remove the orphan state root "+row.root+" ("+row.images+" images attached) / Verwaistes Zustandsverzeichnis "+row.root+" würde entfernt ("+row.images+" Images angehängt)");
    else if(row.result==="failed"||row.reason==="referenced"||row.reason==="held"||row.reason==="holders-unknown"||row.reason==="table-unknown")writeResultLineV1("Orphan state root "+row.root+" kept ("+row.reason+") / Verwaistes Zustandsverzeichnis "+row.root+" behalten ("+row.reason+")");
   }
  }
  const{refreshStaleImageIfQuiescentV1}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🔄️refresh/🟦️.ts"),{repositoryCacheBudgetV1}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts");
  for(const partition of order){
   const declared=repositoryCacheBudgetV1(root).partitions[partition];if(declared===undefined)continue;
   const refreshed=await refreshStaleImageIfQuiescentV1({directory:declared.directory,leaseDirectory:directory,control:phaseControl}).catch(error=>{if(invocation.control.signal.aborted)throw error;writeResultLineV1("Image "+partition+" not refreshed: "+String((error as Error).message)+" / Image "+partition+" nicht aufgefrischt: "+String((error as Error).message));return undefined;});
   if(refreshed?.outcome==="refreshed")writeResultLineV1("Refreshed the available space of image "+partition+": "+(refreshed.beforeAvailableBytes===undefined?"?":formatCacheBytesV1(refreshed.beforeAvailableBytes))+" -> "+(refreshed.afterAvailableBytes===undefined?"?":formatCacheBytesV1(refreshed.afterAvailableBytes))+(refreshed.cured?"":" (still stale)")+" / Verfügbarer Platz von Image "+partition+" aufgefrischt"+(refreshed.cured?"":" (weiterhin veraltet)"));
  }
  const results=await compactOnIdleV1({partitions:requested,minimumIntervalMilliseconds:idleOnly?CACHE_GC_LIMITS_V1.idleCompactionIntervalMilliseconds:0,maximumMilliseconds:CACHE_GC_LIMITS_V1.idleCompactionMaximumMilliseconds,signal:invocation.control.signal,ports:{
   now:Date.now,due:partition=>reclaimDue(root,partition as RepositoryCachePartitionIdV1),
   lastAt:partition=>{try{return (JSON.parse(readFileSync(join(stamps,partition+".json"),"utf8")) as {at:number}).at;}catch{return undefined;}},
   stamp:(partition,at)=>{try{mkdirSync(stamps,{recursive:true});writeFileSync(join(stamps,partition+".json"),JSON.stringify({at}));}catch{}},
   reclaim:async partition=>{
    const outcome=await maintenance.reclaimImageIfQuiescentV1(invocation,phaseControl,partition as RepositoryCachePartitionIdV1,(done,total)=>routing.advanceScriptInvocation(invocation,"cache:reclaim-"+partition+"-"+done+"-"+total,"running"),undefined,rustBusy&&partition==="rust"?{onlineOnly:true}:undefined);
    return outcome.outcome==="skipped"?{outcome:"skipped",reason:outcome.detail===undefined?outcome.reason:outcome.reason+": "+outcome.detail}:{outcome:"reclaimed",beforeBytes:outcome.beforeBytes,afterBytes:outcome.afterBytes};
   }}});
  for(const row of results){
   if(row.result==="compacted")writeResultLineV1("Reclaimed image "+row.partition+": "+formatCacheBytesV1(row.beforeBytes!)+" -> "+formatCacheBytesV1(row.afterBytes!)+" on the host");
   else if(row.result==="busy"||row.result==="failed")writeResultLineV1("Image "+row.partition+" not compacted: "+(row.message??row.result)+" / Image "+row.partition+" nicht verdichtet: "+(row.message??row.result));
  }
 };
 const retireIdle=async():Promise<void>=>{
  const signal=invocation.control.signal;
  await import("../../🌐️remote-execution/👷️worker/🟦️.ts").then(async module=>writeResultLineV1("Remote execution worker home: "+await module.collectRemoteExecutionForLedgerV1(root,false,signal,"remote-execution-worker",images)),()=>undefined).catch(()=>undefined);
  await images.settle();
  const registry=await import("../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🗂️registry/🟦️.ts"),order=await import("../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🟦️.ts");
  const pruned=await registry.pruneLeaseRegistryIfDueV1(registry.leaseRegistryRootV1(),order.leaseOrderPolicyV1(process.env),Date.now(),signal).catch(()=>undefined);
  if(pruned!==undefined)writeResultLineV1("Lease registry: removed "+pruned.removedFolders+" folders and "+pruned.removedEntries+" rows"+(pruned.more?" (more follow)":"")+" / Lease-Register: "+pruned.removedFolders+" Ordner und "+pruned.removedEntries+" Zeilen entfernt"+(pruned.more?" (weitere folgen)":""));
 };
 if(idleOnly){
  const{runIdleCacheCollectionV1}=await import("../🛌️idle/🟦️.ts");
  await runIdleCacheCollectionV1(args.includes("--dry-run"),{
   collectDependencies:dryRun=>collectDependencies(dryRun,true),
   retire:retireIdle,
   reclaimImages:dryRun=>reclaimImages(["rust","dependencies","graph","products","tools","diagnostics","nx"],dryRun),
  });
  return;
 }
 const collecting=args[0]==="gc"&&!args.includes("--dry-run");
 const single=collecting?await import("../🛡️tool-pins/🟦️.ts"):undefined;
 const guarded=<T>(run:()=>Promise<T>):Promise<T>=>single===undefined?run():single.withSingleCacheGcV1(root,{write:writeResultLineV1,acquire:(resource,timeoutMs)=>leases.acquireResourceLease({directory,resource,mode:"exclusive",signal:invocation.control.signal,control:phaseControl,timeoutMs})},run);
 await guarded(async()=>{
 if(wholeGc&&!args.includes("--dry-run"))await reclaimImages(["rust"]);
 const code=await runCacheLedgerCommandV1(args,{workspace:root,environment:process.env,write:writeResultLineV1,verify,verifyRemote:async control=>{const command=await import("../../🌐️remote-cache/⌨️command/🟦️.ts"),report=await command.verifyRemoteCacheV1({root,environment:process.env,signal:control.signal,progress:async stage=>{await control.progress(stage);}},{repair:control.repair});return {report,text:language=>command.remoteCacheVerifyTextV1(language,report)};},leaseDirectory:directory},ports).finally(()=>images.settle());
 if(code!==0)process.exitCode=code;
 if(invocation.control.signal.aborted||code===130)return;
 if(wholeGc||dependencyArea){await collectDependencies(args.includes("--dry-run"),false);if(wholeGc)await reclaimImages(CACHE_IMAGE_ORDER_V1);}
 else if(args[0]==="gc"&&!args.includes("--dry-run"))await reclaimImages(cacheSelectedImagesV1(cacheLedgerV1(),cacheArgumentsV1(args).only,process.env.SEMIO_CACHE_BACKGROUND));
  if(collecting&&!invocation.control.signal.aborted&&single!.cacheGcVerifiesToolsV1(cacheArgumentsV1(args).only))await verifyToolsAfterCollection();
 });
}
