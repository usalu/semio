import { refuseNativeBuildV1 } from "../../../📖️texts/🟦️.ts";
import type{NativeImageCommandRunnerV1}from"../🔁️detach/🟦️.ts";
import imageSchema from"../../🧬️schema/🔣️.json" with { type: "json" };
import sparseSchema from"../🪶️sparse/🧬️schema/🔣️.json" with { type: "json" };
import schema from"./🧬️schema/🔣️.json" with { type: "json" };
import{nativeImageGrowRetryV1,nativeImageSparseAdmissionBytesV1}from"../🪶️sparse/🟦️.ts";
import{createNativeImageBackingProbeV1,nativeImageDetachBusyV1,nativeImageDetachSleepV1,nativeImageHolderCountV1,waitNativeImageBackingFreeV1}from"../🔁️detach/🟦️.ts";
import{detachDiskImageAsyncV1,imageRunOfThrowingV1,requireImageDetachedV1}from"../../../../../💿️image-detach/🟦️.ts";
import{createNativeImageDarwinReclaimPortV1,guardDetachedNativeImageMountV1,nativeImageBoundedRunnerV1,type NativeImageReclaimHooksV1,type NativeImageReclaimPortV1}from"../♻️reclaim/🟦️.ts";
import{invalidateNativeImageRosterV1}from"../📡️roster/🟦️.ts";
import{nativeImageProgramV1}from"../🛠️hdiutil/🟦️.ts";
const protocol=schema.definitions.Protocol.const,image=imageSchema.definitions.ImageProtocol.const,sparse=sparseSchema.definitions.Protocol.const;
type CommandRunnerV1=NativeImageCommandRunnerV1;
/** 📈️ Names the closed protocol of growing an existing image. */
export const NATIVE_IMAGE_GROW_V1=protocol;
/** ⚖️ Decides what one grow does from three numbers: `already` when the image holds at least the target, `host-short` when the host volume cannot hold the whole larger envelope plus the initial extent (`hdiutil resize` refuses any size beyond the free host bytes although the backing stays sparse), else `grow`. Pure and language-agnostic. */
export function nativeImageGrowAdmissionV1(facts:Readonly<{currentBytes:number;targetBytes:number;hostFreeBytes:number|undefined}>):"already"|"grow"|"host-short"{
 if(!Number.isSafeInteger(facts.currentBytes)||!Number.isSafeInteger(facts.targetBytes)||facts.targetBytes%image.unitBytes!==0||facts.targetBytes<image.minimumFilesystemBytes)throw refuseNativeBuildV1("invalid","storage.unit-aligned-native-image-sizes-required");
 if(facts.targetBytes<=facts.currentBytes)return"already";
 return facts.hostFreeBytes!==undefined&&facts.hostFreeBytes<nativeImageSparseAdmissionBytesV1(facts.targetBytes)-facts.currentBytes?"host-short":"grow";
}
/** 🧮️ Builds the closed `hdiutil resize` arguments that stretch the backing of an existing image to `filesystemBytes` without writing a byte. */
export function nativeImageGrowArgumentsV1(filesystemBytes:number,backing:string):readonly string[]{
 if(!Number.isSafeInteger(filesystemBytes)||filesystemBytes%image.unitBytes!==0||filesystemBytes<image.minimumFilesystemBytes)throw refuseNativeBuildV1("invalid","storage.unit-aligned-native-image-size-required");
 return Object.freeze([sparse.growVerb,sparse.growSizeFlag,String(filesystemBytes/image.unitBytes)+sparse.growUnit,backing]);
}
/** 🧾️ Computes the receipt fields a grown image has: the file holds the filesystem plus the trailer, the envelope is the filesystem plus one unit. Pure. */
export function nativeImageGrownReceiptV1(receipt:Readonly<Record<string,unknown>>,filesystemBytes:number):Readonly<Record<string,unknown>>{
 return Object.freeze({...receipt,size:filesystemBytes+protocol.trailerBytes,filesystemBytes,maximumPhysicalBytes:filesystemBytes+image.unitBytes});
}
/** 🚧️ The image is mounted and in use (a process holds a file of it or the kernel refused the unmount): nothing was detached and nothing changed, so a caller treats it as `held`, never as a failure. */
export class NativeImageGrowBusyV1 extends Error{constructor(message:string,options?:{cause?:unknown}){super(message,options);this.name="NativeImageGrowBusyV1";}}
/** 🔌️ Is a reclaim port that can also stretch the backing of its image while it is detached; `holders` counts the processes (other than this one) that hold a file of the mounted image. */
export type NativeImageGrowPortV1=NativeImageReclaimPortV1&Readonly<{resize(filesystemBytes:number):Promise<void>;holders?():Promise<number>}>;
/** 🍎️ Builds the macOS port: the reclaim port (attach through `diskutil`, detach through `hdiutil`) plus `hdiutil resize`, retried while another image operation holds the backing (status 35). */
export function createNativeImageDarwinGrowPortV1(given:Parameters<typeof createNativeImageDarwinReclaimPortV1>[0]):NativeImageGrowPortV1{
 const run:CommandRunnerV1=nativeImageBoundedRunnerV1(given.run,{milliseconds:given.commandMilliseconds,...given.signal===undefined?{}:{signal:given.signal}}),probe:CommandRunnerV1=nativeImageBoundedRunnerV1(given.cleanupRun??given.run,{milliseconds:given.commandMilliseconds}),base=createNativeImageDarwinReclaimPortV1(given);
 return Object.freeze({...base,
  async holders(){if(given.mountPoint===undefined)return 0;return nativeImageHolderCountV1(probe,given.mountPoint);},
  async detach(device:string,phase?:"cleanup"){
   if(phase!==undefined)return base.detach(device,phase);
   try{const request={image:given.image,device,deviceAttachedByCaller:true,force:"never"} as const;requireImageDetachedV1(await detachDiskImageAsyncV1(request,{run:imageRunOfThrowingV1((program,args)=>probe(program,args))}),request);}
   catch(error){if(nativeImageDetachBusyV1(error))throw new NativeImageGrowBusyV1("Image "+given.image+" is busy and stays attached / Image "+given.image+" ist belegt und bleibt angehängt",{cause:error});throw error;}
   guardDetachedNativeImageMountV1(given.mountPoint);
  },
  async resize(filesystemBytes:number){const check=()=>{if(given.signal?.aborted===true)throw given.signal.reason instanceof Error?given.signal.reason:new Error("Cancelled");};await waitNativeImageBackingFreeV1({port:{held:()=>createNativeImageBackingProbeV1({image:given.image,run:probe}).held(),release:()=>createNativeImageBackingProbeV1({image:given.image,run:probe}).release(),now:Date.now,sleep:nativeImageDetachSleepV1(check)},check,image:given.image});await nativeImageGrowRetryV1(async()=>{await run(nativeImageProgramV1(protocol.resizeProgram),[...nativeImageGrowArgumentsV1(filesystemBytes,given.image)]);});}});
}
/** 📊️ Reports the backing size before and after one grow cycle. */
export type NativeImageGrowOutcomeV1=Readonly<{beforeBytes:number;afterBytes:number}>;
/** 📈️ Grows an idle image in place: it detaches the image when attached (a busy image refuses and nothing changes), stretches the backing to `filesystemBytes` without writing a byte, attaches it again (the volume takes the whole size at attach) and leaves it as it found it; the image is always attached again after a failure or a cancellation, so a refused or cancelled grow never leaves the volume away. Progress is reported in four steps, cancellation is honored between them. */
export async function growNativeImageV1(port:NativeImageGrowPortV1,hooks:NativeImageReclaimHooksV1&Readonly<{backingBytes():number}>,filesystemBytes:number):Promise<NativeImageGrowOutcomeV1>{
 const total=protocol.progressSteps,progress=hooks.progress??(()=>{});
 hooks.check();progress(0,total);
 const beforeBytes=hooks.backingBytes(),prior=await port.attachedDevice();
 if(prior!==null&&port.holders!==undefined){let holding=1;try{holding=await port.holders();}catch{}if(holding>0)throw new NativeImageGrowBusyV1("Image is in use by "+holding+" process(es), nothing was detached / Image wird von "+holding+" Prozess(en) benutzt, nichts wurde abgehängt");}
 if(prior!==null){await port.detach(prior);invalidateNativeImageRosterV1();}
 const failures:unknown[]=[];
 try{
  progress(1,total);hooks.check();
  await port.resize(filesystemBytes);
  progress(2,total);
 }catch(error){failures.push(error);}
 try{
  const device=await port.attachedDevice("cleanup");
  if(port.mountsCanonically===true&&prior!==null){if(device===null)await port.attach("cleanup");}
  else if(device!==null)await port.detach(device,"cleanup");
  port.dispose();
 }catch(error){failures.push(error);}finally{invalidateNativeImageRosterV1();}
 if(failures.length>1)throw new AggregateError(failures,"Native image grow and cleanup failed",{cause:failures[0]});
 if(failures.length===1)throw failures[0];
 progress(3,total);hooks.check();progress(total,total);
 return Object.freeze({beforeBytes,afterBytes:hooks.backingBytes()});
}
/** 💬️ Renders one closed grow message in one language. */
export function nativeImageGrowTextV1(language:"en"|"de",key:keyof typeof protocol.messages,values:Readonly<Record<string,string|number>>):string{
 return protocol.messages[key][language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
}
