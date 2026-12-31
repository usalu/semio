import {lstatSync,statfsSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {basename,dirname,join} from "node:path";
import {captureOwnedCommandV1} from "../../../../../../🎛️owned-execution/🟦️.ts";
import {nativeImageBackingFilenameV1,nativeImageRootV1} from "../../../🌐️platform/📋️contract/🟦️.ts";
import {nativeImageInformationV1,nativeImageInventoryV1} from "../../../🍎️image/📥️information/🟦️.ts";
import {readNativeImageRetirementFileV1} from "../../../📄️retirement-file/🟦️.ts";
import {nativeImageHdiutilProgramV1} from "../../../🍎️image/🛠️hdiutil/🟦️.ts";
import {invalidateNativeImageRosterV1} from "../../../🍎️image/📡️roster/🟦️.ts";
import {nativeImageShardLiveLayoutsV1,nativeImageShardMountPointV1} from "../../../🍎️image/🧩️shard/🟦️.ts";
import {detachDiskImageV1,realPathV1} from "../../../../../../💿️image-detach/🟦️.ts";
import storageSchema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import {bindNativeStorageGeometryV1,type NativeStorageGeometryV1} from "../../📋️contract/🟦️.ts";

const staleImageOfV1=(mountPoint:string):string|undefined=>{
 const protocol=storageSchema.definitions.ImageProtocol.const;
 for(let at=realPathV1(mountPoint);at!==dirname(at);at=dirname(at)){
  if(basename(at)!==protocol.mountDirectory)continue;
  const directory=dirname(at);
  if(at===realPathV1(mountPoint))return join(directory,nativeImageBackingFilenameV1("mounted-image"));
  try{return nativeImageShardLiveLayoutsV1(directory).find(layout=>realPathV1(layout.mountPoint)===realPathV1(mountPoint))?.image;}catch{return undefined;}
 }
 return undefined;
};
/** 🧷️ Keeps only unique exact mount/image pairs backed by the Native owner. */
export function nativeOwnedMountedRootsV1(inventory:Readonly<Record<string,unknown>>,owner:(mount:string)=>string|undefined):ReadonlyMap<string,string>{
 const roots=new Map<string,string>(),seen=new Set<string>();
 if(!Array.isArray(inventory.images))throw Error("Complete Native image inventory required");
 for(const rawImage of inventory.images){
  if(!rawImage||typeof rawImage!=="object")continue;
  const image=rawImage["image-path"],entities=rawImage["system-entities"];
  if(typeof image!=="string"||!Array.isArray(entities))continue;
  for(const entry of entities){
   const mount=entry?.["mount-point"];
   if(typeof mount!=="string")continue;
   if(seen.has(mount)){roots.delete(mount);continue;}
   seen.add(mount);
   if(owner(mount)===image)roots.set(mount,image);
  }
 }
 return roots;
}
function ownedMountedRoots():ReadonlyMap<string,string>{
 if(process.platform!=="darwin")return new Map();
 const policy=storageSchema.definitions.ImageProtocol.const;
 const run=spawnSync(nativeImageHdiutilProgramV1,["info","-plist"],{encoding:"utf8",timeout:5000,maxBuffer:policy.informationMaximumBytes});
 if(run.status!==0||run.error||run.stderr.trim())throw Error("Native image inventory unavailable");
 return nativeOwnedMountedRootsV1(nativeImageInventoryV1(run.stdout),mount=>{
  try{
   if(realPathV1(mount)!==mount)return undefined;
   const path=staleImageOfV1(mount);
   const image=path===undefined?undefined:lstatSync(path,{throwIfNoEntry:false});
   if(!path||!image?.isFile()||image.isSymbolicLink()||image.nlink!==1||lstatSync(mount).dev===image.dev)return undefined;
   const receipt=JSON.parse(readNativeImageRetirementFileV1(join(dirname(path),"image.json"),16384).bytes.toString("utf8"));
   return receipt?.version===1&&receipt.dev===image.dev&&receipt.ino===image.ino&&(receipt.size===image.size||receipt.format==="asif"&&receipt.size===undefined)?path:undefined;
  }catch{return undefined;}
 });
}
const space=(root:string)=>{
 const filesystem=statfsSync(root);
 return Object.freeze({bsize:filesystem.bsize,bavail:filesystem.bavail});
};

/** 🔎️ Detects either the exact backing or mount in a complete kernel image inventory. */
export function nativeImageInventoryHasAssociationV1(inventory:Readonly<Record<string,unknown>>,image:string,root:string):boolean{
 if(!Array.isArray(inventory.images))throw Error("Complete Native image inventory required");
 const target=realPathV1(image),mount=realPathV1(root);
 return inventory.images.some(raw=>{if(!raw||typeof raw!=="object"||Array.isArray(raw))throw Error("Complete Native image entry required");const row=raw as Record<string,unknown>,path=row["image-path"],entities=row["system-entities"];if(typeof path!=="string"||!Array.isArray(entities))throw Error("Complete Native image association required");return realPathV1(path)===target||entities.some(entity=>{if(!entity||typeof entity!=="object"||Array.isArray(entity))throw Error("Complete Native image entity required");const point=(entity as Record<string,unknown>)["mount-point"];return typeof point==="string"&&realPathV1(point)===mount;});});
}

/** 📐️ Measures a kernel-mounted image: the volume answers for itself, so every figure comes from the mounted filesystem. */
export const mountedImageGeometryV1:NativeStorageGeometryV1={
 attached:(image,root)=>{const backing=lstatSync(image,{throwIfNoEntry:false}),mounted=lstatSync(root,{throwIfNoEntry:false});if(backing&&mounted&&mounted.dev!==backing.dev)return true;const policy=storageSchema.definitions.ImageProtocol.const,result=spawnSync(nativeImageHdiutilProgramV1,["info","-plist"],{encoding:"utf8",timeout:5000,maxBuffer:policy.informationMaximumBytes});if(result.status!==0||result.error||result.stderr.trim())throw Error("Native image inventory unavailable");return nativeImageInventoryHasAssociationV1(nativeImageInventoryV1(result.stdout),image,root);},
 filesystemBytes:root=>{const filesystem=statfsSync(root);return filesystem.blocks*filesystem.bsize;},
 usedBytes:root=>{const filesystem=statfsSync(root,{bigint:true});if(filesystem.bsize<1n||filesystem.blocks<filesystem.bfree||filesystem.bfree<filesystem.bavail||filesystem.bavail<0n)throw Error("Coherent filesystem statistics required");return Number((filesystem.blocks-filesystem.bfree)*filesystem.bsize);},
 space,
 freshSpace:async(root,_declared,signal)=>{signal.throwIfAborted();return space(root);},
 invalidate:invalidateNativeImageRosterV1,
 mountPoint:nativeImageShardMountPointV1,
 mountPoints:()=>[...ownedMountedRoots().keys()],
 forceDetach:mountPoint=>{const image=ownedMountedRoots().get(mountPoint),result=image===undefined?undefined:detachDiskImageV1({image,mount:mountPoint,force:"direct"});if(result?.detached!==true)throw Error("Stale Native storage image detach refused: "+mountPoint);},
 mapped:async(directories,control)=>{
  const protocol=storageSchema.definitions.ImageProtocol.const,images=directories.map(directory=>join(directory,nativeImageBackingFilenameV1("mounted-image"))),roots=directories.map(directory=>nativeImageRootV1(directory)),text=await captureOwnedCommandV1(nativeImageHdiutilProgramV1,["info","-plist"],dirname(directories[0]!),{control,output:{maximumBytes:protocol.informationMaximumBytes,maximumLines:protocol.informationMaximumLines}}),information=nativeImageInformationV1(text);
  if(!Array.isArray(information.images))return true;
  return (information.images as Record<string,unknown>[]).some(row=>images.includes(row["image-path"] as string)||Array.isArray(row["system-entities"])&&(row["system-entities"] as Record<string,unknown>[]).some(entity=>roots.includes(entity["mount-point"] as string)));
 }
};
bindNativeStorageGeometryV1("mounted-image",mountedImageGeometryV1);
