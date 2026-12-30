import{refuseProcessV1}from"../../../../../📖️texts/🟦️.ts";
import{nativeImageDetachBackoffMillisecondsV1,nativeImageDetachBusyV1,NATIVE_IMAGE_DETACH_POLICY_V1}from"../🔁️detach/🟦️.ts";
/** 🏚️ An image of the repository that the kernel lists as attached somewhere other than its canonical mount point: the whole-disk device to detach and the mount points it holds (none when it is attached without a mount). */
export type NativeImageStrandedV1=Readonly<{device:string;mountPoints:readonly string[]}>;
const record=(value:unknown):value is Record<string,unknown>=>value!==null&&typeof value==="object"&&!Array.isArray(value);
export type NativeOwnedApfsVolumesV1=Readonly<{container:string;main:Readonly<{device:string;uuid:string}>;scratch:Readonly<{device:string;uuid:string}>|null;state:"unmounted"|"main-mounted"|"scratch-mounted"}>;
/** 🪪️ Recognizes the exact two-volume owned image topology; this observation grants no mutation authority. */
export function nativeOwnedApfsVolumesV1(information:unknown,apfs:unknown,image:string,root:string):NativeOwnedApfsVolumesV1|undefined{
 if(!record(information)||!Array.isArray(information.images)||information.images.length>256||!record(apfs)||!Array.isArray(apfs.Containers)||apfs.Containers.length!==1||!record(apfs.Containers[0]))return;
 const rows=information.images;if(rows.some(row=>!record(row)||!Array.isArray(row["system-entities"])||row["system-entities"].length>256))return;
 const matches=rows.filter(row=>row["image-path"]===image);if(matches.length!==1)return;
 const entities=matches[0]["system-entities"] as unknown[];if(entities.some(entity=>!record(entity)||typeof entity["dev-entry"]!=="string"||!/^\/dev\/disk[0-9]+(?:s[0-9]+)*$/u.test(entity["dev-entry"])||"mount-point" in entity&&typeof entity["mount-point"]!=="string"))return;
 const entries=entities as Record<string,unknown>[],names=entries.map(e=>e["dev-entry"] as string);if(new Set(names).size!==names.length)return;
 const physical=entries.filter(e=>e["content-hint"]==="GUID_partition_scheme"),c=apfs.Containers[0],container=c.ContainerReference,stores=c.PhysicalStores,volumes=c.Volumes;
 if(physical.length!==1||!/^\/dev\/disk[0-9]+$/u.test(physical[0]!["dev-entry"] as string)||typeof container!=="string"||!/^disk[0-9]+$/u.test(container)||!names.includes("/dev/"+container)||!Array.isArray(stores)||stores.length!==1||!record(stores[0])||typeof stores[0].DeviceIdentifier!=="string"||!new RegExp("^"+(physical[0]!["dev-entry"] as string).slice(5)+"s[0-9]+$","u").test(stores[0].DeviceIdentifier)||!names.includes("/dev/"+stores[0].DeviceIdentifier)||!Array.isArray(volumes)||volumes.length<1||volumes.length>2||volumes.some(v=>!record(v)))return;
 const identified=new Map<string,{device:string;uuid:string}>();
 for(const v of volumes as Record<string,unknown>[]){const name=v.Name,dev=v.DeviceIdentifier,uuid=v.APFSVolumeUUID;if((name!=="semio"&&name!=="semio-trim")||identified.has(name)||typeof dev!=="string"||!new RegExp("^"+container+"s[0-9]+$","u").test(dev)||!names.includes("/dev/"+dev)||typeof uuid!=="string"||!/^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/iu.test(uuid))return;identified.set(name,{device:"/dev/"+dev,uuid});}
 const main=identified.get("semio"),scratch=identified.get("semio-trim")??null;if(!main||scratch&&(main.device===scratch.device||main.uuid.toLowerCase()===scratch.uuid.toLowerCase()))return;
 if(names.length!==4+(scratch?1:0)||![physical[0]!["dev-entry"],"/dev/"+stores[0].DeviceIdentifier,"/dev/"+container,main.device,...scratch?[scratch.device]:[]].every(name=>names.includes(name as string)))return;
 const disks=new Set(names.map(name=>name.replace(/(?:s[0-9]+)+$/u,"")));if(rows.some(row=>row!==matches[0]&&(row["system-entities"] as unknown[]).some(e=>!record(e)||typeof e["dev-entry"]!=="string"||disks.has(e["dev-entry"].replace(/(?:s[0-9]+)+$/u,""))||typeof e["mount-point"]==="string"&&(e["mount-point"]===root||e["mount-point"].startsWith(root+"/")))))return;
 const mounts=entries.filter(e=>e["mount-point"]!==undefined&&e["mount-point"]!=="");if(mounts.length>1||mounts.some(e=>e["mount-point"]!==root))return;
 const device=mounts[0]?.["dev-entry"],state=device===undefined?"unmounted":device===main.device?"main-mounted":device===scratch?.device?"scratch-mounted":undefined;
 return state?Object.freeze({container,main:Object.freeze(main),scratch:scratch?Object.freeze(scratch):null,state}):undefined;
}
/** 🔒️ Rechecks the same container and both volume UUIDs around a non-force scratch unmount and primary mount. The caller owns the exclusive writer and validates the bare root. */
export async function restoreNativeOwnedApfsVolumeV1(expected:NativeOwnedApfsVolumesV1,port:Readonly<{check():void;observe():Promise<NativeOwnedApfsVolumesV1|undefined>;unmount(device:string):Promise<void>;requireBare():void;mount(device:string):Promise<void>}>):Promise<void>{
 if(expected.state!=="scratch-mounted"||!expected.scratch)throw Error("Mounted owned scratch required");
 const verify=async(state:NativeOwnedApfsVolumesV1["state"])=>{port.check();const current=await port.observe();port.check();if(!current||current.state!==state||current.container!==expected.container||current.main.device!==expected.main.device||current.main.uuid!==expected.main.uuid||current.scratch?.device!==expected.scratch?.device||current.scratch?.uuid!==expected.scratch?.uuid)throw Error("Original owned APFS volume topology changed");};
 await verify("scratch-mounted");await port.unmount(expected.scratch.device);port.check();await verify("unmounted");port.requireBare();port.check();await port.mount(expected.main.device);port.check();await verify("main-mounted");
}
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
export type NativeImageStrandedPortV1=Readonly<{inventory():Promise<Record<string,unknown>>;detach(device:string):Promise<void>;remount?(volume:string,root:string):Promise<boolean>;selectVolume?(information:Record<string,unknown>):Promise<string>;sleep(milliseconds:number):Promise<void>}>;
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
  if(stranded.mountPoints.length===0&&port.remount!==undefined){
   const volumes=port.selectVolume?[await port.selectVolume(information)]:nativeImageStrandedVolumesV1(information,image);
   for(const volume of volumes)if(await port.remount(volume,root).catch(()=>false))return Object.freeze({...stranded,remounted:true as const});
   if(port.selectVolume)throw Error("Exact owned primary volume could not be mounted");
  }
  try{await port.detach(stranded.device);return stranded;}
  catch(error){
   if(nativeImageDetachBusyV1(error)&&attempt+1<NATIVE_IMAGE_DETACH_POLICY_V1.maximumAttempts){await port.sleep(nativeImageDetachBackoffMillisecondsV1(attempt));continue;}
   if(stranded.mountPoints.length===0)throw refuseProcessV1("refused","nativeBuild.image-unmounted",{image,device:stranded.device,canonical:root},{cause:error});
   throw refuseProcessV1("refused","nativeBuild.image-stranded",{image,device:stranded.device,mountPoints:stranded.mountPoints.join(", "),canonical:root},{cause:error});
  }
 }
}

/** 🧭️ Identifies an unmounted image's physical disk from independent image and APFS inventories; this data grants no detach authority. */
export function nativeImageUnmountedTopologyV1(information:unknown,apfs:unknown,image:string,mountTable:unknown):string|undefined{
 if(!record(information)||!Array.isArray(information.images)||!record(apfs)||!Array.isArray(apfs.Containers)||!image.startsWith("/"))return;
 const rows=information.images;if(rows.some(row=>!record(row)||!Array.isArray(row["system-entities"])))return;
 const matches=rows.filter(row=>row["image-path"]===image);if(matches.length!==1)return;
 const entities=matches[0]["system-entities"] as unknown[];if(entities.some(entity=>!record(entity)||typeof entity["dev-entry"]!=="string"||entity["mount-point"]!==undefined&&entity["mount-point"]!==""))return;
 const entries=entities as Record<string,unknown>[],names=entries.map(e=>e["dev-entry"] as string);if(names.some(name=>!/^\/dev\/disk[0-9]+(?:s[0-9]+)?$/u.test(name))||new Set(names).size!==names.length)return;
 const physical=entries.filter(e=>e["content-hint"]==="GUID_partition_scheme");if(physical.length!==1)return;const disk=physical[0]!["dev-entry"] as string;if(!/^\/dev\/disk[0-9]+$/u.test(disk))return;
 if(apfs.Containers.length!==1||!record(apfs.Containers[0]))return;const c=apfs.Containers[0],container=c.ContainerReference;if(typeof container!=="string"||!/^disk[0-9]+$/u.test(container)||!names.includes("/dev/"+container)||"/dev/"+container===disk)return;
 if(!Array.isArray(c.PhysicalStores)||c.PhysicalStores.length!==1||!record(c.PhysicalStores[0]))return;const store=c.PhysicalStores[0].DeviceIdentifier;if(typeof store!=="string"||!new RegExp("^"+disk.slice(5)+"s[0-9]+$","u").test(store)||!names.includes("/dev/"+store))return;
 if(!Array.isArray(c.Volumes)||c.Volumes.length===0||c.Volumes.some(v=>!record(v)||typeof v.DeviceIdentifier!=="string"||!new RegExp("^"+container+"s[0-9]+$","u").test(v.DeviceIdentifier)||!names.includes("/dev/"+v.DeviceIdentifier)||(v.MountPoint!==undefined&&v.MountPoint!=="")))return;
 const whole=(name:string)=>name.replace(/s[0-9]+$/u,"");const devices=new Set(names.map(whole));if(!record(mountTable)||mountTable.complete!==true||!Array.isArray(mountTable.devices)||mountTable.devices.some(d=>typeof d!=="string"||!/^\/dev\/disk[0-9]+(?:s[0-9]+)?$/u.test(d)||devices.has(whole(d))))return;for(const row of rows)if(row!==matches[0]){const other=row["system-entities"] as unknown[];if(other.some(e=>!record(e)||typeof e["dev-entry"]!=="string"||devices.has(whole(e["dev-entry"]))))return;}
 return disk;
}
