import {existsSync} from "node:fs";
import {readFile,stat} from "node:fs/promises";
import {repositoryCacheBudgetV1,type RepositoryCachePartitionIdV1} from "./m35.ts";
import {repositoryResolvedPartitionsV1} from "./m35.ts";
import budgetPolicy from "./m32.json" with {type:"json"};
import {join} from "node:path";
import {CACHE_GC_LIMITS_V1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧬️schema/🟦️.ts";
import {cacheSizeChargeV1,CACHE_RUNTIME_V1,cacheAreaDirectoryV1,cacheLedgerV1,cacheRootDirectoryV1,cacheTextV1,formatCacheBytesV1,formatCacheReportV1,type CacheLanguageV1,type CacheLedgerV1,type CachePartitionBudgetsV1,type CacheSizeRecordV1} from "./m46.ts";
import type {MemberScanControlV1,MemberVerifyReportV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts";
import {formatMachinePlanV1,machineHostReserveV1,machinePolicyV1,parseMachineBytesV1,planMachineBudgetV1,resolveMachineTotalV1,type MachinePolicyV1} from "./m45.ts";
import {dedupeTreeV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/👯️dedupe/🟦️.ts";
import {collectMachineBoundsV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts";
import {cacheRunnerPortsV1,collectCacheV1,createCacheImagesV1,loadCacheSizesV1,machineHostFreeBytesV1,machineHostTotalBytesV1,machineUsesV1,removeCacheTreeV1,reportCacheLedgerV1,type CacheRunnerPortsV1} from "./m148.ts";
import type {CargoGcControlV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/📏️tree/🟦️.ts";
import type {MachinePlanV1} from "./m45.ts";
import {resolveLanguageV1} from "../../../../../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {CATALOG_LANGUAGES_V1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {writeResultLineV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {createNativeImageSharedReaderV1,withNativeImageSharedReadV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤲️shared-read/🟦️.ts";
import {nativeFreeSpaceSyncV1,nativeStorageBackendOfDirectoryV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";

/** 📝️ The closed arguments of `repo cache status|gc|verify`. */
export type CacheArgumentsV1=Readonly<{operation:"status"|"gc"|"verify"|"dedupe";json:boolean;deep:boolean;remote:boolean;repair:boolean;dryRun:boolean;only:ReadonlySet<string>|undefined;language:string|undefined;budget:string|undefined;reclaimBytes?:number|undefined}>;
const both=(key:string,variables:Readonly<Record<string,string|number>>={}):string=>cacheTextV1("en",key,variables)+"\n"+cacheTextV1("de",key,variables);
const valued=Object.freeze(["--area","--lang","--budget","--reclaim"]),plain=Object.freeze(["--json","--dry-run","--deep","--remote","--repair"]);

/** 🧷️ Reads `status|gc|verify` with its options; every unknown or repeated option is refused in both languages. */
export function cacheArgumentsV1(args:readonly string[],ledger:CacheLedgerV1=cacheLedgerV1(),declared:MachinePolicyV1=machinePolicyV1()):CacheArgumentsV1{
 const operation=args[0];if(operation!=="status"&&operation!=="gc"&&operation!=="verify"&&operation!=="dedupe")throw Error(both("error.syntax"));
 const seen=new Set<string>(),values:Record<string,string>={};let json=false,dryRun=false,deep=false,remote=false,repair=false;
 for(let index=1;index<args.length;index++){
  const argument=args[index]!,cut=argument.indexOf("="),name=cut<0?argument:argument.slice(0,cut);
  if(seen.has(name))throw Error(both("error.repeated",{option:name}));
  seen.add(name);
  if(valued.includes(name)&&!(operation==="verify"&&(name==="--area"||name==="--budget"))&&!(operation==="dedupe"&&name==="--budget")&&!(name==="--reclaim"&&operation!=="gc")){const value=cut<0?args[++index]:argument.slice(cut+1);if(!value||value.startsWith("--"))throw Error(both("error.value",{option:name}));values[name]=value;}
  else if(plain.includes(name)&&cut<0&&(name!=="--dry-run"||operation==="gc"||operation==="dedupe")&&(name!=="--deep"||operation!=="gc"&&operation!=="dedupe")&&((name!=="--remote"&&name!=="--repair")||operation==="verify")){if(name==="--json")json=true;else if(name==="--deep")deep=true;else if(name==="--remote")remote=true;else if(name==="--repair")repair=true;else dryRun=true;}
  else throw Error(both("error.option",{option:argument}));
 }
 if(operation==="verify"&&!deep&&!remote)throw Error(both("error.verify"));
 if(repair&&!remote)throw Error(both("error.option",{option:"--repair"}));
 const ids=new Set(operation==="dedupe"?declared.dedupe.map(target=>target.id):[...ledger.areas.map(area=>area.id),"retired","undeclared"]),only=values["--area"]?new Set(values["--area"].split(",")):undefined;
 for(const id of only??[]){if(!id)throw Error(both("error.areaEmpty"));if(!ids.has(id))throw Error(both("error.area",{id}));}
 return Object.freeze({operation,json,deep,remote,repair,dryRun,only,language:values["--lang"],budget:values["--budget"],reclaimBytes:values["--reclaim"]===undefined?undefined:parseMachineBytesV1(values["--reclaim"])});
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
 const declared=context.machinePolicy??machinePolicyV1(),budgets:CachePartitionBudgetsV1=context.partitions??repositoryResolvedPartitionsV1(context.workspace),rows:Record<string,unknown>[]=[];let replaced=0,freed=0,skipped=0,failed=0,gained=0,unmeasured=0;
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

/** 🚀️ Runs `repo cache status|gc|verify|dedupe`: status reads the ledger without any lease and without walking a tree (statfs of the partitions plus the size ledger; `--deep` walks everything with progress and cancellation and records the sizes); gc collects retired roots, undeclared entries and over-budget areas under the lease-aware runner; `verify --deep` reads every indexed optional graph leaf and every content-addressed closure inventory again and reports what disagrees with its recorded hash or name, with progress and cancellation. Returns the process exit code. */
export async function runCacheLedgerCommandV1(args:readonly string[],context:CacheCommandContextV1,ports:CacheRunnerPortsV1):Promise<number>{
 if(args[0]==="cas"){const{runCasCommandV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/⌨️command/🟦️.ts");return runCasCommandV1(args.slice(1),context,ports);}
 const ledger=context.ledger??cacheLedgerV1(),parsed=cacheArgumentsV1(args,ledger,context.machinePolicy),language:CacheLanguageV1=resolveLanguageV1(CATALOG_LANGUAGES_V1,args,context.environment).language;
 try{
  if(parsed.operation==="status"){
   const report=await reportCacheLedgerV1(context.workspace,ledger,ports,context.partitions,parsed.only,{deep:parsed.deep}),total=await machineTotalV1(context,parsed,ledger),machine=planMachineBudgetV1({totalBytes:total.bytes,hostFreeBytes:machineHostFreeBytesV1(context.workspace),hostTotalBytes:machineHostTotalBytesV1(context.workspace),uses:machineUsesV1(report)});
   const retention=await import("./m21.ts"),unitStore=await import("./m52.ts");
   const evictions=retention.hostBudgetEvictionSummaryV1(unitStore.readEvictionRowsV1(join(repositoryCacheBudgetV1(context.workspace).partitions.rust.directory,"m","u")));
   if(parsed.json)context.write(JSON.stringify({...report,machine:{...machine,source:total.source},evictions},null,2));else{for(const line of formatCacheReportV1(language,report,ledger))context.write(line);context.write("");for(const line of formatMachinePlanV1(language,machine,total.source))context.write(line);context.write(retention.hostBudgetEvictionLinesV1(evictions)[language==="de"?1:0]!);}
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
  const total=await machineTotalV1(context,parsed,ledger),result=await collectCacheV1(context.workspace,ledger,{dryRun:parsed.dryRun,only:parsed.only,...parsed.reclaimBytes===undefined?{}:{reclaimBytes:parsed.reclaimBytes},machine:{totalBytes:total.bytes,source:total.source}},ports,{language,write:parsed.json?()=>{}:context.write},context.partitions);
  const host=parsed.only===undefined?await collectHostStoreV1(context,ledger,language,parsed,ports,result.sizeUpdates):undefined,bounds=parsed.only===undefined?await collectMachineBoundsOfCommandV1(context,language,parsed,ports):undefined;
  if(parsed.json)context.write(JSON.stringify({version:1,dryRun:result.dryRun,freedBytes:result.freedBytes,kept:result.kept,removed:result.removed,failed:result.failed,delegated:result.delegated,machine:result.machine,...result.fleetStatePartial?{fleetStatePartial:true}:{},plans:result.plans,hostStore:host,machineBounds:bounds?.freed},null,2));
  else{for(const failure of result.failed)context.write(failure.target+"/"+failure.name+": "+failure.message);if(host)context.write(host.line);for(const line of bounds?.lines??[])context.write(line);}
  return result.failed.length?1:0;
 }catch(error){
  if(ports.signal.aborted){context.write(cacheTextV1(language,"error.cancelled"));return 130;}
  throw error;
 }
}

/** 🗄️ Applies host-wide collection after workspace owners finish. The shared store and graph memos age out and are cut oldest-first; workspace source inventories and fixed images count toward the host cap. */
async function collectHostStoreV1(context:CacheCommandContextV1,ledger:CacheLedgerV1,language:CacheLanguageV1,parsed:CacheArgumentsV1,ports:CacheRunnerPortsV1,sizeUpdates:Readonly<Record<string,CacheSizeRecordV1|null>>):Promise<{line:string;result:unknown}|undefined>{
 const{collectCasV1,formatCasCollectionV1}=await import("./m142.ts"),{adoptCasV1,casPlacesOfWorkspaceV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧲️adopt/🟦️.ts"),{casHomeOfV1,casJudgementV1,formatCasAdoptionV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/⌨️command/🟦️.ts"),{casAreasOfWorkspaceV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/📂️areas/🟦️.ts"),{measureCasPartitionV1}=await import("./m141.ts"),{casRootV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🗃️store/🟦️.ts"),home=casHomeOfV1(context.environment);
 if(home===undefined)return undefined;
 const sizes=await loadCacheSizesV1(context.workspace,ledger),records={...sizes.records};
 for(const [id,record] of Object.entries(sizeUpdates)){if(record===null)delete records[id];else records[id]=record;}
 const external=cacheSizeChargeV1(ledger,{...sizes,records});
 const root=casRootV1(context.environment,process.platform,home),adoption=await adoptCasV1({root,places:casPlacesOfWorkspaceV1(context.workspace),signal:ports.signal,dryRun:parsed.dryRun}),partition=measureCasPartitionV1(root),{policy}=await casJudgementV1(root,partition),result=await collectCasV1({root,policy,areas:await casAreasOfWorkspaceV1(context.workspace,home),externalBytes:external,partition,signal:ports.signal,dryRun:parsed.dryRun});
 return{line:formatCasAdoptionV1(adoption,language)+"\n"+formatCasCollectionV1(result,policy,language),result:{adoption,collection:result}};
}

/** 🧺️ Applies the in-process bounds of the machine after the host store: the owner-pool waves, the footprint logs, the read verdicts, the staging and temporary directories of gone owners and the files the replica overwrote, each by its declared age and count; a dry run only reports what would go. A bound that fails is skipped, never the command. @see ../../🌡️host-capacity/🧹️disk-recovery/🧺️bounds/🟦️.ts */
async function collectMachineBoundsOfCommandV1(context:CacheCommandContextV1,language:CacheLanguageV1,parsed:CacheArgumentsV1,ports:CacheRunnerPortsV1):Promise<{lines:readonly string[];freed:Readonly<Record<string,number>>}|undefined>{
 const{homedir,tmpdir}=await import("node:os");
 try{return await collectMachineBoundsV1({workspace:context.workspace,home:context.environment.HOME??(context.environment===process.env?homedir():context.workspace),tmp:context.environment.TMPDIR??(context.environment===process.env?tmpdir():join(context.workspace,".cache","scratch")),uid:process.getuid?.()??0,environment:context.environment,dryRun:parsed.dryRun},language==="de"?"de":"en",ports.signal);}
 catch(error){if(ports.signal.aborted)throw error;return undefined;}
}

/** 🚰️ Binds the graph reclaim to the real retained graph partition, its free space and the two shared scoped recoveries. */
async function graphReclaim(root:string,dryRun:boolean,language:CacheLanguageV1,phaseControl:import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts").ResourceLeaseControl,leases:typeof import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts"),opening:typeof import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"),partitions:typeof import("./m31.ts"),headroom:typeof import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧹️headroom/🟦️.ts")):Promise<string>{
 const{reclaimGraphOptionalV1,graphProducerPublicationsV1,graphStaleBuildJournalsV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🚰️reclaim/🟦️.ts"),{nativeImageSpaceV1}=await import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts"),directory=opening.repositoryLeaseDirectoryV1(root);
 type Image=Awaited<ReturnType<typeof partitions.openRepositoryCachePartitionV1>>;
 const exclusive=async(resource:string)=>{try{return await leases.acquireResourceLease({directory,resource,mode:"exclusive",signal:phaseControl.signal,control:phaseControl,timeoutMs:0});}catch(error){if(/timed out/iu.test(String((error as Error).message)))return undefined;throw error;}};
 return reclaimGraphOptionalV1(root,cacheLedgerV1(),dryRun,language,{
  exclusive,
  exists:()=>{const graph=repositoryCacheBudgetV1(root).partitions.graph.directory;return existsSync(join(graph,nativeStorageBackendOfDirectoryV1(graph).backingFilename));},open:()=>partitions.openRepositoryCachePartitionV1(root,"graph",phaseControl),
  supersede:async(image,dryRun)=>{const scan=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),{buildGraphWriterResourceV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🔒️writer/🟨️.mjs");return scan.supersedeBuildGraphObservationBlocksV1((image as Image).root,{lease:(kind,identity)=>exclusive(buildGraphWriterResourceV1(root,kind,identity))},{cancelled:()=>phaseControl.signal.aborted,progress:()=>{}},{dryRun});},
  index:async image=>{const scan=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),{buildGraphWriterResourceV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🔒️writer/🟨️.mjs"),{resolve}=await import("node:path"),imageRoot=(image as Image).root;return scan.indexBuildGraphMembersV1(imageRoot,{lease:(kind,identity)=>exclusive(kind==="canonical"?"repository-graph-facts:"+resolve(root):buildGraphWriterResourceV1(root,kind,identity)),read:scan.closureReadChildPortV1(imageRoot,phaseControl)},{cancelled:()=>phaseControl.signal.aborted,progress:()=>{}});},
  closures:async(image,dryRun)=>{const scan=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),{buildGraphWriterResourceV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🔒️writer/🟨️.mjs"),{resolve}=await import("node:path"),imageRoot=(image as Image).root;const resourceOf=(kind:"selection"|"dataset"|"canonical",identity:string)=>kind==="canonical"?"repository-graph-facts:"+resolve(root):buildGraphWriterResourceV1(root,kind,identity),{randomBytes}=await import("node:crypto");return scan.supersedeBuildGraphClosuresV1(imageRoot,{lease:(kind,identity)=>exclusive(resourceOf(kind,identity)),queue:async(kind,identity)=>{try{return await leases.acquireQueuedResourceLease({directory,resource:resourceOf(kind,identity),mode:"exclusive",owner:randomBytes(8).toString("hex"),signal:phaseControl.signal,control:phaseControl,timeoutMs:CACHE_GC_LIMITS_V1.graphLeaseWaitMilliseconds});}catch(error){if(/timed out/iu.test(String((error as Error).message)))return undefined;throw error;}},read:scan.closureReadChildPortV1(imageRoot,phaseControl)},{cancelled:()=>phaseControl.signal.aborted,progress:()=>{}},{dryRun});},
  closureStores:async image=>{const{readdir}=await import("node:fs/promises"),{join}=await import("node:path"),{collectClosureStoreV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🧹️retention/🟨️.mjs"),{INFERENCE_LIMITS_V1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧬️schema/🟨️.mjs"),base=join((image as Image).root,"inference","selections"),total={stores:0,entries:0,layers:0,values:0,kept:0,bytes:0,graceMilliseconds:INFERENCE_LIMITS_V1.closureStoreGraceMilliseconds,cancelled:false};for(const id of await readdir(base).catch(()=>[] as string[])){const report=await collectClosureStoreV1({directory:join(base,id,"ce"),graceMilliseconds:INFERENCE_LIMITS_V1.closureStoreGraceMilliseconds,dryRun,cancelled:()=>phaseControl.signal.aborted});if(report.cancelled){total.cancelled=true;break;}total.stores++;total.entries+=report.removed!.entries;total.layers+=report.removed!.layers;total.values+=report.removed!.values;total.kept+=report.kept!.entries;total.bytes+=report.bytes!;}return total;},
  publications:async(image,dryRun)=>graphProducerPublicationsV1((image as Image).root,dryRun,phaseControl.signal),
  journals:async(image,dryRun)=>graphStaleBuildJournalsV1((image as Image).root,dryRun,phaseControl.signal),
  lru:async(image,dryRun)=>{const scan=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),{buildGraphWriterResourceV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🔒️writer/🟨️.mjs"),{resolve}=await import("node:path");return scan.retireBuildGraphOptionalGroupsLruV1((image as Image).root,{lease:(kind,identity)=>exclusive(kind==="canonical"?"repository-graph-facts:"+resolve(root):buildGraphWriterResourceV1(root,kind,identity))},{cancelled:()=>phaseControl.signal.aborted,progress:()=>{}},{dryRun});},
  free:async image=>{const space=nativeImageSpaceV1((image as Image).root,(image as Image).filesystemBytes);return space.bavail*space.bsize;},
  selected:(image,request)=>headroom.recoverRepositoryCachePartitionSelectedHeadroomV1(root,image as Image,phaseControl,request),
  optional:(image,request)=>headroom.recoverRepositoryCachePartitionOptionalHeadroomV1(root,image as Image,phaseControl,request)
 });
}

const CACHE_IMAGE_ORDER_V1:readonly RepositoryCachePartitionIdV1[]=Object.freeze(["rust","dependencies","graph","products","tools","diagnostics","nx"]);
/** 🕳️ The images whose areas a selected collection touched, in the order the images are compacted: the blocks that collecting inside an image freed go back to the host after the run, not only after a whole collection; no selection is every image. */
export function cacheSelectedImagesV1(ledger:CacheLedgerV1,only:ReadonlySet<string>|undefined):readonly RepositoryCachePartitionIdV1[]{
 return Object.freeze(CACHE_IMAGE_ORDER_V1.filter(partition=>only===undefined||only.has(partition)||ledger.areas.some(area=>area.partition===partition&&only.has(area.id))));
}

/** 🧭️ Which cargo area answers for the rust image reclaim of one run: the first selected of the areas the image holds (`unit-cache`, `cargo-store`) runs it and every other leaves it to that one, so selecting only `unit-cache` reclaims the image as the whole run does and selecting both never reclaims twice; any other area is not the image's. */
export function cacheCargoRouteV1(id:string,claimed:Set<string>):"reclaim"|"leave"|"other"{
 if(!CARGO_IMAGE_AREAS_V1.includes(id))return"other";
 if(claimed.has("cargo"))return"leave";
 claimed.add("cargo");return"reclaim";
}
const CARGO_IMAGE_AREAS_V1:readonly string[]=Object.freeze(["unit-cache","cargo-store"]);

/** 🌱️ Collects (or, in a dry run, only reports) what the mounted rust image can give back, least recently used first, with the same single-flight reclaim the automatic gate of the Cargo admission runs (`collectRustImageV1`, under the claim it shares); lock-aware (compiler locks, build leases, running builds). It frees what the image needs to reach its free-space target and what its machine quota exceeds (`machine`), whichever is more, the pressure rule measured on the honest available space of the image. */
async function cargoIncrementalReclaim(root:string,dryRun:boolean,language:CacheLanguageV1,ports:CacheRunnerPortsV1,machine:MachinePlanV1|null,reclaimBytes:number):Promise<string>{
 const{existsSync}=await import("node:fs"),{join}=await import("node:path"),ledger=cacheLedgerV1(),area=ledger.areas.find(row=>row.id==="rust")!,directory=cacheAreaDirectoryV1(root,ledger,area),store=directory===null?null:join(directory,"m");
 if(store===null||!existsSync(store))return cacheTextV1(language,"gc.imageAbsent",{id:"cargo-store"});
 const{collectRustImageV1,autoReclaimTextV1,RUST_IMAGE_RECLAIM_POLICY_V1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/♻️auto-reclaim/🟦️.ts"),{unitBudgetBytesV1}=await import("./m73.ts"),{createHonestMeasureV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🟦️.ts"),{tryClaimWithBallastV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🛟️ballast/🟦️.ts"),{UNIT_CACHE_POLICY_V1}=await import("./m60.ts");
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
 const run=()=>collectRustImageV1(store,{dryRun,language,demandBytes:reclaimBytes,quotaBytes,unitBudgetBytes:unitBudgetBytesV1(repositoryCacheBudgetV1(root).partitions.rust.capacityBytes),measure,control,write:line=>{lines.push(line);}});
 if(dryRun){await run();return lines.join("\n");}
 const claim=tryClaimWithBallastV1(join(store,"u",UNIT_CACHE_POLICY_V1.layout.locks),RUST_IMAGE_RECLAIM_POLICY_V1.claim);
 if(!claim)return autoReclaimTextV1("joined",{free:(measure().freeBytes/1024**3).toFixed(1)},language);
 try{await run();}finally{claim.release();}
 return lines.join("\n");
}

/** 🧪️ Retires the per-run test folders whose run has ended (no live task or run reader lease), oldest first, once the diagnostics image is above its high-water mark; a dry run only reports. */
async function testRunsReclaim(root:string,dryRun:boolean,language:CacheLanguageV1,phaseControl:import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts").ResourceLeaseControl,invocation:import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation):Promise<string>{
 const storage=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📦️packages/🟦️typescript/💾️storage/🟦️.ts"),policy=(await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📦️packages/🟦️typescript/💾️storage/🔣️policy/🔣️json/🟦️.ts")).default;
 const outcome=await storage.retainRepositoryTestArtifactsV1(root,invocation,phaseControl,{...policy,version:1},undefined,{dryRun});
 return storage.repositoryTestRetentionReportV1(language,outcome,dryRun);
}

/** 🧶️ Bounds the Nx toolkit generations of the tools image: the newest few stay, the current activation and every generation a live reader holds always stay, the rest is retired oldest first (a limited number per run) inside the whole-image exclusive scope, which never waits for running commands (a busy image is a plain verdict, the next run asks again); a dry run only plans. */
async function nxToolingReclaim(root:string,dryRun:boolean,language:CacheLanguageV1,phaseControl:import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts").ResourceLeaseControl,invocation:import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation,machine:MachinePlanV1|null,selected:boolean):Promise<string>{
 const{runNxToolingStoreBoundV1,censusNxToolingStoreV1,formatNxToolingStoreBoundV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/🎚️store-bound/🏃️run/🟦️.ts"),{probeNxToolingHeldV1,probeNxToolingImageIdleV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/🎚️store-bound/🏃️run/🔌️host/🟦️.ts"),{resolveNxToolingStoreBoundPolicyV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/🎚️store-bound/🟦️.ts"),opening=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"),routing=await import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const area=cacheLedgerV1().areas.find(row=>row.id==="nx-tooling")!,policy=selected?resolveNxToolingStoreBoundPolicyV1(process.env):{...resolveNxToolingStoreBoundPolicyV1({}),idleWaitMs:0},mount=join(root,budgetPolicy.partitions.tools.directory,"m"),leaseDirectory=opening.repositoryLeaseDirectoryV1(root),signal=phaseControl.signal;
 const progress=(stage:string)=>routing.advanceScriptInvocation(invocation,"cache:"+stage,"running"),free=async():Promise<number|null>=>nativeFreeSpaceSyncV1(mount)?.availableBytes??null;
 let pressure:boolean|undefined;
 const leases=await import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts");
 let single:Awaited<ReturnType<typeof leases.acquireResourceLease>>;
 try{single=await leases.acquireResourceLease({directory:leaseDirectory,resource:"repository-nx-tooling-collector:"+root,mode:"exclusive",signal,control:phaseControl,timeoutMs:0});}catch(error){if(/timed out/iu.test(String((error as Error).message)))return cacheTextV1(language,"nxTooling.running");throw error;}
 const pressed=async():Promise<boolean>=>pressure??=((await free())??Infinity)<area.reclaim!.softAvailableBytes||(machine?.stores.find(store=>store.id==="tools")?.excessBytes??0)>0;
 const retire=async(identities:readonly string[],limit:number,onIdentity:(identity:string,index:number,total:number)=>Promise<void>)=>{
  const{withRepositoryCacheStoreMaintenanceV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts"),{retireQuiescentManagedToolingGenerationsV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🧹️retention/📥️physical/🟦️.ts"),request={version:1 as const,mode:"count-bound" as const,identities,limit};
  const scope=(store:Parameters<typeof retireQuiescentManagedToolingGenerationsV1>[1],actual:typeof phaseControl)=>retireQuiescentManagedToolingGenerationsV1(root,store,actual,request,onIdentity);
  try{const result=await withRepositoryCacheStoreMaintenanceV1(root,"tools",invocation,phaseControl,scope);return{retired:result.retired,held:result.held,kept:result.kept};}
  catch(error){if(String((error as Error).message)==="Quiescent pre-pin cache storage admission required")return "busy" as const;throw error;}
 };
 const ports={signal,now:()=>Date.now(),progress,census:()=>withNativeImageSharedReadV1({leaseDirectory,imageDirectory:join(root,budgetPolicy.partitions.tools.directory),signal,timeoutMs:CACHE_GC_LIMITS_V1.imageReadLeaseWaitMilliseconds},()=>censusNxToolingStoreV1(root,mount,{signal,progress})),held:(identity:string)=>probeNxToolingHeldV1(leaseDirectory,identity,signal),pressure:pressed,freeBytes:free,idle:()=>probeNxToolingImageIdleV1(leaseDirectory,join(root,budgetPolicy.partitions.tools.directory),signal),sleep:(milliseconds:number)=>new Promise<void>((done,fail)=>{const timer=setTimeout(done,milliseconds);signal.addEventListener("abort",()=>{clearTimeout(timer);fail(signal.reason);},{once:true});}),...dryRun?{}:{retire}};
 try{return formatNxToolingStoreBoundV1(language,await runNxToolingStoreBoundV1(dryRun,ports,policy)).join("\n");}finally{single.release();}
}

/** 🏗️ Binds the command to the running build CLI: its invocation for progress and cancellation, and the lease directory of the leases partition for the area leases. */
export async function runCacheLedgerV1(root:string,args:readonly string[],invocation:import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts").ScriptInvocation,phaseControl:import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts").ResourceLeaseControl):Promise<void>{
 const routing=await import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),leases=await import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts"),opening=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"),partitions=await import("./m31.ts"),headroom=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧹️headroom/🟦️.ts"),directory=opening.repositoryLeaseDirectoryV1(root);
 const claimed=new Set<string>(),images=createCacheImagesV1({workspace:root,partitions:repositoryResolvedPartitionsV1(root),leaseDirectory:directory,signal:invocation.control.signal,timeoutMs:CACHE_GC_LIMITS_V1.imageReadLeaseWaitMilliseconds});
 const ports:CacheRunnerPortsV1=cacheRunnerPortsV1({
  signal:invocation.control.signal,
  images,
  progress:stage=>routing.advanceScriptInvocation(invocation,"cache:"+stage,"running"),
  exclusive:async resource=>{
   try{return await leases.acquireResourceLease({directory,resource,mode:"exclusive",signal:phaseControl.signal,control:phaseControl,timeoutMs:0});}
   catch(error){if(/timed out/iu.test(String((error as Error).message)))return undefined;throw error;}
  },
  delegate:(owner,id,dryRun,language,context)=>{
   if(owner==="nx-tooling"&&id==="nx-tooling")return nxToolingReclaim(root,dryRun,language,phaseControl,invocation,context?.machine??null,context?.selected??false).catch(error=>{if(invocation.control.signal.aborted)throw error;return "failed: "+String((error as Error).message);});
   if(owner==="graph"&&id==="graph-inference")return routing.withRequestedIssuedResourceControlV1(phaseControl,CACHE_GC_LIMITS_V1.phaseBudgetMilliseconds,control=>graphReclaim(root,dryRun,language,control,leases,opening,partitions,headroom));
   if(owner==="cargo"&&cacheCargoRouteV1(id,claimed)==="reclaim")return cargoIncrementalReclaim(root,dryRun,language,{...ports,signal:phaseControl.signal},context?.machine??null,context?.reclaimBytes??0).catch(error=>{if(phaseControl.signal.aborted)throw error;return "failed: "+String((error as Error).message);});
   if(owner==="test-evidence"&&id==="test-runs")return testRunsReclaim(root,dryRun,language,phaseControl,invocation).catch(error=>"failed: "+String((error as Error).message));
   if(owner==="remote-execution")return import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🟦️.ts").then(module=>module.collectRemoteExecutionForLedgerV1(root,dryRun,phaseControl.signal,id,images)).catch(error=>"failed: "+String((error as Error).message));
   if(owner==="remote-cache")return import("./m88.ts").then(module=>module.collectRemoteCacheForLedgerV1(root,dryRun,phaseControl.signal)).catch(error=>"failed: "+String((error as Error).message));
   return import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔌️backends/🟦️.ts").then(async registry=>registry.buildBackendIdsV1().includes(owner)?routing.withRequestedIssuedResourceControlV1(phaseControl,CACHE_GC_LIMITS_V1.phaseBudgetMilliseconds,async control=>(await(await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔌️backends/🚚️loading/🟦️.ts")).loadBuildBackendV1(owner)).collectCache?.({root,invocation,phase:control,dryRun,signal:control.signal,area:id,language})):undefined);
  }
 });
 const verify=async(control:import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts").MemberScanControlV1)=>{const scan=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),image=await partitions.openRepositoryCachePartitionV1(root,"graph",phaseControl);try{return await scan.verifyBuildGraphMembersDeepV1(image.root,control);}finally{await image.close();}};
 const wholeGc=args[0]==="gc"&&!args.some(arg=>arg==="--area"||arg.startsWith("--area="));
 const dependencyArea=args.some(arg=>arg.startsWith("--area=")&&arg.slice(7).split(",").includes("dependencies")),purgeBunCache=async(dryRun:boolean):Promise<void>=>{
  const{concurrentLeaseResourceV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🟦️.ts"),{purgeJavascriptDependencyBunCacheV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts"),{resolve:resolvePath}=await import("node:path"),store=join(root,...budgetPolicy.partitions.dependencies.directory.split("/"),"m");
  if(!existsSync(join(store,"bun-cache")))return;
  let lease:{release():void|Promise<void>}|null=null;
  try{lease=await leases.acquireResourceLease({directory,resource:concurrentLeaseResourceV1("build",resolvePath(root)),mode:"exclusive",signal:invocation.control.signal,control:phaseControl,timeoutMs:0});}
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
  const{DISK_RECOVERY_POLICY_V1:recoveryPolicy}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🟦️.ts");
  if(process.env[recoveryPolicy.environmentBunCache]==="1")return purgeBunCache(dryRun);
  const{collectUnpinnedDependencyGenerationsV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🟦️.ts"),{concurrentPinResourceV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🟦️.ts"),{resolve:resolvePath}=await import("node:path"),store=join(root,...budgetPolicy.partitions.dependencies.directory.split("/"),"m");
  if(!existsSync(store))return;
  try{
   const result=await withNativeImageSharedReadV1({leaseDirectory:directory,imageDirectory:join(root,...budgetPolicy.partitions.dependencies.directory.split("/")),signal:invocation.control.signal,timeoutMs:CACHE_GC_LIMITS_V1.imageReadLeaseWaitMilliseconds},()=>collectUnpinnedDependencyGenerationsV1(store,{dryRun,signal:invocation.control.signal,...bounded?{maximumMilliseconds:CACHE_GC_LIMITS_V1.idleCompactionMaximumMilliseconds}:{},progress:row=>routing.advanceScriptInvocation(invocation,"cache:dependencies-"+row.phase+"-"+row.done+"-"+row.total+"-"+row.entries,"running"),acquire:async key=>{try{return await leases.acquireResourceLease({directory,resource:concurrentPinResourceV1(resolvePath(root),key),mode:"exclusive",signal:invocation.control.signal,control:phaseControl,timeoutMs:0});}catch(error){if(/timed out/iu.test(String((error as Error).message)))return null;throw error;}}}));
   if(result.refused!==undefined)writeResultLineV1("Dependency generations kept: "+result.refused+" / Abhängigkeits-Generationen behalten: "+result.refused);
   else if(result.retired.length>0||result.finished.length>0){const finished=result.finished.length>0?" and "+(dryRun?"would finish ":"finished ")+result.finished.length+" interrupted removal(s)":"",fertig=result.finished.length>0?" und "+result.finished.length+" unterbrochene Entfernung(en) "+(dryRun?"würden beendet":"beendet"):"";writeResultLineV1((dryRun?"Would retire ":"Retired ")+result.retired.length+" dependency generation(s)"+finished+(result.pressure?" (image under pressure)":"")+" / "+result.retired.length+" Abhängigkeits-Generation(en) "+(dryRun?"würden entfernt":"entfernt")+fertig+(result.pressure?" (Image unter Druck)":""));}
   if(result.more)writeResultLineV1("More dependency generations follow in the next pass / Weitere Abhängigkeits-Generationen folgen im nächsten Durchgang");
  }catch(error){if(invocation.control.signal.aborted)throw error;writeResultLineV1("Dependency generations not collected: "+String((error as Error).message)+" / Abhängigkeits-Generationen nicht gesammelt: "+String((error as Error).message));}
 };
 const idleOnly=args.includes("--idle"),reclaimImages=async(order:readonly RepositoryCachePartitionIdV1[])=>{
  const reclaimDue=(await import("./m35.ts")).repositoryPartitionReclaimDueV1,{createHash}=await import("node:crypto"),{tmpdir}=await import("node:os"),{mkdirSync,readFileSync,writeFileSync}=await import("node:fs"),{compactOnIdleV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛌️idle/🟦️.ts");
  const stamps=join(tmpdir(),"semio-idle-compaction-"+createHash("sha256").update(root).digest("hex").slice(0,16));
  const budgetModule=await import("./m35.ts"),hostBudget=await import("./m25.ts"),executor=await import("./m6.ts"),hostPorts=await import("./m12.ts"),imageUnit=await import("./m8.ts"),quiet=await import("./m13.ts"),{readLeaseReportV1}=await import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📋️status/🟦️.ts"),{dirname:parentOf}=await import("node:path"),{statfsSync}=await import("node:fs"),reserve=machineHostReserveV1(machinePolicyV1(),machineHostTotalBytesV1(root)),drainOf=(partition:string)=>budgetModule.repositoryPartitionDrainMillisecondsV1(root,partition as RepositoryCachePartitionIdV1,reserve);
  const budget=budgetModule.repositoryCacheBudgetV1(root),imagesDirectory=parentOf(budget.partitions.rust.directory),wanted=new Set<string>(order),plan=hostBudget.readHostBudgetPlanV1(imagesDirectory),inScope=(purpose:string)=>wanted.has(hostPorts.hostBudgetPartitionOfV1(purpose)??"");
  const scopedPlan=plan===undefined?undefined:{...plan,actions:plan.actions.filter(action=>inScope(action.purpose)),evictions:plan.evictions.filter(row=>inScope(row.purpose))};
  const homeOfPurpose=(purpose:string)=>budget.partitions[hostPorts.hostBudgetPartitionOfV1(purpose) as RepositoryCachePartitionIdV1].directory;
  const leaseHolders=(()=>{try{return readLeaseReportV1(directory,process.env,Date.now(),0).holders;}catch{return[];}})(),holdersOf=(purpose:string)=>leaseHolders.filter(holder=>holder.resource.includes(homeOfPurpose(purpose))).length;
  const unitBytes=imageUnit.hostBudgetImageUnitBytesV1(process.platform),drains=imageUnit.readHostBudgetDrainsV1(imagesDirectory),holderCounts:Record<string,number>={};
  const reshard=scopedPlan===undefined?undefined:imageUnit.hostBudgetReshardV1({actions:scopedPlan.actions,images:Object.fromEntries(scopedPlan.actions.filter(action=>action.kind==="retire"&&action.fromBytes>unitBytes).map(action=>[action.image,{holders:holderCounts[action.image]=holdersOf(action.purpose),linked:false,usedBytes:0,capacityBytes:action.fromBytes}])),drains,unitBytes,nowMs:Date.now()});
  const scoped=scopedPlan===undefined||reshard===undefined?undefined:imageUnit.hostBudgetReshardPlanV1(scopedPlan,reshard);
  if(args.includes("--dry-run")){
   for(const line of scoped===undefined?hostBudget.hostBudgetNoPlanLinesV1():hostBudget.hostBudgetLinesV1(scoped))writeResultLineV1(line);
   if(reshard!==undefined)for(const line of imageUnit.hostBudgetReshardLinesV1(reshard.rows,holderCounts))writeResultLineV1(line);
   for(const partition of order)if(reclaimDue(root,partition))writeResultLineV1("Would reclaim the host blocks of image "+partition);
   return;
  }
  if(scoped===undefined)for(const line of hostBudget.hostBudgetNoPlanLinesV1())writeResultLineV1(line);
  else{
   if(reshard!==undefined){imageUnit.writeHostBudgetDrainsV1(imagesDirectory,reshard.drains,Date.now());for(const line of imageUnit.hostBudgetReshardLinesV1(reshard.rows,holderCounts))writeResultLineV1(line);}
   const{evictPlannedUnitsV1,measureUnitImagesV1}=await import("./m73.ts"),{requireNativeStorageRootCapabilityV1}=await import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🛂️root-capability/🟦️.ts");
   const homeOf=(purpose:string)=>{const partition=hostPorts.hostBudgetPartitionOfV1(purpose) as RepositoryCachePartitionIdV1;return{partition,directory:budget.partitions[partition].directory,elastic:["graph","rust","products"].includes(partition)};};
   const operations:import("./m12.ts").HostBudgetOperationsV1={
    retire:async purpose=>{
     const home=homeOf(purpose),{partition}=home,holdersNow=()=>{try{return readLeaseReportV1(directory,process.env,Date.now(),0).holders.filter(holder=>holder.resource.includes(home.directory)).map(holder=>({kind:"lease" as const,name:holder.command??holder.resource,pid:holder.pid}));}catch{return[];}};
     const attempt=async()=>{const dismantled=await partitions.dismantleRepositoryPartitionShardsIfQuiescentV1(invocation,phaseControl,partition,drainOf(partition));if(dismantled.status==="busy"||dismantled.status==="partial")return{status:"held" as const,holders:holdersNow()};const outcome=await partitions.regrowElasticImageOutcomeV1(invocation,phaseControl,partition as "graph"|"rust"|"products"|"dependencies",true,undefined,drainOf(partition)),status=outcome==="grown"?"retired":outcome;return{status:status as "held"|"retired"|"refused"|"not-due",holders:status==="held"?holdersNow():[]};};
     const waited=await quiet.waitForQuietRetireV1({image:purpose,directory:imagesDirectory,attempt,now:Date.now,sleep:(milliseconds,signal)=>new Promise<void>(done=>{const timer=setTimeout(done,milliseconds);signal?.addEventListener("abort",()=>{clearTimeout(timer);done();},{once:true});}),signal:invocation.control.signal,announce:(kind,parameters)=>writeResultLineV1(quiet.quietLineV1(kind,parameters,"en")+" / "+quiet.quietLineV1(kind,parameters,"de")),progress:(done,total)=>routing.advanceScriptInvocation(invocation,"cache:quiet-"+purpose+"-"+Math.floor(done/1000)+"-"+Math.floor(total/1000),"running")});
     return waited.kind==="timed-out"||waited.kind==="cancelled"?"held":waited.kind;
    },
    grow:async purpose=>{const home=homeOf(purpose);return home.elastic?partitions.growElasticImageInPlaceV1(root,phaseControl,home.partition as "graph"|"rust"|"products",home.directory):false;},
    record:(purpose,_image,bytes)=>{const home=homeOf(purpose);if(home.elastic)budgetModule.writeElasticGrowthV1(home.directory,bytes);},
    evict:(purpose,limits)=>{if(purpose!=="r")return undefined;const store=join(budget.partitions.rust.directory,"m"),draining=imageUnit.hostBudgetImageDrainingV1(reshard?.drains??{},"r");return evictPlannedUnitsV1(store,scoped.evictions,limits.cycleBytes,{signal:invocation.control.signal,...draining?{drain:(images=>(path:string)=>(images?.of(path)??"home")==="home")(measureUnitImagesV1(store))}:{}});},
   };
   const result=await executor.executeHostBudgetPlanV1(scoped,hostPorts.createHostBudgetPortsV1({imagesDirectory,operations,stageRunning:()=>false,hostFreeBytes:()=>{const free=statfsSync(imagesDirectory);return free.bavail*free.bsize;},allowed:purpose=>{try{requireNativeStorageRootCapabilityV1(homeOf(purpose).directory,"host-budget:"+purpose);return true;}catch{return false;}},signal:invocation.control.signal,progress:(done,total)=>routing.advanceScriptInvocation(invocation,"cache:budget-"+done+"-"+total,"running")}));
   for(const line of executor.hostBudgetExecutionLinesV1(result))writeResultLineV1(line);
  }
  const{refreshStaleImageIfQuiescentV1}=await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🔄️refresh/🟦️.ts"),{repositoryCacheBudgetV1}=await import("./m35.ts");
  for(const partition of order){
   const declared=repositoryCacheBudgetV1(root).partitions[partition];if(declared===undefined)continue;
   const refreshed=await refreshStaleImageIfQuiescentV1({directory:declared.directory,leaseDirectory:directory,control:phaseControl}).catch(error=>{if(invocation.control.signal.aborted)throw error;writeResultLineV1("Image "+partition+" not refreshed: "+String((error as Error).message)+" / Image "+partition+" nicht aufgefrischt: "+String((error as Error).message));return undefined;});
   if(refreshed?.outcome==="refreshed")writeResultLineV1("Refreshed the available space of image "+partition+": "+(refreshed.beforeAvailableBytes===undefined?"?":formatCacheBytesV1(refreshed.beforeAvailableBytes))+" -> "+(refreshed.afterAvailableBytes===undefined?"?":formatCacheBytesV1(refreshed.afterAvailableBytes))+(refreshed.cured?"":" (still stale)")+" / Verfügbarer Platz von Image "+partition+" aufgefrischt"+(refreshed.cured?"":" (weiterhin veraltet)"));
  }
  const results=await compactOnIdleV1({partitions:order,minimumIntervalMilliseconds:idleOnly?CACHE_GC_LIMITS_V1.idleCompactionIntervalMilliseconds:0,maximumMilliseconds:CACHE_GC_LIMITS_V1.idleCompactionMaximumMilliseconds,signal:invocation.control.signal,ports:{
   now:Date.now,due:partition=>reclaimDue(root,partition as RepositoryCachePartitionIdV1),
   lastAt:partition=>{try{return (JSON.parse(readFileSync(join(stamps,partition+".json"),"utf8")) as {at:number}).at;}catch{return undefined;}},
   stamp:(partition,at)=>{try{mkdirSync(stamps,{recursive:true});writeFileSync(join(stamps,partition+".json"),JSON.stringify({at}));}catch{}},
   reclaim:async partition=>{
    const outcome=await partitions.reclaimImageIfQuiescentV1(invocation,phaseControl,partition as RepositoryCachePartitionIdV1,(done,total)=>routing.advanceScriptInvocation(invocation,"cache:reclaim-"+partition+"-"+done+"-"+total,"running"));
    return outcome.outcome==="skipped"?{outcome:"skipped",reason:outcome.reason}:{outcome:"reclaimed",beforeBytes:outcome.beforeBytes,afterBytes:outcome.afterBytes};
   }}});
  for(const row of results){
   if(row.result==="compacted")writeResultLineV1("Reclaimed image "+row.partition+": "+formatCacheBytesV1(row.beforeBytes!)+" -> "+formatCacheBytesV1(row.afterBytes!)+" on the host");
   else if(row.result==="busy"||row.result==="failed")writeResultLineV1("Image "+row.partition+" not compacted: "+(row.message??row.result)+" / Image "+row.partition+" nicht verdichtet: "+(row.message??row.result));
  }
 };
 const retireIdle=async():Promise<void>=>{
  const signal=invocation.control.signal;
  await import("../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🟦️.ts").then(async module=>writeResultLineV1("Remote execution worker home: "+await module.collectRemoteExecutionForLedgerV1(root,false,signal,"remote-execution-worker",images)),()=>undefined).catch(()=>undefined);
  await images.settle();
  const registry=await import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🧭️order/🗂️registry/🟦️.ts"),order=await import("../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🧭️order/🟦️.ts");
  const pruned=await registry.pruneLeaseRegistryIfDueV1(registry.leaseRegistryRootV1(),order.leaseOrderPolicyV1(process.env),Date.now(),signal).catch(()=>undefined);
  if(pruned!==undefined)writeResultLineV1("Lease registry: removed "+pruned.removedFolders+" folders and "+pruned.removedEntries+" rows"+(pruned.more?" (more follow)":"")+" / Lease-Register: "+pruned.removedFolders+" Ordner und "+pruned.removedEntries+" Zeilen entfernt"+(pruned.more?" (weitere folgen)":""));
 };
 const collectOwners=async(dryRun:boolean):Promise<void>=>{
  const owners=await import("./m17.ts");
  try{
   const result=await owners.collectHostBudgetOwnersV1(root,{now:Date.now,signal,progress:(done,total)=>routing.advanceScriptInvocation(invocation,"cache:owners-"+done+"-"+total,"running")},{dryRun,leaseDirectory:directory});
   for(const line of owners.hostBudgetOwnerLinesV1(result.rows))writeResultLineV1(line);
   if(result.removed.length>0)writeResultLineV1((dryRun?"Would remove ":"Removed ")+result.removed.length+" unowned folders / "+result.removed.length+" herrenlose Ordner "+(dryRun?"würden entfernt":"entfernt"));
   for(const failure of result.failed)writeResultLineV1("Not removed: "+failure.path+": "+failure.message+" / Nicht entfernt: "+failure.path+": "+failure.message);
  }catch(error){if(signal.aborted)throw error;writeResultLineV1("Unowned folders not collected: "+String((error as Error).message)+" / Herrenlose Ordner nicht gesammelt: "+String((error as Error).message));}
 };
 if(idleOnly){await collectDependencies(false,true);await retireIdle();await reclaimImages(["rust","dependencies","graph","products","tools","diagnostics","nx"]);return;}
 if(wholeGc&&!args.includes("--dry-run"))await reclaimImages(["rust"]);
 const code=await runCacheLedgerCommandV1(args,{workspace:root,environment:process.env,write:writeResultLineV1,verify,verifyRemote:async control=>{const command=await import("./m88.ts"),report=await command.verifyRemoteCacheV1({root,environment:process.env,signal:control.signal,progress:async stage=>{await control.progress(stage);}},{repair:control.repair});return {report,text:language=>command.remoteCacheVerifyTextV1(language,report)};},leaseDirectory:directory},ports).finally(()=>images.settle());
 if(code!==0)process.exitCode=code;
 if(invocation.control.signal.aborted||code===130)return;
 if(wholeGc||dependencyArea){await collectDependencies(args.includes("--dry-run"),false);if(wholeGc){await collectOwners(args.includes("--dry-run"));await reclaimImages(CACHE_IMAGE_ORDER_V1);}}
 else if(args[0]==="gc"&&!args.includes("--dry-run"))await reclaimImages(cacheSelectedImagesV1(cacheLedgerV1(),cacheArgumentsV1(args).only));
}
