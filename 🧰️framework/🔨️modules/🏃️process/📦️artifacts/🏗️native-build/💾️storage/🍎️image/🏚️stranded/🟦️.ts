import{refuseProcessV1}from"../../../../../📖️texts/🟦️.ts";
import{nativeImageDetachBackoffMillisecondsV1,nativeImageDetachBusyV1,NATIVE_IMAGE_DETACH_POLICY_V1}from"../🔁️detach/🟦️.ts";
/** 🏚️ An image of the repository that the kernel lists as attached somewhere other than its canonical mount point: the whole-disk device to detach and the mount points it holds (none when it is attached without a mount). */
export type NativeImageStrandedV1=Readonly<{device:string;mountPoints:readonly string[]}>;
const record=(value:unknown):value is Record<string,unknown>=>value!==null&&typeof value==="object"&&!Array.isArray(value);
/** 🔎️ Finds the image in one kernel inventory (`hdiutil info -plist`) by its exact path and tells whether it is attached at a foreign mount point: the image path ties the row to the image, its entities tie it to a mount. `undefined` when the image is not attached, is mounted at `root` or names no whole-disk device. Pure and language-agnostic.
 * @see ./🧪️tests/🟦️.ts */
export function nativeImageStrandedMountV1(information:Record<string,unknown>,image:string,root:string):NativeImageStrandedV1|undefined{
 const images=Array.isArray(information.images)?information.images:[],rows=images.filter(row=>record(row)&&row["image-path"]===image) as Record<string,unknown>[];
 if(rows.length!==1)return undefined;
 const entities=(Array.isArray(rows[0]!["system-entities"])?rows[0]!["system-entities"] as unknown[]:[]).filter(record),mountPoints=entities.map(entity=>entity["mount-point"]).filter((value):value is string=>typeof value==="string");
 const device=entities.map(entity=>entity["dev-entry"]).find((value):value is string=>typeof value==="string"&&/^\/dev\/disk[0-9]+$/u.test(value));
 if(device===undefined||mountPoints.includes(root))return undefined;
 return Object.freeze({device,mountPoints:Object.freeze(mountPoints)});
}
/** 🔌️ The effects of one recovery: the whole kernel inventory, the detach of one whole-disk device without force (a busy device refuses) and, where the platform can, the remount of one volume device at the canonical mount point (`true` only when the kernel really mounted it there). */
export type NativeImageStrandedPortV1=Readonly<{inventory():Promise<Record<string,unknown>>;detach(device:string):Promise<void>;remount?(volume:string,root:string):Promise<boolean>;sleep(milliseconds:number):Promise<void>}>;
/** 🔩️ The volume devices of the image in one kernel inventory (`/dev/diskNsM`), innermost first (the synthesized APFS volume before its physical store), so a remount tries the volume the filesystem lives on first. Pure and language-agnostic. */
export function nativeImageStrandedVolumesV1(information:Record<string,unknown>,image:string):readonly string[]{
 const images=Array.isArray(information.images)?information.images:[],rows=images.filter(row=>record(row)&&row["image-path"]===image) as Record<string,unknown>[];
 if(rows.length!==1)return Object.freeze([]);
 const entities=(Array.isArray(rows[0]!["system-entities"])?rows[0]!["system-entities"] as unknown[]:[]).filter(record);
 return Object.freeze(entities.map(entity=>entity["dev-entry"]).filter((value):value is string=>typeof value==="string"&&/^\/dev\/disk[0-9]+s[0-9]+$/u.test(value)).reverse());
}
/** ♻️ Recovers an image that a crashed or cancelled flow left attached at a foreign mount point (as the private scratch mount of a reclaim cycle) or attached with devices but without any kernel mount (a volume unmounted under live writers, or an attach of a concurrent run that has not mounted yet): in the second state it first remounts the volume at the canonical mount point, which keeps every writer's files and needs no detach; otherwise, or when the remount did not take, it detaches the exact device without force. A busy device means another holder still uses the image (a concurrent run or an open file), so the release is deferred, never failed: it waits the declared back-off of the detach policy, reads the inventory again and ends at once when the image is no longer stranded (the holder finished its attach at the canonical mount point); only a device that stays busy through all attempts refuses with a bilingual text that names the image, the mount points and the command. Any other failure refuses at once. Returns what it recovered (`remounted` when the canonical mount is back), `undefined` when nothing was stranded.
 * @see ../🔁️detach/🟦️.ts */
export async function recoverNativeImageStrandedV1(port:NativeImageStrandedPortV1,image:string,root:string):Promise<(NativeImageStrandedV1&Readonly<{remounted?:true}>)|undefined>{
 for(let attempt=0;;attempt++){
  const information=await port.inventory(),stranded=nativeImageStrandedMountV1(information,image,root);
  if(stranded===undefined)return undefined;
  if(stranded.mountPoints.length===0&&port.remount!==undefined)for(const volume of nativeImageStrandedVolumesV1(information,image))if(await port.remount(volume,root).catch(()=>false))return Object.freeze({...stranded,remounted:true as const});
  try{await port.detach(stranded.device);return stranded;}
  catch(error){
   if(nativeImageDetachBusyV1(error)&&attempt+1<NATIVE_IMAGE_DETACH_POLICY_V1.maximumAttempts){await port.sleep(nativeImageDetachBackoffMillisecondsV1(attempt));continue;}
   if(stranded.mountPoints.length===0)throw refuseProcessV1("refused","nativeBuild.image-unmounted",{image,device:stranded.device,canonical:root},{cause:error});
   throw refuseProcessV1("refused","nativeBuild.image-stranded",{image,device:stranded.device,mountPoints:stranded.mountPoints.join(", "),canonical:root},{cause:error});
  }
 }
}
