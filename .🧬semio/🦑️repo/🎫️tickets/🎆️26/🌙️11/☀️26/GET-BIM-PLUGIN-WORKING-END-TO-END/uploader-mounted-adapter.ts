import {lstatSync} from "node:fs";
import {resolve} from "node:path";
import {randomUUID} from "node:crypto";
import {mountedUploaderDescriptorV1,type Image,type Port} from "./uploader-mounted-owner.ts";
import {repositoryCacheBudgetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {createNativeImageSharedReaderV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤲️shared-read/🟦️.ts";
import {readNativeImageRetirementFileV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📄️retirement-file/🟦️.ts";
import {readNativeImageAncestryV1,requireNativeImageAncestryBindingV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🟦️.ts";
import {requireNativeImagePublicationSettledV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {acquireResourceLease,acquireQueuedResourceLease} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {nativeImageInventoryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📥️information/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json" with {type:"json"};
import mountSchema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/📂️mount/🧬️schema/🔣️.json" with {type:"json"};

/** 🧭 Resolves the managed Rust and lease image declarations from the repository workspace. */
export function repositoryUploaderMountedDescriptorV1(workspace:string,unitRoot:string){
 const root=resolve(workspace),budget=repositoryCacheBudgetV1(root);
 return mountedUploaderDescriptorV1({controlDirectory:budget.controlDirectory,leaseDirectory:repositoryLeaseDirectoryV1(root),leasesDirectory:budget.partitions.leases.directory,rustDirectory:budget.partitions.rust.directory,unitRoot:resolve(unitRoot)});
}

/** 🔌 Supplies the real bounded receipt, ancestry, queued lease and shared-reader implementations. */
export function repositoryUploaderMountedPortV1(workspace:string,inventory:()=>Promise<string>):Port{
 if(process.platform!=="darwin")throw Error("Mounted uploader backend requires macOS");
 const budget=repositoryCacheBudgetV1(resolve(workspace));
 const receipt=(image:Image)=>{
  requireNativeImagePublicationSettledV1(image.directory);
  const declared=image.directory===budget.partitions.rust.directory?budget.partitions.rust:image.directory===budget.partitions.leases.directory?budget.partitions.leases:undefined;
  if(!declared)throw Error("Declared managed image required");
  const record=readNativeImageRetirementFileV1(image.receipt,4096),value:unknown=JSON.parse(record.bytes.toString("utf8"));
  if(validateJsonSchemaSubset(schema.definitions.ImageReceipt,value,schema,[mountSchema]).length)throw Error("Closed native receipt required");
  const published=value as {dev:number;ino:number;size:number;filesystemBytes:number;maximumPhysicalBytes:number;ancestry:readonly string[]};
  if(published.filesystemBytes!==declared.filesystemBytes||published.maximumPhysicalBytes>declared.capacityBytes||published.size>published.maximumPhysicalBytes)throw Error("Native image envelope changed");
  requireNativeImageAncestryBindingV1({published:published.ancestry,current:readNativeImageAncestryV1(image.directory)});
  return published;
 };
 return Object.freeze({stat:lstatSync,receipt,ancestry:image=>requireNativeImagePublicationSettledV1(image.directory),reader:createNativeImageSharedReaderV1,
  acquire:async request=>request.directory===budget.controlDirectory?acquireResourceLease({directory:request.directory,resource:request.resource,mode:"shared",maximumDatabaseBytes:16384,signal:request.signal,timeoutMs:request.timeoutMs}):acquireQueuedResourceLease({directory:request.directory,resource:request.resource,mode:"shared",owner:randomUUID(),sharedCohort:true,signal:request.signal,timeoutMs:request.timeoutMs}),
  inventory:async()=>{
   const data=nativeImageInventoryV1(await inventory()),rows=data.images;if(!Array.isArray(rows)||rows.length>4096)throw Error("Bounded image inventory required");let count=0;
   return rows.map(value=>{if(!value||typeof value!=="object"||Array.isArray(value))throw Error("Image entry required");const row=value as Record<string,unknown>,entities=row["system-entities"];if(typeof row["image-path"]!=="string"||!Array.isArray(entities)||(count+=entities.length)>16384)throw Error("Bounded image entities required");const mounts=entities.flatMap(value=>{if(!value||typeof value!=="object"||Array.isArray(value))throw Error("Image entity required");const mount=(value as Record<string,unknown>)["mount-point"];return typeof mount==="string"?[mount]:[];});return{image:row["image-path"],mounts};});
  }});
}
