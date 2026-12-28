import { refuseNativeBuildV1 } from "../../../📖️texts/🟦️.ts";
import{closeSync,fsyncSync,lstatSync,mkdtempSync,openSync,rmSync,rmdirSync,writeSync}from"node:fs";
import {nativeStatfsSyncV1} from "../../🌐️platform/📋️contract/📐️statfs/🟦️.ts";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import schema from"./🧬️schema/🔣️.json" with { type: "json" };
import{nativeImageInformationV1}from"../📥️information/🟦️.ts";
import{nativeImageProgramV1}from"../🛠️hdiutil/🟦️.ts";
import{imageRunOfThrowingV1,requireImageDetachedV1,unmountVolumeAsyncV1}from"../../../../../💿️image-detach/🟦️.ts";
import{nativeImageBoundedRunnerV1,nativeImageReclaimDueV1,type NativeImageReclaimRuleV1}from"../♻️reclaim/🧰️support/🟦️.ts";
const protocol=schema.definitions.Protocol.const;
type CommandRunnerV1=(program:string,args:readonly string[],signal?:AbortSignal)=>Promise<string>;
type MechanismV1=Readonly<{kind:string}>;
/** 👟️ The authored protocol of the in-place return of freed blocks.
 * @see ./🧬️schema/🔣️.json */
export const NATIVE_IMAGE_KICK_V1=protocol;
/** 🧭️ Names how an operating system returns freed blocks while the image stays mounted and in use (`sibling-volume` on macOS), or null where the repository has no mounted image (every other platform). */
export function nativeImageKickMechanismV1(platform:string):MechanismV1|null{return(protocol.mechanisms as Record<string,MechanismV1>)[platform]??null;}
/** 🧲️ Decides whether an in-place kick is worth its two seconds: the image holds more host blocks than it uses by the reclaim rule (the same floor, ratio and tight-host relief as the offline cycle) and the last kick is at least `minimumIntervalMilliseconds` ago. Pure and language-agnostic. */
export function nativeImageKickDueV1(rule:NativeImageReclaimRuleV1,facts:Readonly<{allocatedBytes:number;usedBytes:number;hostFreeBytes:number;sinceLastKickMilliseconds:number}>,minimumIntervalMilliseconds:number=protocol.minimumIntervalMilliseconds):boolean{
 return facts.sinceLastKickMilliseconds>=minimumIntervalMilliseconds&&nativeImageReclaimDueV1(rule,facts.allocatedBytes,facts.usedBytes,facts.hostFreeBytes);
}
/** 🔌️ Whether the device of a mounted image forwards the trim of its volume to the backing file: `diskutil info` of the mount point reports `SolidState` true only for a device attached through `diskutil image attach`; the device of the legacy `hdiutil attach` stack reports no such key and never returns a freed block, in place or by detach. Pure and language-agnostic. */
export function nativeImageUnmapCapableV1(solidState:unknown):boolean{return solidState===true;}
/** 🚫️ A mounted image whose device cannot unmap: kicking it only wastes a canary, so the kick stops before it creates anything. `code` is `image-legacy-attach`; the texts are bilingual. */
export class NativeImageLegacyAttachErrorV1 extends Error{
 readonly code="image-legacy-attach" as const;readonly image:string;readonly en:string;readonly de:string;
 constructor(image:string){
  const en=nativeImageKickLegacyTextV1("en",{image}),de=nativeImageKickLegacyTextV1("de",{image});
  super(en+" | "+de);this.name="NativeImageLegacyAttachErrorV1";this.image=image;this.en=en;this.de=de;
 }
}
/** 💬️ The bilingual line of an image attached through the legacy stack. */
export function nativeImageKickLegacyTextV1(language:"en"|"de",values:Readonly<{image:string}>):string{return protocol.messages.legacy[language].replace(/\{(\w+)\}/gu,(_,key:string)=>values[key as keyof typeof values]??"");}
/** 🧭️ What one image gets when its freed blocks are given back: `kick` (in place, through the sibling volume), `reattach` (its device cannot unmap: only the exclusive cycle that attaches it again through `diskutil image attach` helps), `not-due` (it holds no material slack or was kicked a moment ago), `backed-off` (its last kick returned nothing), `held` (an exclusive cycle has its lease) or `unmeasured`. */
export type NativeImageGiveBackVerdictV1=typeof protocol.giveBack.verdicts[number];
/** 📋️ The facts of one image the give-back plan reads. */
export type NativeImageGiveBackFactsV1=Readonly<{allocatedBytes:number;usedBytes:number;hostFreeBytes:number;sinceLastKickMilliseconds:number;unmapCapable:boolean;backedOff:boolean;held:boolean;measured:boolean}>;
/** 🧮️ Decides, image by image, how freed blocks go back to the host: unmeasured, then the bloat rule (the same floor, ratio and tight-host relief as every reclaim), then a held lease, then a device that cannot unmap (`reattach`, never `kick`: a canary written into it would stay on the host), then the minimum interval since the last kick, then the back-off of an ineffective one. Pure; the Python oracle of the tests agrees. */
export function nativeImageGiveBackPlanV1(rule:NativeImageReclaimRuleV1,rows:readonly NativeImageGiveBackFactsV1[],minimumIntervalMilliseconds:number=protocol.minimumIntervalMilliseconds):readonly NativeImageGiveBackVerdictV1[]{
 return rows.map(row=>!row.measured?"unmeasured":!nativeImageReclaimDueV1(rule,row.allocatedBytes,row.usedBytes,row.hostFreeBytes)?"not-due":row.held?"held":!row.unmapCapable?"reattach":row.sinceLastKickMilliseconds<minimumIntervalMilliseconds?"not-due":row.backedOff?"backed-off":"kick");
}
/** 🚫️ The sibling volume this run created or took over is no longer the listed one of its own container, so nothing is mounted, unmounted or deleted. `code` is `image-sibling-foreign`; the texts are bilingual. */
export class NativeImageSiblingForeignErrorV1 extends Error{
 readonly code="image-sibling-foreign" as const;readonly device:string;readonly en:string;readonly de:string;
 constructor(image:string,device:string){
  const [en,de]=(["en","de"] as const).map(language=>protocol.messages.foreign[language].replace(/\{(\w+)\}/gu,(_,key:string)=>({image,device}) [key as "image"|"device"]??""));
  super(en+" | "+de);this.name="NativeImageSiblingForeignErrorV1";this.device=device;this.en=en!;this.de=de!;
 }
}
/** 🔌️ Supplies the effects of one kick; `ensure` prepares what the platform needs (macOS: the sibling volume of the container, created online once), `kick` makes the filesystem flush its trim, `allocatedBytes` reads the host blocks of the backing and `dispose` undoes every effect of the cycle, also after a failure. */
export type NativeImageKickPortV1=Readonly<{ensure():Promise<void>;kick():Promise<void>;allocatedBytes():number;dispose():Promise<void>;canary?():Readonly<{bytes:number;allocatedAfterWrite:number}>|undefined}>;
/** 🚦️ Supplies cancellation, progress and the settle sleep to the kick. */
export type NativeImageKickHooksV1=Readonly<{check:()=>void;progress?:(done:number,total:number)=>void;sleep?:(milliseconds:number)=>Promise<void>}>;
/** 📊️ The host allocation before and after one kick, whether it stopped shrinking within the bound and whether the kick provably works: a port with a canary (a test file written and deleted in the sibling volume) is effective when at least `canaryReturnedPercent` of it came back, a port without one when the allocation fell. */
export type NativeImageKickOutcomeV1=Readonly<{beforeBytes:number;afterBytes:number;settled:boolean;effective:boolean;canaryBytes?:number;canaryReturnedBytes?:number}>;
/** 🔢️ How many bytes came back after the canary was written: the sum of every decrease between consecutive allocation samples starting at the allocation right after the write. Builds that keep growing the backing add increases, which this ignores, so a busy image cannot hide the return. Pure and language-agnostic. */
export function nativeImageKickReturnedBytesV1(allocatedAfterWrite:number,samples:readonly number[]):number{let previous=allocatedAfterWrite,returned=0;for(const sample of samples){returned+=Math.max(0,previous-sample);previous=sample;}return returned;}
/** 🔢️ Whether a canary of `bytes` came back: the returned bytes reach the percentage of it. Pure and language-agnostic. */
export function nativeImageKickCanaryReturnedV1(canary:Readonly<{bytes:number}>,returnedBytes:number,percent:number=protocol.canaryReturnedPercent):boolean{return returnedBytes*100>=canary.bytes*percent;}
/** ⏳️ Until when an image whose kick returned nothing is left alone: every kick writes a canary into the image, and an image that cannot unmap keeps those blocks on the host, so the host footprint of such an image grows with each kick. Pure and language-agnostic. */
export function nativeImageKickBackoffUntilV1(nowMs:number,backoffMilliseconds:number=protocol.ineffectiveBackoffMilliseconds):number{return nowMs+backoffMilliseconds;}
/** 💬️ The bilingual line of an image whose kick is ineffective. */
export function nativeImageKickIneffectiveTextV1(language:"en"|"de",values:Readonly<{image:string;returned:string;written:string}>):string{return protocol.messages.ineffective[language].replace(/\{(\w+)\}/gu,(_,key:string)=>values[key as keyof typeof values]??"");}
const pause=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));
const fill=(template:readonly string[],values:Readonly<Record<string,string>>):string[]=>template.map(part=>part.replace(/<([A-Za-z]+)>/gu,(_,key)=>values[key]??_));
/** ⏳️ Polls the host allocation until it is unchanged for `settleStablePolls` polls or `maximumSettleMilliseconds` passed; every sample is appended and the result tells whether it stopped moving. */
async function settle(port:NativeImageKickPortV1,hooks:NativeImageKickHooksV1,sleep:(milliseconds:number)=>Promise<void>,samples:number[]):Promise<boolean>{
 let last=port.allocatedBytes(),stable=0,waited=0;samples.push(last);
 while(stable<protocol.settleStablePolls&&waited<protocol.maximumSettleMilliseconds){
  hooks.check();await sleep(protocol.settlePollMilliseconds);waited+=protocol.settlePollMilliseconds;
  const now=port.allocatedBytes();samples.push(now);stable=now===last?stable+1:0;last=now;
 }
 return stable>=protocol.settleStablePolls;
}
/** 👟️ Returns the blocks the mounted image freed without detaching it, resizing it or touching its busy volume: prepares the platform, kicks, waits until the host allocation stops shrinking, and always disposes. Cancellation is honored between steps and polls; a failure of the kick and of the disposal are both retained. */
export async function kickNativeImageV1(port:NativeImageKickPortV1,hooks:NativeImageKickHooksV1):Promise<NativeImageKickOutcomeV1>{
 const total=protocol.progressSteps,sleep=hooks.sleep??pause,progress=hooks.progress??(()=>{}),failures:unknown[]=[],samples:number[]=[];
 hooks.check();progress(0,total);
 const beforeBytes=port.allocatedBytes();let settled=false;
 try{
  await port.ensure();hooks.check();progress(1,total);
  await port.kick();progress(2,total);
  settled=await settle(port,hooks,sleep,samples);
 }catch(error){failures.push(error);}
 try{await port.dispose();}catch(error){failures.push(error);}
 if(failures.length>1)throw new AggregateError(failures,"Native image kick and disposal failed",{cause:failures[0]});
 if(failures.length===1)throw failures[0];
 progress(total,total);
 if(settled)await settle(port,hooks,sleep,samples);
 const afterBytes=samples[samples.length-1]??port.allocatedBytes(),canary=port.canary?.(),returned=canary===undefined?0:nativeImageKickReturnedBytesV1(canary.allocatedAfterWrite,[...samples,afterBytes]);
 return Object.freeze({beforeBytes,afterBytes,settled,effective:canary===undefined?afterBytes<beforeBytes:nativeImageKickCanaryReturnedV1(canary,returned),...canary===undefined?{}:{canaryBytes:canary.bytes,canaryReturnedBytes:returned}});
}
/** 🍎️ Builds the macOS port: `diskutil info` names the APFS container of the mount point, `diskutil apfs list` finds the sibling volume `semio-trim` and `diskutil apfs addVolume -nomount` creates it online when absent (a container below the minimum size refuses). The kick mounts that sibling at a private scratch mount point and unmounts it: the unmount makes the container flush its trim to the UNMAP-capable image stack while the main volume stays mounted and in use. Disposal unmounts the sibling again (forced: only this cycle ever uses it), deletes it (an image with a second volume cannot be attached at a mount point again: `diskutil image attach --mountPoint` works only for an image with a single mountable entity) and removes the scratch directory. See https://ss64.com/mac/diskutil.html */
export function createNativeImageDarwinKickPortV1(given:Readonly<{image:string;mountPoint:string;run:CommandRunnerV1;cleanupRun?:CommandRunnerV1;allocated?:(image:string)=>number;signal?:AbortSignal;commandMilliseconds?:number}>):NativeImageKickPortV1{
 const mechanism=protocol.mechanisms.darwin,bound=(run:CommandRunnerV1,signal?:AbortSignal)=>nativeImageBoundedRunnerV1(run,{milliseconds:given.commandMilliseconds??protocol.commandMilliseconds,...signal===undefined?{}:{signal}}),run=bound(given.run,given.signal),cleanup=bound(given.cleanupRun??given.run);
 let device:string|undefined,identity:Readonly<{container:string;uuid:unknown}>|undefined,scratch:string|undefined,added:string|undefined,mounted=false,measured:Readonly<{bytes:number;allocatedAfterWrite:number}>|undefined;
const unmount=async(runner:CommandRunnerV1,force:boolean)=>{const request={mount:scratch!,device:"/dev/"+device!,force,byDevice:true} as const;requireImageDetachedV1(await unmountVolumeAsyncV1(request,{run:imageRunOfThrowingV1((program,args)=>runner(program,args))}),{image:given.image,mount:scratch});};
 const allocated=()=>(given.allocated??(image=>lstatSync(image).blocks*512))(given.image);
 const probe=(directory:string)=>{
  if(lstatSync(directory).dev===lstatSync(dirname(directory)).dev)return;
  const room=nativeStatfsSyncV1(dirname(given.image));
  if(Number(room.bavail)*room.bsize<protocol.canaryBytes*protocol.canaryHostFreeMultiplier)return;
  const file=join(directory,protocol.canaryFile),handle=openSync(file,"w");
  try{const chunk=Buffer.alloc(1048576,7);for(let done=0;done<protocol.canaryBytes;done+=chunk.length)writeSync(handle,chunk);fsyncSync(handle);}finally{closeSync(handle);}
  measured=Object.freeze({bytes:protocol.canaryBytes,allocatedAfterWrite:allocated()});
  rmSync(file);const directoryHandle=openSync(directory,"r");try{fsyncSync(directoryHandle);}finally{closeSync(directoryHandle);}
 };
 const siblings=async(runner:CommandRunnerV1,container:string):Promise<readonly Record<string,unknown>[]>=>{
  const containers=nativeImageInformationV1(await runner(mechanism.program,fill(mechanism.listArguments,{container})))[mechanism.containersKey];
  return(Array.isArray(containers)?containers as Record<string,unknown>[]:[]).flatMap(row=>Array.isArray(row[mechanism.volumesKey])?row[mechanism.volumesKey] as Record<string,unknown>[]:[]).filter(volume=>volume[mechanism.nameKey]===mechanism.volumeName&&typeof volume[mechanism.deviceKey]==="string");
 };
 const owns=async(runner:CommandRunnerV1,container:string):Promise<boolean>=>{
  const rows=nativeImageInformationV1(await runner(nativeImageProgramV1(mechanism.ownerProgram),[...mechanism.ownerArguments]))[mechanism.imagesKey],image=(Array.isArray(rows)?rows as Record<string,unknown>[]:[]).find(row=>row[mechanism.imagePathKey]===given.image),entities=image?.[mechanism.entitiesKey];
  return Array.isArray(entities)&&(entities as Record<string,unknown>[]).some(entity=>entity[mechanism.entryKey]==="/dev/"+container);
 };
 const requireOwn=async(runner:CommandRunnerV1)=>{
  if(!await owns(runner,identity!.container)||!(await siblings(runner,identity!.container)).some(volume=>volume[mechanism.deviceKey]===device&&(identity!.uuid===undefined||volume[mechanism.uuidKey]===identity!.uuid)))throw new NativeImageSiblingForeignErrorV1(given.image,device!);
 };
 return Object.freeze({
  async ensure(){
   const information=nativeImageInformationV1(await run(mechanism.program,fill(mechanism.infoArguments,{mountPoint:given.mountPoint}))),container=information[mechanism.containerKey];
   if(!nativeImageUnmapCapableV1(information[mechanism.unmapKey]))throw new NativeImageLegacyAttachErrorV1(given.image);
   if(typeof container!=="string"||!/^disk\d+$/u.test(container))throw refuseNativeBuildV1("invalid","storage.apfs-container-of-required",{mountPoint:String(given.mountPoint)});
   if(!await owns(run,container))throw refuseNativeBuildV1("invalid","storage.apfs-container-does-not-belong-to-the",{container:String(container),image:String(given.image)});
   let found=(await siblings(run,container))[0];
   if(found===undefined){added=container;await run(mechanism.program,fill(mechanism.addArguments,{container,filesystem:mechanism.filesystem,name:mechanism.volumeName}));found=(await siblings(run,container))[0];}
   device=found?.[mechanism.deviceKey] as string|undefined;identity=found&&{container,uuid:found[mechanism.uuidKey]};
   if(device===undefined)throw refuseNativeBuildV1("invalid","storage.sibling-volume-required-in",{volumeName:String(mechanism.volumeName),container:String(container)});
   added=undefined;
  },
  async kick(){
   if(device===undefined)throw refuseNativeBuildV1("invalid","storage.ensured-sibling-volume-required");
   scratch=mkdtempSync(join(tmpdir(),protocol.scratchPrefix));
   await requireOwn(run);
   await run(mechanism.program,fill(mechanism.mountArguments,{scratch,device}));mounted=true;
   try{probe(scratch);}catch{measured=undefined;}
   await requireOwn(run);await unmount(run,false);mounted=false;
  },
  allocatedBytes:allocated,
  canary:()=>measured,
  async dispose(){
   try{
    if(added!==undefined){
     if(await owns(cleanup,added))for(const volume of await siblings(cleanup,added))await cleanup(mechanism.program,fill(mechanism.deleteArguments,{device:volume[mechanism.deviceKey] as string}));
     added=undefined;
    }
    if(mounted&&device!==undefined){await requireOwn(cleanup);await unmount(cleanup,true);mounted=false;}
    if(!mounted&&device!==undefined){await requireOwn(cleanup);await cleanup(mechanism.program,fill(mechanism.deleteArguments,{device}));device=undefined;}
   }
   finally{if(scratch!==undefined&&!mounted){try{rmdirSync(scratch);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}scratch=undefined;}}
  }
 });
}
/** 🔎️ Whether the device that holds a mounted image can unmap (`diskutil info` of its mount point, `SolidState` true); a platform without a kick, a failing tool or an unreadable answer is not capable. */
export async function nativeImageMountUnmapCapableV1(platform:string,mountPoint:string,run:CommandRunnerV1):Promise<boolean>{
 const mechanism=nativeImageKickMechanismV1(platform) as typeof protocol.mechanisms.darwin|null;if(mechanism===null)return false;
 try{return nativeImageUnmapCapableV1(nativeImageInformationV1(await run(mechanism.program,fill(mechanism.infoArguments,{mountPoint})))[mechanism.unmapKey]);}catch{return false;}
}
/** 🧭️ Chooses the port of an operating system for one mounted image: the kick of macOS, null on every platform without a mounted image (the caller falls back to the exclusive drain-window cycle). */
export function createNativeImageKickPortV1(platform:string,options:Readonly<{image:string;mountPoint:string;run:CommandRunnerV1;cleanupRun?:CommandRunnerV1;signal?:AbortSignal;commandMilliseconds?:number}>):NativeImageKickPortV1|null{
 if(platform==="darwin")return createNativeImageDarwinKickPortV1(options);
 return null;
}
