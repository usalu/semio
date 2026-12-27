import {lstat,readdir,rm} from "node:fs/promises";
import {join} from "node:path";
import policy from "../../../../📸️snapshot/🔣️.json" with {type:"json"};
import {snapshotLeaseOwnerV1,snapshotLeaseTakeV1} from "../../../../📸️snapshot/🔒️lease/🟦️.ts";
import {snapshotLaneReadersV1} from "../../../../📸️snapshot/👁️lane-readers/🟦️.ts";

type Ports=Readonly<{owner:(base:string,name:string)=>boolean;claim:(base:string,name:string)=>Promise<(()=>void)|undefined>}>;
const privateName=(name:string)=>/^o-[0-9a-f]{12}$/u.test(name);
export const PRIVATE_OVERLAY_PORTS_V1:Ports=Object.freeze({owner:(base,name)=>snapshotLeaseOwnerV1(join(base,policy.storage.directory),name,policy.storage.lockSuffix)!==undefined||snapshotLaneReadersV1(join(base,policy.storage.directory),name)>0,claim:(base,name)=>snapshotLeaseTakeV1(join(base,policy.storage.directory),name,policy.storage.lockSuffix,process.pid,false)});
/** 🛡️ Avoids walking a private overlay while its owner is alive. */
export function privateOverlayCandidateV1(base:string,name:string,ports:Ports=PRIVATE_OVERLAY_PORTS_V1):boolean{return !privateName(name)||!ports.owner(base,name);}
/** 🔒️ Holds the same snapshot custody across removal, closing the selection-to-deletion race. */
export async function withPrivateOverlayClaimV1<T>(base:string,name:string,ports:Ports,body:()=>Promise<T>):Promise<T|undefined>{if(!privateName(name))return body();const release=await ports.claim(base,name);if(!release)return undefined;try{return await body();}finally{release();}}

/** 🧟️ Removes the private overlays of `base` whose launch is gone: no living owner or reader of the lease, nothing that has it open (`refuse`), and the lease taken for the removal. A launch that ends removes its own overlay, so what this finds was left by a killed one. Answers the bytes freed (a dry run: that would be).
 * @see ./🧪️tests/🟦️.ts */
export async function collectDeadPrivateOverlaysV1(base:string,options:Readonly<{dryRun:boolean;signal?:AbortSignal;size:(path:string)=>Promise<number>;refuse:(path:string)=>Promise<boolean>}>,ports:Ports=PRIVATE_OVERLAY_PORTS_V1):Promise<number>{
 const entries=await readdir(base,{withFileTypes:true}).catch(()=>[]);let freed=0;
 for(const entry of entries){
  options.signal?.throwIfAborted();
  const path=join(base,entry.name);
  if(!entry.isDirectory()||!privateName(entry.name)||ports.owner(base,entry.name)||await options.refuse(path))continue;
  if(options.dryRun){freed+=await options.size(path);continue;}
  await withPrivateOverlayClaimV1(base,entry.name,ports,async()=>{
   if(!(await lstat(path).catch(()=>undefined))?.isDirectory())return;
   const bytes=await options.size(path);await rm(path,{recursive:true,force:true,maxRetries:3});freed+=bytes;
  });
 }
 return freed;
}
