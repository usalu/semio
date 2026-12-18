import {constants,fstatSync,lstatSync} from "node:fs";
import {open} from "node:fs/promises";
import {dirname,join} from "node:path";
import {withArtifactDescriptorV1} from "../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import {captureOwnedCommandV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {nativeImageHdiutilProgramV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🛠️hdiutil/🟦️.ts";
import {nativeImageInventoryV1,readNativeImageInformationV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📥️information/🟦️.ts";
import nativeSchema from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const limits=nativeSchema.definitions.ImageProtocol.const;
const format=schema.definitions.Protocol.const.format,resizeMapBytes=schema.definitions.Protocol.const.resizeMapBytes;
type DetachedBackingV1=Readonly<{identity:string;format:typeof format;filesystemBytes:number;allocatedBytes:number}>;

/** 📏️ Reads the virtual disk extent of the expected writable image, bounded to this creator's initial and final sizes. */
export function requireDarwinDetachedCompilerExtentV1(value:Readonly<Record<string,unknown>>,initialBytes:number,filesystemBytes:number):number{
 const information=value["Size Information"];
 const bytes=information&&typeof information==="object"&&!Array.isArray(information)?(information as Record<string,unknown>)["Total Bytes"]:undefined;
 if(value.Format!==format||typeof bytes!=="number"||!Number.isSafeInteger(bytes)||bytes<=0||(bytes!==initialBytes&&bytes!==filesystemBytes&&bytes!==filesystemBytes+resizeMapBytes))throw Error("Exact detached Darwin compiler extent required");
 return bytes===filesystemBytes+resizeMapBytes?filesystemBytes:bytes;
}

function requireDetached(inventory:Readonly<Record<string,unknown>>,image:string,mount:string):void{
 if(!Array.isArray(inventory.images))throw Error("Complete Darwin disk image inventory required");
 for(const row of inventory.images){
  if(!row||typeof row!=="object"||typeof row["image-path"]!=="string"||!Array.isArray(row["system-entities"]))throw Error("Complete Darwin disk image inventory required");
  if(row["image-path"]===image||row["system-entities"].some((entity:unknown)=>entity&&typeof entity==="object"&&(entity as Record<string,unknown>)["mount-point"]===mount))throw Error("Detached Darwin compiler image required");
 }
}

/** 🪪️ Observes one detached backing through its original descriptor and two owned kernel inventories. */
export async function inspectDarwinDetachedCompilerBackingV1(input:Readonly<{image:string;initialBytes:number;filesystemBytes:number;maximumPhysicalBytes:number;control:ResourceLeaseControl;check:()=>void}>):Promise<DetachedBackingV1|undefined>{
 const {image,initialBytes,filesystemBytes,maximumPhysicalBytes,control}=input, directory=dirname(image),mount=join(directory,limits.mountDirectory);
 const check=()=>{checkResourceLeaseControl(control);input.check();};
 check();
 if(lstatSync(image,{throwIfNoEntry:false})===undefined){check();if(lstatSync(image,{throwIfNoEntry:false})!==undefined)throw Error("Darwin compiler backing appeared during observation");return undefined;}
 return withArtifactDescriptorV1(()=>open(image,constants.O_RDONLY|constants.O_NOFOLLOW),async handle=>{
  const original=fstatSync(handle.fd,{bigint:true}), stamp=(row:typeof original)=>[row.dev,row.ino,row.mode,row.nlink,row.size,row.blocks,row.mtimeNs,row.ctimeNs].join(":");
  const prove=()=>{
   check();
   if(!original.isFile()||original.nlink!==1n||original.size>BigInt(maximumPhysicalBytes)||original.blocks*512n>BigInt(maximumPhysicalBytes)||
      stamp(fstatSync(handle.fd,{bigint:true}))!==stamp(original)||stamp(lstatSync(image,{bigint:true}))!==stamp(original))throw Error("Original bounded detached compiler backing changed");
  };
  prove();requireDetached(await readNativeImageInformationV1(directory,control),image,mount);prove();
  const output=await captureOwnedCommandV1(nativeImageHdiutilProgramV1,["imageinfo","-plist",image],directory,{control,output:{maximumBytes:limits.informationMaximumBytes,maximumLines:limits.informationMaximumLines}});
  prove();
  const extent=requireDarwinDetachedCompilerExtentV1(nativeImageInventoryV1(output),initialBytes,filesystemBytes);
  requireDetached(await readNativeImageInformationV1(directory,control),image,mount);prove();
  return Object.freeze({identity:original.dev+":"+original.ino,format,filesystemBytes:extent,allocatedBytes:Number(original.blocks*512n)});
 });
}
