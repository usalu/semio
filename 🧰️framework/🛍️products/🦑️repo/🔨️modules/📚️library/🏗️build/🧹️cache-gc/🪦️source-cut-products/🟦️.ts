import {existsSync,lstatSync,readdirSync} from "node:fs";
import {rm} from "node:fs/promises";
import {join} from "node:path";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withContainedIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {nativeStorageBackendsV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧭️selection/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1,repositoryPartitionBornV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {withRepositoryCacheStoreMaintenanceV1,type RepositoryCacheMaintenanceV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {formatCacheBytesV1,type CacheLanguageV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const declared=schema.properties.policy.properties,policy={directory:declared.directory.const,digestPattern:new RegExp(declared.digestPattern.const,"u"),minimumAgeMilliseconds:declared.minimumAgeMilliseconds.const,maximumRetiredPerRun:declared.maximumRetiredPerRun.const,collectingOperation:declared.collectingOperation.const,collectingAreas:declared.collectingAreas.const as readonly string[],removeRetries:declared.removeRetries.const,messages:declared.messages.properties},idPattern=new RegExp("^[0-9a-f]{"+checkoutSnapshotIdV1("0".repeat(64)).length+"}$","u");
export type SourceCutProductsReasonV1="foreign"|"live"|"live-unknown"|"young"|"deferred";
export type SourceCutProductsVerdictV1=Readonly<{retire:readonly string[];keep:Readonly<Record<string,SourceCutProductsReasonV1>>}>;

/** 🪦️ Decides which `c/<digest>` directories of the products image belong to source cuts that no longer exist: a name that is no digest stays, an unreadable live set (`null`) keeps everything, a digest whose leading id a live snapshot carries stays, a directory written within the declared age stays, and at most the declared number is retired per run (oldest names first, the rest is deferred). Pure.
 * @see ./🧬️schema/🔣️.json */
export function retiredSourceCutProductsV1(facts:Readonly<{present:readonly Readonly<{name:string;ageMs:number}>[];live:ReadonlySet<string>|null}>):SourceCutProductsVerdictV1{
 const keep:Record<string,SourceCutProductsReasonV1>={},retire:string[]=[];
 for(const row of[...facts.present].sort((left,right)=>left.name<right.name?-1:left.name>right.name?1:0)){
  if(!policy.digestPattern.test(row.name))keep[row.name]="foreign";
  else if(facts.live===null)keep[row.name]="live-unknown";
  else if(facts.live.has(checkoutSnapshotIdV1(row.name)))keep[row.name]="live";
  else if(row.ageMs<policy.minimumAgeMilliseconds)keep[row.name]="young";
  else if(retire.length>=policy.maximumRetiredPerRun)keep[row.name]="deferred";
  else retire.push(row.name);
 }
 return Object.freeze({retire:Object.freeze(retire),keep:Object.freeze(keep)});
}

/** 📸️ The ids of the snapshots that exist for `workspace` (`<short base>/<id>`), or `null` when the snapshot base cannot be read: an unknown live set never retires anything. */
export function liveSourceCutIdsV1(workspace:string,environment:Readonly<Record<string,string|undefined>>=process.env):ReadonlySet<string>|null{
 try{return new Set(readdirSync(checkoutSnapshotBaseV1(workspace,environment)).filter(name=>idPattern.test(name)));}
 catch{return null;}
}

/** 📏️ The bytes below `path` (a directory counts at most `budget.left` directories, an unreadable entry counts nothing). */
export function bytesBelow(path:string,budget:{left:number}):number{
 let total=0;
 try{
  const facts=lstatSync(path);
  if(!facts.isDirectory())return facts.size;
  if(--budget.left<0)return 0;
  for(const name of readdirSync(path))total+=bytesBelow(join(path,name),budget);
 }catch{}
 return total;
}

const text=(language:CacheLanguageV1,id:keyof typeof policy.messages,values:Readonly<Record<string,string|number>>={}):string=>
 Object.entries(values).reduce((line,[key,value])=>line.replaceAll("{"+key+"}",String(value)),policy.messages[id].properties[language].const);

export type SourceCutProductsOutcomeV1=Readonly<{status:"retired"|"wouldRetire"|"none"|"unknown"|"busy"|"failed"|"unreceipted";count:number;bytes:number;reason?:string}>;
export type SourceCutProductsScopeV1="launch"|"admission";
const outcome=(status:SourceCutProductsOutcomeV1["status"],count=0,bytes=0,reason?:string):SourceCutProductsOutcomeV1=>Object.freeze({status,count,bytes,...reason===undefined?{}:{reason}});

/** 🚦️ Reports a held image as busy and unwraps a completed maintenance outcome. */
export function sourceCutMaintenanceOutcomeV1(result:RepositoryCacheMaintenanceV1<SourceCutProductsOutcomeV1>):SourceCutProductsOutcomeV1{return result.acquired?result.value:outcome("busy");}

/** 🧾️ The line of one outcome in one language, empty when nothing was or would be reclaimed (a dry run and an empty directory are silent). Pure.
 * @see ./🧬️schema/🔣️.json */
export function sourceCutProductsNoticeV1(result:SourceCutProductsOutcomeV1,scope:SourceCutProductsScopeV1,language:CacheLanguageV1):string{
 const id=result.status==="retired"?scope==="launch"?"reclaimedLaunch":"reclaimedAdmission":result.status==="busy"||result.status==="unknown"||result.status==="failed"||result.status==="unreceipted"?result.status:undefined;
 return id===undefined?"":text(language,id,{count:result.count,bytes:formatCacheBytesV1(result.bytes),reason:result.reason??""});
}

/** 🗣️ The notice of one outcome in English and German, one line each, empty when it is silent. */
export function sourceCutProductsNoticeBothV1(result:SourceCutProductsOutcomeV1,scope:SourceCutProductsScopeV1):string{
 return(["en","de"] as const).map(language=>sourceCutProductsNoticeV1(result,scope,language)).filter(Boolean).join("\n");
}

/** 🧹️ Retires the dead `c/<digest>` directories below `base` that {@link retiredSourceCutProductsV1} names for `live` (a dry run only counts) and reports the bytes freed; a missing `base` is nothing to retire. The caller owns the maintenance scope of the image.
 * @see ./🧬️schema/🔣️.json */
export async function retireSourceCutProductsInDirectoryV1(base:string,live:ReadonlySet<string>,dryRun:boolean,control?:ResourceLeaseControl,now:number=Date.now(),guard:(path:string)=>string=path=>path):Promise<SourceCutProductsOutcomeV1>{
 let names:string[];
 try{names=readdirSync(base);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return outcome("none");throw error;}
 const verdict=retiredSourceCutProductsV1({live,present:names.map(name=>({name,ageMs:now-lstatSync(join(base,name)).mtimeMs}))});
 if(!verdict.retire.length)return outcome("none");
 if(dryRun)return outcome("wouldRetire",verdict.retire.length);
 let freed=0;
 for(const name of verdict.retire){
  if(control)checkResourceLeaseControl(control);
  const path=guard(join(base,name));
  freed+=bytesBelow(path,{left:1_000_000});
  await rm(path,{recursive:true,force:true,maxRetries:policy.removeRetries});
 }
 return outcome("retired",verdict.retire.length,freed);
}

/** 🧾️ The directory of a products partition that has a backing but no receipt, else `undefined`: opening it is refused, and that refusal fails the whole invocation, so it is asked before the store is entered.
 * @see ./🧬️schema/🔣️.json */
export function unreceiptedProductsDirectoryV1(root:string):string|undefined{
 const directory=repositoryPartitionBaseDirectoryV1(root,"products");
 return !repositoryPartitionBornV1(root,"products")&&nativeStorageBackendsV1.some(row=>existsSync(join(directory,row.backingFilename)))?directory:undefined;
}

/** 🪦️ Retires the products of every dead source cut inside the whole-image maintenance scope of the products image, never the cuts in `protect` (digests) nor any a live snapshot carries; an unreadable live set keeps everything, a partition without a receipt is skipped untouched before any resource loan and a busy image is a plain outcome; a failure inside the maintenance is contained, so it reaches the caller without closing the loan the later steps use.
 * @see ./🧬️schema/🔣️.json */
export async function reclaimDeadSourceCutProductsV1(root:string,dryRun:boolean,protect:readonly string[],phaseControl:ResourceLeaseControl,invocation:ScriptInvocation,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<SourceCutProductsOutcomeV1>{
 const found=liveSourceCutIdsV1(root,environment);
 if(found===null)return outcome("unknown");
 const unreceipted=unreceiptedProductsDirectoryV1(root);
 if(unreceipted!==undefined)return outcome("unreceipted",0,0,unreceipted);
 const live=new Set([...found,...protect.map(checkoutSnapshotIdV1)]);
 const attempt=await withContainedIssuedResourceControlV1(phaseControl,contained=>withRepositoryCacheStoreMaintenanceV1(root,"products",invocation,contained,async(store,control)=>{
  const base=requireNativeStoragePathV1(store.root,join(store.root,policy.directory)),result=await retireSourceCutProductsInDirectoryV1(base,live,dryRun,control,Date.now(),path=>requireNativeStoragePathV1(store.root,path));
  if(result.status==="retired")await store.verify();
  return result;
 }));
 if(attempt.status==="failed")throw attempt.error;
 return sourceCutMaintenanceOutcomeV1(attempt.value);
}

/** 🚀️ Reclaims dead-cut products where a launch is about to write (`launch`: its cut was just created, `admission`: the products storage admission would refuse) and reports the bytes in both languages through `write`; a failure is a notice, never a refusal, and `bytes` of the result tell the caller whether space came free.
 * @see ./🧬️schema/🔣️.json */
export async function reclaimDeadSourceCutProductsForWriterV1(root:string,scope:SourceCutProductsScopeV1,protect:readonly string[],phaseControl:ResourceLeaseControl,invocation:ScriptInvocation,write:(line:string)=>void,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<SourceCutProductsOutcomeV1>{
 let result:SourceCutProductsOutcomeV1;
 try{result=await reclaimDeadSourceCutProductsV1(root,false,protect,phaseControl,invocation,environment);}
 catch(error){
  if(phaseControl.signal.aborted)throw error;
  result=outcome("failed",0,0,String((error as Error)?.message??error).split("\n")[0]);
 }
 const line=sourceCutProductsNoticeBothV1(result,scope);
 if(line)write(line);
 return result;
}

/** 🧹️ Retires the products of every source cut that is gone: the dead cuts of the products image inside the whole-image maintenance scope (a dry run only counts). A busy image is a plain verdict, the next gc asks again.
 * @see ./🧬️schema/🔣️.json */
export async function reclaimSourceCutProductsV1(root:string,dryRun:boolean,language:CacheLanguageV1,phaseControl:ResourceLeaseControl,invocation:ScriptInvocation,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<string>{
 let result:SourceCutProductsOutcomeV1;
 try{result=await reclaimDeadSourceCutProductsV1(root,dryRun,[],phaseControl,invocation,environment);}
 catch(error){
  if(phaseControl.signal.aborted)throw error;
  process.exitCode=1;
  return text(language,"failed",{reason:String((error as Error)?.message??error).split("\n")[0]!});
 }
 switch(result.status){
  case"retired":return text(language,"retired",{count:result.count,bytes:formatCacheBytesV1(result.bytes)});
  case"wouldRetire":return text(language,"wouldRetire",{count:result.count});
  case"unknown":return text(language,"unknown");
  case"busy":return text(language,"busy");
  case"unreceipted":return text(language,"unreceipted",{reason:result.reason!});
  default:return text(language,"none");
 }
}

/** 🧺️ The step of `repo cache gc` that retires dead-cut products: a whole collection does, a selected one when it names one of the declared areas; reported in the named language, else in both, and a failure is a line of the collection, never its end.
 * @see ./🧬️schema/🔣️.json */
type SourceCutCommandV1=Readonly<{operation:string;dryRun:boolean;only?:ReadonlySet<string>;except?:ReadonlySet<string>;language?:string}>;
export async function collectSourceCutProductsForGcV1(command:SourceCutCommandV1,reclaim:(language:CacheLanguageV1,dryRun:boolean)=>Promise<string>,write:(line:string)=>void):Promise<void>{
 if(command.operation!==policy.collectingOperation||!(command.only?policy.collectingAreas.some(area=>command.only!.has(area)):!command.except?.has("products")))return;
 const languages:readonly CacheLanguageV1[]=command.language==="en"||command.language==="de"?[command.language]:["en","de"];
 for(const language of languages){
  try{write(await reclaim(language,command.dryRun));}
  catch(error){write(text(language,"failed",{reason:String((error as Error)?.message??error).split("\n")[0]!}));}
 }
}

/** 🚦️ Parses only the command that owns the source-cut collection postphase. */
export async function collectSourceCutProductsForArgsV1(args:readonly string[],parse:(args:readonly string[])=>SourceCutCommandV1,reclaim:(language:CacheLanguageV1,dryRun:boolean)=>Promise<string>,write:(line:string)=>void):Promise<void>{
 if(args[0]!==policy.collectingOperation)return;
 await collectSourceCutProductsForGcV1(parse(args),reclaim,write);
}
