import {lstatSync,statfsSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {basename,dirname,join} from "node:path";
import {captureOwnedCommandV1} from "../../../../../../🎛️owned-execution/🟦️.ts";
import {nativeImageBackingFilenameV1,nativeImageRootV1} from "../../../🌐️platform/📋️contract/🟦️.ts";
import {nativeImageInformationV1} from "../../../🍎️image/📥️information/🟦️.ts";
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
  if(at===realPathV1(mountPoint))return join(directory,nativeImageBackingFilenameV1());
  try{return nativeImageShardLiveLayoutsV1(directory).find(layout=>realPathV1(layout.mountPoint)===realPathV1(mountPoint))?.image;}catch{return undefined;}
 }
 return undefined;
};
const space=(root:string)=>{
 const filesystem=statfsSync(root);
 return Object.freeze({bsize:filesystem.bsize,bavail:filesystem.bavail});
};

/** 📐️ Measures a kernel-mounted image: the volume answers for itself, so every figure comes from the mounted filesystem. */
export const mountedImageGeometryV1:NativeStorageGeometryV1={
 attached:(image,root)=>lstatSync(root).dev!==lstatSync(image).dev,
 filesystemBytes:root=>{const filesystem=statfsSync(root);return filesystem.blocks*filesystem.bsize;},
 usedBytes:root=>{const filesystem=statfsSync(root,{bigint:true});if(filesystem.bsize<1n||filesystem.blocks<filesystem.bfree||filesystem.bfree<filesystem.bavail||filesystem.bavail<0n)throw Error("Coherent filesystem statistics required");return Number((filesystem.blocks-filesystem.bfree)*filesystem.bsize);},
 space,
 freshSpace:async(root,_declared,signal)=>{signal.throwIfAborted();return space(root);},
 invalidate:invalidateNativeImageRosterV1,
 mountPoint:nativeImageShardMountPointV1,
 mountPoints:()=>{if(process.platform!=="darwin")return[];const run=spawnSync("/sbin/mount",[],{encoding:"utf8"});return String(run.stdout??"").split("\n").map(line=>/ on (.+) \(/u.exec(line)?.[1]).filter((value):value is string=>typeof value==="string");},
 forceDetach:mountPoint=>{const image=staleImageOfV1(mountPoint),result=image===undefined?undefined:detachDiskImageV1({image,mount:mountPoint,force:"direct"});if(result?.detached!==true)throw Error("Stale Native storage image detach refused: "+mountPoint);},
 mapped:async(directories,control)=>{
  const protocol=storageSchema.definitions.ImageProtocol.const,images=directories.map(directory=>join(directory,nativeImageBackingFilenameV1())),roots=directories.map(directory=>nativeImageRootV1(directory)),text=await captureOwnedCommandV1(nativeImageHdiutilProgramV1,["info","-plist"],dirname(directories[0]!),{control,output:{maximumBytes:protocol.informationMaximumBytes,maximumLines:protocol.informationMaximumLines}}),information=nativeImageInformationV1(text);
  if(!Array.isArray(information.images))return true;
  return (information.images as Record<string,unknown>[]).some(row=>images.includes(row["image-path"] as string)||Array.isArray(row["system-entities"])&&(row["system-entities"] as Record<string,unknown>[]).some(entity=>roots.includes(entity["mount-point"] as string)));
 }
};
bindNativeStorageGeometryV1("mounted-image",mountedImageGeometryV1);
