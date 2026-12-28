import {existsSync,lstatSync,readFileSync,rmSync,writeFileSync,type Stats} from "node:fs";
import {lstat,readdir,realpath} from "node:fs/promises";
import {dirname,join,resolve,sep} from "node:path";
import {REMOTE_OPERATION_POLICY_V1} from "../📐️policy/🟦️.ts";
import custody from "./🔣️.json" with {type:"json"};
import {snapshotLeaseTakeV1} from "../../../../📸️snapshot/🔒️lease/🟦️.ts";
import snapshotPolicy from "../../../../📸️snapshot/🔣️.json" with {type:"json"};
import checkoutSchema from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json" with {type:"json"};
import budget from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import {lstatEachV1} from "../../../../⚡️concurrent-stat/🟦️.ts";
import {CACHE_RUNTIME_V1} from "../../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";

const shortRootPartitions=Object.values(budget.partitions as Readonly<Record<string,Readonly<{directory:string;placement?:string}>>>).filter(row=>row.placement==="short-root").map(row=>row.directory.split("/")[0]!);

/** 🛡️ Keeps source and checkout snapshot namespaces, the short-root partitions of the cache budget policy and the short land source overlays (`o-<12 hex>`, held by a lease under the snapshot store, never by a remote marker) under their own owners. */
export const remoteCleanProtectedNameV1=(name:string):boolean=>[snapshotPolicy.storage.directory,checkoutSchema.definitions.Protocol.const.directory,...shortRootPartitions].some(directory=>name.toLowerCase()===directory.toLowerCase())||new RegExp(custody.shortOverlayPattern,"iu").test(name)||(name.toLowerCase().endsWith(custody.leaseSuffix.toLowerCase())||name.toLowerCase().endsWith(custody.marker.toLowerCase()));

/** 👷️ Names a remote worker overlay or its custody records. */
export const remoteWorkerOverlayNameV1=(name:string):boolean=>name.toLowerCase().startsWith(custody.workerPrefix.toLowerCase());

/** 🔐️ Holds one remote worker overlay until its owner or cleaner releases it. */
export const remoteOverlayClaimV1=(base:string,name:string)=>snapshotLeaseTakeV1(base,name,custody.leaseSuffix,process.pid,false);
/** 🪪️ Marks a worker overlay created under the shared lifetime authority. */
export const remoteOverlayMarkV1=(path:string):void=>writeFileSync(path+custody.marker,custody.markerValue,{flag:"wx"});
/** 🧹️ Retires the custody marker after its overlay is gone. */
export const remoteOverlayUnmarkV1=(path:string):void=>rmSync(path+custody.marker,{force:true});
const remoteOverlayMarkedV1=(path:string):boolean=>{try{const file=path+custody.marker;return lstatSync(file).isFile()&&readFileSync(file,"utf8")===custody.markerValue;}catch{return false;}};

/** 🚧️ Why a folder that may otherwise go has to stay: it is or contains a mount point, parts of it cannot be read, a process holds it open, or that cannot be asked. */
export type RemoteCleanRefusalV1="mounted"|"unreadable"|"open-handle"|"handles-unknown";

/** 🔎️ What is on the device of a folder's parent below the folder: the newest write, the allocated bytes and why it is not one plain tree. */
export type RemoteCleanSurveyV1=Readonly<{newestMs:number;bytes:number;blocked?:"mounted"|"unreadable"}>;

/** 🔎️ Surveys a path without following links or crossing devices; a path on another device than its parent, or holding one, is `mounted`. With `recentMs` the walk ends at the first write younger than that, so only a survey that found none is complete.
 * @see ./🧪️tests/🟦️.ts */
export async function remoteCleanSurveyV1(path:string,options:Readonly<{signal?:AbortSignal;recentMs?:number;device?:(path:string,info:Stats)=>number}>={}):Promise<RemoteCleanSurveyV1>{
 const device=options.device??((_:string,info:Stats)=>info.dev),absent=(error:unknown)=>(error as NodeJS.ErrnoException).code==="ENOENT";
 let newestMs=0,bytes=0,blocked:RemoteCleanSurveyV1["blocked"];
 const answer=():RemoteCleanSurveyV1=>({newestMs,bytes,...blocked===undefined?{}:{blocked}});
 const recent=()=>options.recentMs!==undefined&&Date.now()-newestMs<options.recentMs;
 const visit=(info:Stats)=>{newestMs=Math.max(newestMs,info.mtimeMs);bytes+=info.blocks*512;};
 let first:Stats,own:number;
 try{first=await lstat(path);own=device(path,first);if(own!==device(dirname(path),await lstat(dirname(path))))return{newestMs:first.mtimeMs,bytes,blocked:"mounted"};}
 catch(error){return absent(error)?answer():{newestMs,bytes,blocked:"unreadable"};}
 visit(first);
 const stack=first.isDirectory()?[path]:[];
 while(stack.length>0&&!recent()){
  options.signal?.throwIfAborted();
  const current=stack.pop()!;
  let names:string[];try{names=await readdir(current);}catch(error){if(!absent(error))blocked??="unreadable";continue;}
  for(let from=0;from<names.length&&!recent();from+=CACHE_RUNTIME_V1.checkEvery){
   const paths=names.slice(from,from+CACHE_RUNTIME_V1.checkEvery).map(name=>join(current,name)),infos=await lstatEachV1(paths,CACHE_RUNTIME_V1.statConcurrency);
   options.signal?.throwIfAborted();
   for(const [index,info] of infos.entries()){
    if(info instanceof Error){if(!absent(info))blocked??="unreadable";continue;}
    if(device(paths[index]!,info)!==own){blocked="mounted";continue;}
    visit(info);
    if(info.isDirectory())stack.push(paths[index]!);
   }
  }
 }
 return answer();
}

/** 📜️ The open paths of this machine for one cleanup run: listed once, when the first folder is asked about. */
export type RemoteCleanOpenedV1=()=>Promise<readonly (readonly [number,string])[]|null>;
export function remoteCleanOpenedV1(signal?:AbortSignal):RemoteCleanOpenedV1{
 let listing:ReturnType<RemoteCleanOpenedV1>|undefined;
 return()=>listing??=import("../../../../../🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts").then(module=>module.openPathsV1(signal===undefined?{}:{signal}));
}

/** 🚧️ Why a path must stay: its survey, then the processes that hold something of it open. Windows cannot name holders and refuses the removal of open files itself. */
export async function remoteCleanRefusalV1(path:string,options:Readonly<{signal?:AbortSignal;device?:(path:string,info:Stats)=>number;opened?:RemoteCleanOpenedV1}>={}):Promise<RemoteCleanRefusalV1|undefined>{
 const{blocked}=await remoteCleanSurveyV1(path,options);
 if(blocked!==undefined)return blocked;
 const{openersV1,holdersBelowV1}=await import("../../../../../🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts"),real=await realpath(path).catch(()=>path),listed=await(options.opened??remoteCleanOpenedV1(options.signal))(),held=listed===null?await openersV1(real,options.signal===undefined?{}:{signal:options.signal}):holdersBelowV1(listed,real);
 if(held===null)return process.platform==="win32"?undefined:"handles-unknown";
 return held.length>0?"open-handle":undefined;
}

/** 🗑️ What the store-safe cleanup touches: the folder status of a path (`undefined` when absent), why it must stay and its removal. Tests replace it. */
export type RemoteCleanFilesV1=Readonly<{status(path:string):Readonly<{directory:boolean;symbolicLink:boolean}>|undefined;refusal(path:string,signal?:AbortSignal):Promise<RemoteCleanRefusalV1|undefined>;remove(path:string):void}>;

/** 🗑️ The files of this machine. */
export const REMOTE_CLEAN_FILES_V1:RemoteCleanFilesV1=Object.freeze({
 status:path=>{try{const row=lstatSync(path);return{directory:row.isDirectory(),symbolicLink:row.isSymbolicLink()};}catch{return undefined;}},
 refusal:(path,signal)=>remoteCleanRefusalV1(path,signal===undefined?{}:{signal}),
 remove:path=>{rmSync(path,{recursive:true,force:true});},
});

/** 🧼️ Removes named folders directly below the overlay and clone base of this machine (`<base>/<name>`, a name matching the policy pattern, so never a path): a missing folder, a link, a file, the checkout itself, any folder that holds the checkout or a machine store, a mount point or a folder holding one, and a folder in use is kept with its reason; nothing outside the base is ever touched. The answer lists what was removed and what was kept. */
export async function cleanRemoteRootsV1(input:Readonly<{base:string;checkout:string;stores:readonly string[];names:readonly string[];files?:RemoteCleanFilesV1;dryRun?:boolean;signal?:AbortSignal}>):Promise<Readonly<{removed:readonly string[];kept:readonly Readonly<{name:string;reason:"absent"|"protected"|"name"|RemoteCleanRefusalV1}>[]}>>{
 const opened=remoteCleanOpenedV1(input.signal),files=input.files??{...REMOTE_CLEAN_FILES_V1,refusal:(path:string,signal?:AbortSignal)=>remoteCleanRefusalV1(path,{opened,...signal===undefined?{}:{signal}})},pattern=new RegExp(REMOTE_OPERATION_POLICY_V1.clean.namePattern,"u"),protectedPaths=[input.checkout,...input.stores].map(path=>resolve(path)),removed:string[]=[],kept:{name:string;reason:"absent"|"protected"|"name"|RemoteCleanRefusalV1}[]=[];
 for(const name of [...new Set(input.names)].slice(0,REMOTE_OPERATION_POLICY_V1.clean.maximumNames)){
  if(!pattern.test(name)){kept.push({name,reason:"name"});continue;}
  if(remoteCleanProtectedNameV1(name)){kept.push({name,reason:"protected"});continue;}
  const target=resolve(join(input.base,name)),status=files.status(target);
  if(status===undefined){kept.push({name,reason:"absent"});continue;}
  if(!status.directory||status.symbolicLink||protectedPaths.some(path=>path===target||path.startsWith(target+sep))){kept.push({name,reason:"protected"});continue;}
  const refused=async()=>{const reason=await files.refusal(target,input.signal);if(reason!==undefined)kept.push({name,reason});return reason!==undefined;};
  if(remoteWorkerOverlayNameV1(name)){
   if(!remoteOverlayMarkedV1(target)){kept.push({name,reason:"protected"});continue;}
   if(input.dryRun){if(existsSync(join(input.base,name+custody.leaseSuffix))){kept.push({name,reason:"protected"});continue;}if(!await refused())removed.push(name);continue;}
   const release=await remoteOverlayClaimV1(input.base,name);if(release===undefined){kept.push({name,reason:"protected"});continue;}
   try{if(!remoteOverlayMarkedV1(target)){kept.push({name,reason:"protected"});continue;}if(await refused())continue;files.remove(target);remoteOverlayUnmarkV1(target);removed.push(name);}finally{release();}
  }else{
   const {stageOverlayHolderV1,stageOverlayLockV1,stageOverlayPartsV1}=await import("../../../../🚉️land/🎭️stage-run/🧹️retention/🟦️.ts"),stage=stageOverlayPartsV1(name);
   if(stage!==undefined&&stageOverlayHolderV1(target)!==undefined){kept.push({name,reason:"protected"});continue;}
   let release:(()=>void)|undefined;
   if(stage!==undefined&&!input.dryRun){
    try{release=stageOverlayLockV1(join(input.base,stage.stem));}catch{kept.push({name,reason:"protected"});continue;}
   }
   try{
    if(await refused())continue;
    if(stage!==undefined&&input.dryRun&&stageOverlayHolderV1(target)!==undefined){kept.push({name,reason:"protected"});continue;}
    if(!input.dryRun)files.remove(target);
    removed.push(name);
   }finally{release?.();}
  }
 }
 return Object.freeze({removed,kept});
}
