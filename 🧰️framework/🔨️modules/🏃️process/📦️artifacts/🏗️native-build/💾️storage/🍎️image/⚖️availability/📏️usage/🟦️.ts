import {execFile,spawnSync} from "node:child_process";
import {realpathSync} from "node:fs";
import {nativeImageInformationV1} from "../../📥️information/🟦️.ts";
import diskInfoSchema from "../🧬️schema/🔣️.json" with {type:"json"};
const diskInfo=diskInfoSchema.definitions.DiskInfo.const;
type ImageInformationRunV1=(program:string,args:readonly string[])=>string|undefined;
const runImageInformationV1:ImageInformationRunV1=(program,args)=>{
 const row=spawnSync(program,[...args],{windowsHide:true,encoding:"utf8",timeout:10000,env:{PATH:"/usr/bin:/bin:/usr/sbin:/sbin",LANG:"C",LC_ALL:"C"}});
 return row.status===0?row.stdout:undefined;
};
const mountedApfsFactsV1=(text:string,mountPoint:string):Record<string,unknown>|undefined=>{
 const facts=nativeImageInformationV1(text);
 return (facts[diskInfo.mountPointKey]===mountPoint||facts[diskInfo.mountPointKey]===realpathSync(mountPoint))&&facts[diskInfo.filesystemTypeKey]===diskInfo.darwinFilesystemType?facts:undefined;
};
const usedOfV1=(text:string,mountPoint:string,capacity:number):number|undefined=>{
 const used=mountedApfsFactsV1(text,mountPoint)?.[diskInfo.volumeUsedKey];
 return typeof used==="number"&&Number.isSafeInteger(used)&&used>0&&used<=capacity?used:undefined;
};
/** 🧮️ Measures occupied bytes independently of APFS availability clamped by the hosting filesystem. */
export function nativeImageVolumeUsedBytesSyncV1(mountPoint:string,volume:Readonly<{blocks:number;bfree:number;bsize:number}>,platform:string=process.platform,run:ImageInformationRunV1=runImageInformationV1):number|undefined{
 const capacity=volume.blocks*volume.bsize;
 if(!Number.isSafeInteger(capacity)||capacity<=0)return undefined;
 if(platform!=="darwin"){
  const used=(volume.blocks-volume.bfree)*volume.bsize;
  return Number.isSafeInteger(used)&&used>=0&&used<=capacity?used:undefined;
 }
 try{
  const text=run(diskInfo.infoProgram,[...diskInfo.infoArguments,mountPoint]);
  return text===undefined?undefined:usedOfV1(text,mountPoint,capacity);
 }catch{return undefined;}
}
type ImageInformationRunAsyncV1=(program:string,args:readonly string[],signal?:AbortSignal)=>Promise<string|undefined>;
const runImageInformationAsyncV1:ImageInformationRunAsyncV1=(program,args,signal)=>new Promise(resolve=>{
 try{execFile(program,[...args],{windowsHide:true,encoding:"utf8",timeout:10000,signal,env:{PATH:"/usr/bin:/bin:/usr/sbin:/sbin",LANG:"C",LC_ALL:"C"}},(error,stdout)=>resolve(error===null?stdout:undefined));}catch{resolve(undefined);}
});
/** 🧮️ The same measurement without blocking the event loop: the volume tool runs as a child process, so a caller that asks for many volumes asks them at once and a deadline or a cancellation can still fire while the tool is slow. */
export async function nativeImageVolumeUsedBytesV1(mountPoint:string,volume:Readonly<{blocks:number;bfree:number;bsize:number}>,platform:string=process.platform,run:ImageInformationRunAsyncV1=runImageInformationAsyncV1,signal?:AbortSignal):Promise<number|undefined>{
 const capacity=volume.blocks*volume.bsize;
 if(!Number.isSafeInteger(capacity)||capacity<=0)return undefined;
 if(platform!=="darwin")return nativeImageVolumeUsedBytesSyncV1(mountPoint,volume,platform,()=>undefined);
 try{
  const text=await run(diskInfo.infoProgram,[...diskInfo.infoArguments,mountPoint],signal);
  return text===undefined?undefined:usedOfV1(text,mountPoint,capacity);
 }catch{return undefined;}
}

/** 🔠️ Proves case-sensitive APFS at the exact mounted compiler root using the system volume record. */
export async function nativeImageMountedCaseSensitiveV1(mountPoint:string,signal:AbortSignal,run:ImageInformationRunAsyncV1=runImageInformationAsyncV1):Promise<boolean>{
 signal.throwIfAborted();
 const text=await run(diskInfo.infoProgram,[...diskInfo.infoArguments,mountPoint],signal);
 signal.throwIfAborted();
 return text!==undefined&&mountedApfsFactsV1(text,mountPoint)?.[diskInfo.filesystemNameKey]===diskInfo.darwinCaseSensitiveFilesystemName;
}
