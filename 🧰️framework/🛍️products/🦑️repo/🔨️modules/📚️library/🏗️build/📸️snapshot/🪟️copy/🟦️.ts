import {chmodSync,constants,lstatSync,mkdirSync,readdirSync} from "node:fs";
import {cp} from "node:fs/promises";
import {dirname,join} from "node:path";
import {landCloneTreeV1,requireDisjointCloneRootsV1} from "../../🚉️land/🪟️overlay/🟦️.ts";
import type {SnapshotProgressV1} from "../📈️progress/🟦️.ts";
import {profilePhaseV1} from "../../⏱️profile/🟨️.mjs";

type CopyV1=(source:string,target:string,options:Parameters<typeof cp>[2])=>Promise<void>;
type DirectoryCloneV1=(source:string,target:string)=>Promise<boolean>;
type CopyPortsV1=Readonly<{platform?:string;copy?:CopyV1;progress?:SnapshotProgressV1;directoryClone?:DirectoryCloneV1}>;
/** 🪞️ Clones a whole directory with the one `clonefile(2)` call of APFS (copy-on-write for the entire tree, atomic: the target exists complete or not at all), through the runtime's own foreign-function layer and the system library. `false` when the platform, the volume or the runtime cannot (the caller then clones entry by entry). Measured on this host under load 50: 13.5 s for 197,867 entries against 316 s for `cp -cR`. */
export async function snapshotCloneDirectoryNativeV1(source:string,target:string):Promise<boolean>{
 if(process.platform!=="darwin")return false;
 try{
  const {dlopen,FFIType,ptr}=await import("bun:ffi"),library=dlopen("/usr/lib/libSystem.B.dylib",{clonefile:{args:[FFIType.ptr,FFIType.ptr,FFIType.u32],returns:FFIType.i32}}),CLONE_NOFOLLOW=1;
  const from=Buffer.from(source+"\0"),to=Buffer.from(target+"\0");
  const status=library.symbols.clonefile(ptr(from),ptr(to),CLONE_NOFOLLOW);library.close();
  return status===0;
 }catch{return false;}
}
/** 🪟️ Clones a disjoint Windows snapshot in bounded top-level partitions; other cases use the normal tree clone. */
export async function snapshotCloneTreeV1(source:string,target:string,signal?:AbortSignal,ports:CopyPortsV1={}):Promise<void>{
 signal?.throwIfAborted();
 requireDisjointCloneRootsV1(source,target);
 const root=lstatSync(source);
 const platform=ports.platform??process.platform;
 if(platform==="darwin"&&root.isDirectory()&&!root.isSymbolicLink()&&lstatSync(target,{throwIfNoEntry:false})===undefined){
  mkdirSync(dirname(target),{recursive:true});
  const cloned=await profilePhaseV1("snapshot.lane.clone.directory",()=>(ports.directoryClone??snapshotCloneDirectoryNativeV1)(source,target));
  signal?.throwIfAborted();
  if(cloned)return;
 }
 if(platform!=="win32")return profilePhaseV1("snapshot.lane.clone.entries",()=>landCloneTreeV1(source,target,signal,ports.platform));
 if(!root.isDirectory()||root.isSymbolicLink()||lstatSync(target,{throwIfNoEntry:false})!==undefined||!lstatSync(dirname(target),{throwIfNoEntry:false})?.isDirectory())return landCloneTreeV1(source,target,signal,"win32");
 const names=readdirSync(source),copy=ports.copy??cp;
 mkdirSync(target,{mode:root.mode});
 let next=0,failed=false,error:unknown;
 const worker=async()=>{
  while(!failed){
   try{
    signal?.throwIfAborted();
    const name=names[next++];if(name===undefined)return;
    await copy(join(source,name),join(target,name),{recursive:true,mode:constants.COPYFILE_FICLONE,verbatimSymlinks:true,filter:()=>{signal?.throwIfAborted();ports.progress?.(1);return true;}});
   }catch(cause){if(!failed){failed=true;error=cause;}return;}
  }
 };
 await Promise.all(Array.from({length:Math.min(4,names.length)},worker));
 if(failed)throw error;
 signal?.throwIfAborted();
 chmodSync(target,root.mode);
}
