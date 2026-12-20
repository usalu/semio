import {existsSync,lstatSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve,sep} from "node:path";
import {REMOTE_OPERATION_POLICY_V1} from "../📐️policy/🟦️.ts";
import custody from "./🔣️.json" with {type:"json"};
import {snapshotLeaseTakeV1} from "../../../../📸️snapshot/🔒️lease/🟦️.ts";
import snapshotPolicy from "../../../../📸️snapshot/🔣️.json" with {type:"json"};
import checkoutSchema from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json" with {type:"json"};

/** 🛡️ Keeps source and checkout snapshot namespaces and the short land source overlays (`o-<12 hex>`, held by a lease under the snapshot store, never by a remote marker) under their own owners. */
export const remoteCleanProtectedNameV1=(name:string):boolean=>[snapshotPolicy.storage.directory,checkoutSchema.definitions.Protocol.const.directory].some(directory=>name.toLowerCase()===directory.toLowerCase())||new RegExp(custody.shortOverlayPattern,"iu").test(name)||(name.toLowerCase().endsWith(custody.leaseSuffix.toLowerCase())||name.toLowerCase().endsWith(custody.marker.toLowerCase()));

/** 👷️ Names a remote worker overlay or its custody records. */
export const remoteWorkerOverlayNameV1=(name:string):boolean=>name.toLowerCase().startsWith(custody.workerPrefix.toLowerCase());

/** 🔐️ Holds one remote worker overlay until its owner or cleaner releases it. */
export const remoteOverlayClaimV1=(base:string,name:string)=>snapshotLeaseTakeV1(base,name,custody.leaseSuffix,process.pid,false);
/** 🪪️ Marks a worker overlay created under the shared lifetime authority. */
export const remoteOverlayMarkV1=(path:string):void=>writeFileSync(path+custody.marker,custody.markerValue,{flag:"wx"});
/** 🧹️ Retires the custody marker after its overlay is gone. */
export const remoteOverlayUnmarkV1=(path:string):void=>rmSync(path+custody.marker,{force:true});
const remoteOverlayMarkedV1=(path:string):boolean=>{try{const file=path+custody.marker;return lstatSync(file).isFile()&&readFileSync(file,"utf8")===custody.markerValue;}catch{return false;}};

/** 🗑️ What the store-safe cleanup touches: the folder status of a path (`undefined` when absent) and its removal. Tests replace it. */
export type RemoteCleanFilesV1=Readonly<{status(path:string):Readonly<{directory:boolean;symbolicLink:boolean}>|undefined;remove(path:string):void}>;

/** 🗑️ The files of this machine. */
export const REMOTE_CLEAN_FILES_V1:RemoteCleanFilesV1=Object.freeze({
 status:path=>{try{const row=lstatSync(path);return{directory:row.isDirectory(),symbolicLink:row.isSymbolicLink()};}catch{return undefined;}},
 remove:path=>{rmSync(path,{recursive:true,force:true});},
});

/** 🧼️ Removes named folders directly below the overlay and clone base of this machine (`<base>/<name>`, a name matching the policy pattern, so never a path): a missing folder, a link, a file, the checkout itself or any folder that holds the checkout or a machine store is kept with its reason; nothing outside the base is ever touched. The answer lists what was removed and what was kept. */
export async function cleanRemoteRootsV1(input:Readonly<{base:string;checkout:string;stores:readonly string[];names:readonly string[];files?:RemoteCleanFilesV1;dryRun?:boolean}>):Promise<Readonly<{removed:readonly string[];kept:readonly Readonly<{name:string;reason:"absent"|"protected"|"name"}>[]}>>{
 const files=input.files??REMOTE_CLEAN_FILES_V1,pattern=new RegExp(REMOTE_OPERATION_POLICY_V1.clean.namePattern,"u"),protectedPaths=[input.checkout,...input.stores].map(path=>resolve(path)),removed:string[]=[],kept:{name:string;reason:"absent"|"protected"|"name"}[]=[];
 for(const name of [...new Set(input.names)].slice(0,REMOTE_OPERATION_POLICY_V1.clean.maximumNames)){
  if(!pattern.test(name)){kept.push({name,reason:"name"});continue;}
  if(remoteCleanProtectedNameV1(name)){kept.push({name,reason:"protected"});continue;}
  const target=resolve(join(input.base,name)),status=files.status(target);
  if(status===undefined){kept.push({name,reason:"absent"});continue;}
  if(!status.directory||status.symbolicLink||protectedPaths.some(path=>path===target||path.startsWith(target+sep))){kept.push({name,reason:"protected"});continue;}
  if(remoteWorkerOverlayNameV1(name)){
   if(!remoteOverlayMarkedV1(target)){kept.push({name,reason:"protected"});continue;}
   if(input.dryRun){if(existsSync(join(input.base,name+custody.leaseSuffix))){kept.push({name,reason:"protected"});continue;}removed.push(name);continue;}
   const release=await remoteOverlayClaimV1(input.base,name);if(release===undefined){kept.push({name,reason:"protected"});continue;}
   try{if(!remoteOverlayMarkedV1(target)){kept.push({name,reason:"protected"});continue;}files.remove(target);remoteOverlayUnmarkV1(target);removed.push(name);}finally{release();}
  }else{if(!input.dryRun)files.remove(target);removed.push(name);}
 }
 return Object.freeze({removed,kept});
}
