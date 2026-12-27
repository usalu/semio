import{requireNativeImageMountPointBareV1}from"../../🌐️platform/📋️contract/📂️mount/🟦️.ts";
import type{NativeImageCommandRunnerV1}from"../🔁️detach/🟦️.ts";
import{requireNativeStorageRootCapabilityV1}from"../../🛂️root-capability/🟦️.ts";
import schema from"../👟️kick/🧬️schema/🔣️.json" with { type: "json" };
import storageSchema from"../../🧬️schema/🔣️.json" with { type: "json" };
import{nativeImageInformationV1,observeNativeImageInventoryV1,type NativeImageInventoryPolicyV1}from"../📥️information/🟦️.ts";
import{refuseProcessV1}from"../../../../../📖️texts/🟦️.ts";
import{NativeImageAttachDeadlineErrorV1}from"../🚪️attach-admission/🟦️.ts";
import{ensureNativeImageVolumeMarkersV1}from"../🤫️silence/🟦️.ts";
import{nativeImageIsAsifV1,probeStorageKitV1,refuseStorageKitWedgedV1}from"../🩺️storagekit/🟦️.ts";
import{nativeImageAttachCommandV1,nativeImageAttachProgramV1}from"../👤️owners/🟦️.ts";
import{nativeImageProgramV1}from"../🛠️hdiutil/🟦️.ts";
import{detachDiskImageAsyncV1,imageRunOfThrowingV1,requireImageDetachedV1}from"../../../../../💿️image-detach/🟦️.ts";
type CommandRunnerV1=NativeImageCommandRunnerV1;
type RecordV1=Record<string,unknown>;
const detachOwn=async(run:CommandRunnerV1,image:string,device:string,force:"never"|"always")=>{const request={image,device,deviceAttachedByCaller:true,force} as const;requireImageDetachedV1(await detachDiskImageAsyncV1(request,{run:imageRunOfThrowingV1((program,args)=>run(program,args))}),request);};
const mechanism=schema.definitions.Protocol.const.mechanisms.darwin,hdiutil=nativeImageProgramV1(mechanism.ownerProgram),list=(value:unknown):RecordV1[]=>Array.isArray(value)?value.filter((row):row is RecordV1=>row!==null&&typeof row==="object"):[];
const fill=(template:readonly string[],values:Readonly<Record<string,string>>):string[]=>template.map(part=>part.replace(/<([A-Za-z]+)>/gu,(_,key)=>values[key]??_));
const imageProtocol=storageSchema.definitions.ImageProtocol.const,rowOf=(run:CommandRunnerV1,image:string):Promise<RecordV1|undefined>=>observeNativeImageInventoryV1(()=>run(hdiutil,[...mechanism.ownerArguments]),information=>list(information.images).find(row=>row[mechanism.imagePathKey]===image),{attempts:imageProtocol.informationAttempts,backoffMilliseconds:imageProtocol.informationBackoffMilliseconds});
/** 🧽️ Deletes every sibling volume `semio-trim` that a killed in-place kick left in the containers of an image: the image attaches without a mount (a volume of a failed attach never mounts), each container is listed through `diskutil apfs list` and the sibling volumes are deleted, and an image that this call attached, or that holds no mount, is detached again. Returns whether a volume was deleted; an image that is mounted is never touched, its sibling volume may belong to a kick that is running. macOS only; the volume is the kick's own scratch volume and holds nothing.
 * @see ../👟️kick/🟦️.ts */
export async function removeNativeImageSiblingVolumesV1(run:CommandRunnerV1,image:string):Promise<boolean>{
 requireNativeStorageRootCapabilityV1(image,"remove-volumes");let row=await rowOf(run,image),own=false;
 if(row===undefined){await run(nativeImageAttachProgramV1,["image","attach","--noMount","--nobrowse",image]);row=await rowOf(run,image);own=true;}
 if(row===undefined)return false;
 const entities=list(row[mechanism.entitiesKey]),devices=entities.map(entity=>entity[mechanism.entryKey]).filter((value):value is string=>typeof value==="string"&&/^\/dev\/disk[0-9]+$/u.test(value)),mounted=entities.some(entity=>typeof entity["mount-point"]==="string");
 if(mounted)return false;
 let deleted=false;
 try{
  for(const device of devices){
   let containers:RecordV1[]=[];try{containers=list(nativeImageInformationV1(await run(mechanism.program,fill(mechanism.listArguments,{container:device.slice(5)})))[mechanism.containersKey]);}catch{continue;}
   for(const volume of containers.flatMap(container=>list(container[mechanism.volumesKey])))if(volume[mechanism.nameKey]===mechanism.volumeName&&typeof volume[mechanism.deviceKey]==="string"){await run(mechanism.program,fill(mechanism.deleteArguments,{device:volume[mechanism.deviceKey] as string}));deleted=true;}
  }
 }finally{if((own||!mounted)&&devices[0]!==undefined)await detachOwn(run,image,devices[0],"never");}
 return deleted;
}
/** 🏚️ Detaches the half-attached image that an attach left behind when it hit its hold bound: the kernel inventory names its devices, a plain detach releases them, and a refusal stays unreported because the deadline is the error that matters; no second attach is started, so the wedge that hung the first one is not asked again.
 * @see ../🚪️attach-admission/🟦️.ts */
export async function detachStrandedNativeImageV1(run:CommandRunnerV1,image:string):Promise<boolean>{
 try{
  const row=await rowOf(run,image),device=list(row?.[mechanism.entitiesKey]).map(entity=>entity[mechanism.entryKey]).find((value):value is string=>typeof value==="string"&&/^\/dev\/disk[0-9]+$/u.test(value));
  if(device===undefined)return false;
  await detachOwn(run,image,device,"never");return true;
 }catch{return false;}
}
/** 🏷️ The typed cause of one failed attach, the same three codes as the fixed images of a worktree (`attach-timeout`, `attach-busy`, `attach-refused`): the hold bound of the slot, a busy text of the system program or anything else. */
export type NativeImageAttachCodeV1="attach-timeout"|"attach-busy"|"attach-refused";
export const nativeImageAttachCodeV1=(error:unknown):NativeImageAttachCodeV1=>error instanceof NativeImageAttachDeadlineErrorV1?"attach-timeout":imageProtocol.attachBusyTexts.some((text:string)=>String((error as Error)?.message??error).includes(text))?"attach-busy":"attach-refused";
/** 🔌️ What the retry loop waits and asks of the host, injectable for a test. */
export type NativeImageAttachPortsV1=Readonly<{sleep(milliseconds:number):Promise<void>;alive(pid:number):boolean;storageKit?:(run:CommandRunnerV1)=>Promise<"healthy"|"wedged">;markers?:(root:string)=>unknown}>;
const systemPorts:NativeImageAttachPortsV1={sleep:milliseconds=>new Promise(done=>{setTimeout(done,milliseconds);}),alive:pid=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}}};
/** 🧲️ Whether the image is attached at `root` now: an attach that hit its bound or reported a failure but finished late counts as attached. */
async function attachedAtRootV1(run:CommandRunnerV1,root:string,image:string):Promise<boolean>{
 try{return list((await rowOf(run,image))?.[mechanism.entitiesKey]).some(entity=>entity["mount-point"]===root);}catch{return false;}
}
/** 🧹️ Force-detaches every attachment of the image whose owner process (`hdid-pid`) is gone, the stale remains of a killed attach; an attachment of a live owner is never touched. */
export async function detachDeadOwnerNativeImageV1(run:CommandRunnerV1,image:string,alive:(pid:number)=>boolean):Promise<number>{
 let detached=0;
 try{
  const row=await rowOf(run,image),pid=row?.["hdid-pid"],device=list(row?.[mechanism.entitiesKey]).map(entity=>entity[mechanism.entryKey]).find((value):value is string=>typeof value==="string"&&/^\/dev\/disk[0-9]+$/u.test(value));
  if(device!==undefined&&typeof pid==="number"&&Number.isInteger(pid)&&!alive(pid)){await detachOwn(run,image,device,"always");detached++;}
 }catch{}
 return detached;
}
/** 🔗️ Attaches an image at its mount point and recovers from the faults that block it: a sibling volume `semio-trim` of a killed kick is deleted and the attach repeated; an attach that hit the hold bound of its slot (each attempt queues for the machine-wide slot again, and the wait there never counts against the hold) or that the system program refused as busy is repeated with the declared back-off within `attachAttempts` after its stranded or dead-owner attachment was detached; an image found attached at its root after a failed attempt counts as attached; the last failure is the typed refusal `nativeBuild.image-attach-failed` that names the code (the hold bound stays {@link NativeImageAttachDeadlineErrorV1} as the cause). While the StorageKit daemon does not answer the probe (`🩺️storagekit`) a UDRW image attaches through `hdiutil` at once and an ASIF image, which only `diskutil` attaches, is refused with the typed `nativeBuild.storagekit-wedged` naming the remedy. After a diskutil attach hit its bound the later attempts use `hdiutil attach` (`attachFallback*` of the protocol): `diskutil` asks the storagekit daemon for a synchronous roster of all disks before it does anything, even for `--help`, so it hangs while that daemon is saturated, whereas `hdiutil` talks to the disk image stack directly and attached the same image in about a second; the fallback gives up the UNMAP forwarding of the attach, which the next reclaim cycle through `diskutil` restores. The image protocol of the storage schema declares the numbers; the fixed images of a worktree use the same codes and numbers (`🖼️fixed-images`).
 * @see ../../../../../../../🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🖼️fixed-images/🟨️.mjs */
export async function attachNativeImageV1(run:CommandRunnerV1,root:string,image:string,given:Partial<NativeImageAttachPortsV1>={}):Promise<string>{
 requireNativeImageMountPointBareV1(root);
 const ports:NativeImageAttachPortsV1={...systemPorts,...given};
 let fallback=false;
 if(await(ports.storageKit??probeStorageKitV1)(run)==="wedged"){if(nativeImageIsAsifV1(image))throw refuseStorageKitWedgedV1(image);fallback=true;}
 const attach=():Promise<string>=>{const command=nativeImageAttachCommandV1(root,image,fallback);return run(command.program,[...command.args]);};
 const once=async():Promise<string>=>{
  try{return await attach();}
  catch(error){
   if(error instanceof NativeImageAttachDeadlineErrorV1)throw error;
   let recovered=false;try{recovered=await removeNativeImageSiblingVolumesV1(run,image);}catch{recovered=false;}
   if(!recovered)throw error;
   return attach();
  }
 };
 const marked=():void=>{(ports.markers??ensureNativeImageVolumeMarkersV1)(root);};
 const attempts:number=imageProtocol.attachAttempts,steps:readonly number[]=imageProtocol.attachBackoffMilliseconds;
 for(let attempt=1;;attempt++){
  try{const output=await once();marked();return output;}
  catch(error){
   const code=nativeImageAttachCodeV1(error);
   if(code==="attach-refused")throw error;
   if(await attachedAtRootV1(run,root,image)){marked();return "";}
   if(code==="attach-timeout"&&!nativeImageIsAsifV1(image))fallback=true;
   if(error instanceof NativeImageAttachDeadlineErrorV1)await detachStrandedNativeImageV1(run,image);
   else await detachDeadOwnerNativeImageV1(run,image,ports.alive);
   if(!imageProtocol.attachRetryableCodes.includes(code)||attempt>=attempts){
    throw refuseProcessV1("refused","nativeBuild.image-attach-failed",{image,code,attempts:attempt,message:String((error as Error)?.message??error).split("\n")[0]!.slice(0,300)},{cause:error});
   }
   await ports.sleep(steps[Math.min(attempt-1,steps.length-1)]!);
  }
 }
}
/** 🧷️ Raised by one kernel inventory that omits an image the host already shows mounted, or lists it twice: the roster of the kernel lags behind an attach that has returned, so the snapshot is torn and the observer reads again. */
export class NativeImageAttachUnlistedErrorV1 extends Error{
 readonly image:string;readonly root:string;readonly listed:number;
 constructor(image:string,root:string,listed:number){super("Torn kernel inventory omits the attached image");this.name="NativeImageAttachUnlistedErrorV1";this.image=image;this.root=root;this.listed=listed;}
}
/** 🧭️ Requires an inventory to list an image that the host already shows mounted at its root exactly once and with that mount point, the one fact an attach that returned guarantees about the mount table; an image that is not mounted has nothing to be listed for. Pure, so the settle of every attach shares one definition. */
export function requireNativeImageAttachListedV1(information:Record<string,unknown>,facts:Readonly<{image:string;root:string;mounted:boolean}>):void{
 if(!facts.mounted)return;
 const rows=list(information[mechanism.imagesKey]).filter(row=>row[mechanism.imagePathKey]===facts.image);
 if(rows.length!==1||!list(rows[0]![mechanism.entitiesKey]).some(entity=>entity["mount-point"]===facts.root))throw new NativeImageAttachUnlistedErrorV1(facts.image,facts.root,rows.length);
}
/** 🔭️ Reads the kernel inventory after an attach until it lists what the host shows mounted: a typed bounded settle of the existing inventory policy (its attempts and backoff), never a sleep of its own, and a lasting omission ends in the bilingual refusal `nativeBuild.image-attach-unlisted` instead of a later identity error. The caller supplies the live mount fact so a failed attach, which mounts nothing, settles at once. */
export async function observeNativeImageAttachedV1(capture:()=>Promise<string>,facts:Readonly<{image:string;root:string;mounted:()=>boolean}>,policy:NativeImageInventoryPolicyV1):Promise<string>{
 try{return await observeNativeImageInventoryV1(capture,(information,text)=>{requireNativeImageAttachListedV1(information,{image:facts.image,root:facts.root,mounted:facts.mounted()});return text;},policy);}
 catch(error){
  const cause=error instanceof Error?error.cause:undefined;
  if(cause instanceof NativeImageAttachUnlistedErrorV1)throw refuseProcessV1("refused","nativeBuild.image-attach-unlisted",{image:cause.image,root:cause.root,listed:cause.listed,attempts:policy.attempts},{cause});
  throw error;
 }
}
