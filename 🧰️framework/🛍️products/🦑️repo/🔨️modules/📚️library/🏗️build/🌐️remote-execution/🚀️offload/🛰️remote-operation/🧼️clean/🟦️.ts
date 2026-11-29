import {lstatSync,rmSync} from "node:fs";
import {join,resolve,sep} from "node:path";
import {REMOTE_OPERATION_POLICY_V1} from "../📐️policy/🟦️.ts";

/** 🗑️ What the store-safe cleanup touches: the folder status of a path (`undefined` when absent) and its removal. Tests replace it. */
export type RemoteCleanFilesV1=Readonly<{status(path:string):Readonly<{directory:boolean;symbolicLink:boolean}>|undefined;remove(path:string):void}>;

/** 🗑️ The files of this machine. */
export const REMOTE_CLEAN_FILES_V1:RemoteCleanFilesV1=Object.freeze({
 status:path=>{try{const row=lstatSync(path);return{directory:row.isDirectory(),symbolicLink:row.isSymbolicLink()};}catch{return undefined;}},
 remove:path=>{rmSync(path,{recursive:true,force:true});},
});

/** 🧼️ Removes named folders directly below the overlay and clone base of this machine (`<base>/<name>`, a name matching the policy pattern, so never a path): a missing folder, a link, a file, the checkout itself or any folder that holds the checkout or a machine store is kept with its reason; nothing outside the base is ever touched. The answer lists what was removed and what was kept. */
export function cleanRemoteRootsV1(input:Readonly<{base:string;checkout:string;stores:readonly string[];names:readonly string[];files?:RemoteCleanFilesV1}>):Readonly<{removed:readonly string[];kept:readonly Readonly<{name:string;reason:"absent"|"protected"|"name"}>[]}>{
 const files=input.files??REMOTE_CLEAN_FILES_V1,pattern=new RegExp(REMOTE_OPERATION_POLICY_V1.clean.namePattern,"u"),protectedPaths=[input.checkout,...input.stores].map(path=>resolve(path)),removed:string[]=[],kept:{name:string;reason:"absent"|"protected"|"name"}[]=[];
 for(const name of [...new Set(input.names)].slice(0,REMOTE_OPERATION_POLICY_V1.clean.maximumNames)){
  if(!pattern.test(name)){kept.push({name,reason:"name"});continue;}
  const target=resolve(join(input.base,name)),status=files.status(target);
  if(status===undefined){kept.push({name,reason:"absent"});continue;}
  if(!status.directory||status.symbolicLink||protectedPaths.some(path=>path===target||path.startsWith(target+sep))){kept.push({name,reason:"protected"});continue;}
  files.remove(target);removed.push(name);
 }
 return Object.freeze({removed,kept});
}
