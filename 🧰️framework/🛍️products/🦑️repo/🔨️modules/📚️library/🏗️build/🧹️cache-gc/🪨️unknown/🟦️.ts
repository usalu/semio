import {lstat,open,readdir,realpath,rmdir} from "node:fs/promises";
import {basename,join,sep} from "node:path";
import {requireNativeStorageRootCapabilityV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🛂️root-capability/🟦️.ts";

/** 🫙️ What decides about an unknown entry that may be an empty folder: the mount points of the machine (`undefined` when they cannot be read), the age it needs and whether the run only plans. */
export type EmptyUnknownRuleV1=Readonly<{mounts:readonly string[]|undefined;olderThanMs:number;nowMs:number;dryRun:boolean;maximumFolders?:number;keptDotName?:string}>;

/** 🫙️ Removes an unknown entry only when it is a wholly empty folder tree (no file and no link at any depth), every folder of it older than the age, with no mount point at or below it: `rmdir` from the inside out and never a tree removal, so whatever appears meanwhile stays and the entry is kept. With `keptDotName` (the root-relative name of the entry, below the short root `~/.l`) an entry is kept when any folder of it begins with a dot: saved work and lease custody lie there and may be empty for a moment.
 * @see ../🧪️tests/🫙️empty-folders/🟦️.ts */
export async function removeEmptyUnknownFolderV1(path:string,rule:EmptyUnknownRuleV1):Promise<"removed"|"would-remove"|"kept">{
 const {mounts}=rule;if(mounts===undefined)return"kept";
 const folders=[path],maximum=rule.maximumFolders??10000;
 if(rule.keptDotName?.split("/").some(part=>part.startsWith(".")))return"kept";
 try{
  for(let at=0;at<folders.length;at++){
   const folder=folders[at]!,row=await lstat(folder);
   if(!row.isDirectory()||rule.nowMs-row.mtimeMs<rule.olderThanMs)return"kept";
   for(const entry of await readdir(folder,{withFileTypes:true})){if(!entry.isDirectory()||folders.length>=maximum||rule.keptDotName!==undefined&&basename(entry.name).startsWith("."))return"kept";folders.push(join(folder,entry.name));}
  }
  const real=await realpath(path);
  if(mounts.some(point=>[path,real].some(root=>point===root||point.startsWith(root+sep))))return"kept";
  if(rule.dryRun)return"would-remove";
  requireNativeStorageRootCapabilityV1(path,"delete");
  for(const folder of folders.reverse())await rmdir(folder);
  return"removed";
 }catch{return"kept";}
}

const CACHEDIR_SIGNATURE_V1="Signature: 8a477f597d28d172789f06886806bc55";

/** 🏷️ Whether a folder declares itself as build output: it holds a regular file `CACHEDIR.TAG` that starts with the signature of the specification. @see https://bford.info/cachedir/ */
export async function cacheDirectoryTaggedV1(path:string):Promise<boolean>{
 const file=join(path,"CACHEDIR.TAG");
 try{
  if(!(await lstat(file)).isFile())return false;
  const handle=await open(file,"r");
  try{const bytes=Buffer.alloc(CACHEDIR_SIGNATURE_V1.length),{bytesRead}=await handle.read(bytes,0,bytes.length,0);return bytesRead===bytes.length&&bytes.toString("utf8")===CACHEDIR_SIGNATURE_V1;}finally{await handle.close();}
 }catch{return false;}
}
