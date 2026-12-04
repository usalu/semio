import {randomBytes} from "node:crypto";
import {mkdirSync,lstatSync,statSync,statfsSync} from "node:fs";
import {join} from "node:path";
import {landOverlayBaseV1} from "../../../../../🏗️build/🚉️land/🟦️.ts";
import {landRemoveOverlayV1} from "../../../../../🏗️build/🚉️land/🪟️overlay/🟦️.ts";
import {readSnapshotPolicyV1} from "../../../../../🏗️build/📸️snapshot/🟦️.ts";
import {snapshotLeaseTakeV1} from "../../../../../🏗️build/📸️snapshot/🔒️lease/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 📏️ Checks finite available volume space before copying a source cut. */
export function sourceOverlaySpaceAllowedV1(free:number,bytes:number,floor:number):boolean{
 return [free,bytes,floor].every(value=>Number.isSafeInteger(value)&&value>=0)&&free>=bytes+floor&&Number.isSafeInteger(bytes+floor);
}

const overlayRandomBytes=6;
const overlayRoot=(base:string,name:string):string=>join(base,name,"w");
/** 📐️ Projects the exact fixed-width private overlay allocation without creating it. */
export function shortLandOverlayProjectedRootV1(workspace:string):string{return overlayRoot(landOverlayBaseV1(workspace),"o-"+"0".repeat(overlayRandomBytes*2));}

/** 🪟️ Holds a short land source workspace and its orphan-sweep lease through cleanup. */
export async function withShortLandSourceOverlayV1<T>(workspace:string,source:string,bytes:number,control:ResourceLeaseControl,body:(root:string)=>Promise<T>):Promise<T>{
 checkResourceLeaseControl(control);
 const base=landOverlayBaseV1(workspace),policy=readSnapshotPolicyV1(),name="o-"+randomBytes(overlayRandomBytes).toString("hex"),leaseBase=join(base,policy.storage.directory),release=await snapshotLeaseTakeV1(leaseBase,name,policy.storage.lockSuffix,process.pid,false);
 if(!release)throw Error("Source overlay lease unavailable");
 let directory="",identity:ReturnType<typeof lstatSync>|undefined,result:T|undefined;const failures:unknown[]=[];
 try{
  mkdirSync(base,{recursive:true});
  const volume=statSync(base),live=statSync(workspace),cut=statSync(source),space=statfsSync(base),free=Number(space.bavail)*Number(space.bsize);
  if(volume.dev!==live.dev||volume.dev!==cut.dev)throw Error("Source overlay must share the source volume");
  if(!sourceOverlaySpaceAllowedV1(free,bytes,schema.definitions.Policy.const.minimumFreeBytes))throw Error("Insufficient source overlay volume space");
  directory=join(base,name);mkdirSync(directory);identity=lstatSync(directory);
  if(!identity.isDirectory()||identity.isSymbolicLink())throw Error("Actual source overlay directory required");
  checkResourceLeaseControl(control);result=await body(overlayRoot(base,name));checkResourceLeaseControl(control);
 }catch(error){failures.push(error);}
 if(identity)try{
  const current=lstatSync(directory);if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==identity.dev||current.ino!==identity.ino)throw Error("Source overlay directory changed before cleanup");
  const failure=await landRemoveOverlayV1(directory);if(failure)throw Error("Source overlay cleanup failed: "+failure);
 }catch(error){failures.push(error);}
 release();
 if(failures.length>1)throw new AggregateError(failures,"Source overlay and cleanup failed");
 if(failures.length)throw failures[0];
 return result as T;
}
