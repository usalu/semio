import {sleepUnlessAborted} from "../../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {randomBytes} from "node:crypto";
import {constants,copyFileSync,mkdirSync,lstatSync,rmSync,statSync,writeFileSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {join} from "node:path";
import {landOverlayBaseV1} from "../../../../../🏗️build/🚉️land/🏠️overlay-base/🟦️.ts";
import {landRemoveOverlayV1} from "../../../../../🏗️build/🚉️land/🪟️overlay/🟦️.ts";
import snapshotPolicy from "../../../../../🏗️build/📸️snapshot/🔣️.json" with {type:"json"};
import {snapshotLeaseTakeV1} from "../../../../../🏗️build/📸️snapshot/🔒️lease/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import { refuseDevV1 } from "../../../📖️texts/🟦️.ts";

/** 📐️ The expected physical allocation of one overlay and the free space that must remain: a copy-on-write overlay is charged its entry metadata plus the assumed unshared permille of the bytes over the clone floor, any other overlay its full logical bytes over the full floor.
 * @see https://developer.apple.com/documentation/foundation/filemanager/copyitem(at:to:) */
export function sourceOverlayAllocationV1(bytes:number,files:number,cloning:boolean):Readonly<{charge:number;floor:number}>{
 const policy=schema.definitions.Policy.const;
 if(![bytes,files].every(value=>Number.isSafeInteger(value)&&value>=0))throw refuseDevV1("invalid","cut.valid-source-overlay-extent-required");
 if(!cloning)return {charge:bytes,floor:policy.minimumFreeBytes};
 return {charge:files*policy.cloneMetadataBytesPerEntry+Math.ceil(bytes*policy.cloneUnsharedPermille/1000),floor:policy.cloneMinimumFreeBytes};
}

const cloneVolumes=new Map<string,boolean>();
/** 🧬️ Whether one clone source and its overlay directory share a volume that clones files copy-on-write (APFS clonefile, Linux reflink on Btrfs or XFS), proven by cloning a probe file with mandatory cloning; a clone cannot cross volumes, so another device pair, a volume that refuses and Windows are charged as a full copy. Remembered per source and overlay device pair.
 * @see https://nodejs.org/api/fs.html#fscopyfilesrc-dest-mode */
export function sourceOverlayCloningV1(source:string,overlay:string):boolean{
 const from=statSync(source).dev,to=statSync(overlay).dev,key=from+">"+to,known=cloneVolumes.get(key);
 if(known!==undefined)return known;
 let cloning=false;
 if(from===to){
  const probe=join(overlay,".clone-probe-"+randomBytes(6).toString("hex"));
  try{writeFileSync(probe,Buffer.alloc(4096,1),{flag:"wx"});copyFileSync(probe,probe+".c",constants.COPYFILE_FICLONE_FORCE|constants.COPYFILE_EXCL);cloning=true;}catch{}
  finally{rmSync(probe,{force:true});rmSync(probe+".c",{force:true});}
 }
 cloneVolumes.set(key,cloning);
 return cloning;
}

/** 🧭️ Whether a clone source and its overlay directory sit on one device, the only placement where the overlay is a near-zero clone; the live checkout is irrelevant, only the cut is cloned. */
export const sourceOverlayVolumeSharedV1=(source:string,overlay:string,deviceOf:(path:string)=>number|bigint=path=>statSync(path).dev):boolean=>deviceOf(source)===deviceOf(overlay);

/** 📏️ Checks finite available volume space before copying a source cut. */
export function sourceOverlaySpaceAllowedV1(free:number,bytes:number,floor:number):boolean{
 return [free,bytes,floor].every(value=>Number.isSafeInteger(value)&&value>=0)&&free>=bytes+floor&&Number.isSafeInteger(bytes+floor);
}

type OverlaySpaceWaitPortsV1=Readonly<{now:()=>number;measure:()=>Readonly<{free:number;total:number}>;sleep:(milliseconds:number,signal:AbortSignal)=>Promise<void>}>;
type OverlaySpaceWaitPolicyV1=Readonly<{pollMilliseconds:number;maximumMilliseconds:number}>;
/** ⏳️ Waits under issued control for the complete source and reserved floor to be available. */
export async function waitForSourceOverlaySpaceV1(bytes:number,floor:number,control:ResourceLeaseControl,ports:OverlaySpaceWaitPortsV1,policy:OverlaySpaceWaitPolicyV1):Promise<void>{
 if(!Number.isSafeInteger(policy.pollMilliseconds)||policy.pollMilliseconds<1||!Number.isSafeInteger(policy.maximumMilliseconds)||policy.maximumMilliseconds<1||!sourceOverlaySpaceAllowedV1(Number.MAX_SAFE_INTEGER,bytes,floor))throw refuseDevV1("invalid","cut.valid-bounded-source-overlay-space-policy-required");
 const started=ports.now();if(!Number.isFinite(started))throw refuseDevV1("invalid","cut.monotonic-overlay-volume-clock-required");let previous=started;
 for(;;){checkResourceLeaseControl(control);const {free,total}=ports.measure(),now=ports.now();if(!Number.isSafeInteger(free)||free<0||!Number.isSafeInteger(total)||total<0||free>total)throw refuseDevV1("invalid","cut.valid-source-overlay-volume-telemetry-required");if(!Number.isFinite(now)||now<previous)throw refuseDevV1("invalid","cut.monotonic-overlay-volume-clock-required");previous=now;const elapsed=now-started,refusal=()=>refuseDevV1("failed","cut.insufficient-source-overlay-volume-space-bytes-available",{free:String(free),bytes:String(bytes),floor:String(floor)});if(!sourceOverlaySpaceAllowedV1(total,bytes,floor))throw refusal();if(sourceOverlaySpaceAllowedV1(free,bytes,floor))return;if(elapsed>=policy.maximumMilliseconds)throw refusal();await control.publish({resource:`playground:overlay-space:${free}/${bytes+floor}`,mode:"shared",elapsedMs:elapsed});checkResourceLeaseControl(control);await control.yieldContinuation();checkResourceLeaseControl(control);const remaining=control.remainingMilliseconds();await ports.sleep(Math.min(policy.pollMilliseconds,policy.maximumMilliseconds-elapsed,remaining===null?Infinity:Math.max(0,remaining)),control.signal);checkResourceLeaseControl(control);}
}

const overlayRandomBytes=6;
const overlayRoot=(base:string,name:string):string=>join(base,name,"w");
/** 📐️ Projects the exact fixed-width private overlay allocation without creating it. */
export function shortLandOverlayProjectedRootV1(workspace:string):string{return overlayRoot(landOverlayBaseV1(workspace),"o-"+"0".repeat(overlayRandomBytes*2));}

/** 🪟️ Holds a short land source workspace (`extent` is the logical size of the cut; its admission charge follows `sourceOverlayAllocationV1`) and its orphan-sweep lease through cleanup. */
export async function withShortLandSourceOverlayV1<T>(workspace:string,source:string,extent:Readonly<{bytes:number;files:number;additionalBytes?:number;additionalFiles?:number;additionalUniqueSizes?:readonly number[];additionalSourceRoots?:readonly string[]}>,control:ResourceLeaseControl,body:(root:string,placement:Readonly<{mode:"source"|"dedupe"|"full"}>)=>Promise<T>,environment:NodeJS.ProcessEnv=process.env):Promise<T>{
 checkResourceLeaseControl(control);
 const base=landOverlayBaseV1(workspace,environment),policy=snapshotPolicy,name="o-"+randomBytes(overlayRandomBytes).toString("hex"),leaseBase=join(base,policy.storage.directory),release=await snapshotLeaseTakeV1(leaseBase,name,policy.storage.lockSuffix,process.pid,false);
 if(!release)throw refuseDevV1("failed","cut.source-overlay-lease-unavailable");
 let directory="",identity:ReturnType<typeof lstatSync>|undefined,result:T|undefined;const failures:unknown[]=[];
 try{
  mkdirSync(base,{recursive:true});
  if(!sourceOverlayVolumeSharedV1(source,base))throw refuseDevV1("invalid","cut.source-overlay-must-share-the-source-volume");
  const sourceSpace=sourceOverlayAllocationV1(extent.bytes,extent.files,sourceOverlayCloningV1(source,base)),additionalSpace=sourceOverlayAllocationV1(extent.additionalBytes??0,extent.additionalFiles??0,false),mode: "source"|"dedupe"|"full"=extent.additionalUniqueSizes===undefined?"full":extent.additionalSourceRoots!==undefined&&extent.additionalSourceRoots.every(root=>sourceOverlayCloningV1(root,base))?"source":sourceOverlayCloningV1(base,base)?"dedupe":"full",block=Number(nativeStatfsSyncV1(base).bsize),extra=extent.additionalUniqueSizes===undefined?additionalSpace.charge:dependencyOverlayAllocationV1(extent.additionalBytes??0,extent.additionalFiles??0,extent.additionalUniqueSizes,block,mode),charge=sourceSpace.charge+extra,floor=Math.max(sourceSpace.floor,extent.additionalBytes===undefined?0:additionalSpace.floor);
  await waitForSourceOverlaySpaceV1(charge,floor,control,{now:()=>performance.now(),measure:()=>{const space=nativeStatfsSyncV1(base);return {free:Number(space.bavail)*Number(space.bsize),total:Number(space.blocks)*Number(space.bsize)};},sleep:sleepUnlessAborted},{pollMilliseconds:schema.definitions.Policy.const.spaceWaitPollMilliseconds,maximumMilliseconds:schema.definitions.Policy.const.spaceWaitMaximumMilliseconds});
  directory=join(base,name);mkdirSync(directory);identity=lstatSync(directory);
  if(!identity.isDirectory()||identity.isSymbolicLink())throw refuseDevV1("invalid","cut.actual-source-overlay-directory-required");
  checkResourceLeaseControl(control);result=await body(overlayRoot(base,name),Object.freeze({mode}));checkResourceLeaseControl(control);
 }catch(error){failures.push(error);}
 if(identity)try{
  const current=lstatSync(directory);if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==identity.dev||current.ino!==identity.ino)throw refuseDevV1("failed","cut.source-overlay-directory-changed-before-cleanup");
  const failure=await landRemoveOverlayV1(directory);if(failure)throw refuseDevV1("failed","cut.source-overlay-cleanup-failed",{failure:String(failure)});
 }catch(error){failures.push(error);}
 release();
 if(failures.length>1)throw new AggregateError(failures,"Source overlay and cleanup failed");
 if(failures.length)throw failures[0];
 return result as T;
}

/** 📦️ Charges one full destination file per content and mode, clone overhead for duplicates, and metadata for every entry. */
export function dependencyOverlayAllocationV1(bytes:number,entries:number,unique:readonly number[],block:number,mode:"source"|"dedupe"|"full"):number{
 if(!["source","dedupe","full"].includes(mode)||![bytes,entries,block].every(value=>Number.isSafeInteger(value)&&value>=0)||block<1||!Array.isArray(unique)||unique.length>entries||unique.some(value=>!Number.isSafeInteger(value)||value<0))throw refuseDevV1("invalid","cut.valid-source-overlay-extent-required");
 const logical=unique.reduce((sum,value)=>sum+value,0),rounded=unique.reduce((sum,value)=>sum+Math.ceil(value/block)*block,0);
 if(!Number.isSafeInteger(logical)||!Number.isSafeInteger(rounded)||logical>bytes||(bytes>0&&unique.length===0))throw refuseDevV1("invalid","cut.valid-source-overlay-extent-required");
 const policy=schema.definitions.Policy.const,metadata=entries*policy.cloneMetadataBytesPerEntry,charge=mode==="source"?metadata+Math.ceil(bytes*policy.cloneUnsharedPermille/1000):mode==="dedupe"?rounded+metadata+Math.ceil((bytes-logical)*policy.cloneUnsharedPermille/1000):bytes+metadata;
 if(!Number.isSafeInteger(charge))throw refuseDevV1("invalid","cut.valid-source-overlay-extent-required");return charge;
}
