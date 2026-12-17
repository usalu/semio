import { createHash } from "node:crypto";
import { lstatSync } from "node:fs";
import { dirname, join } from "node:path";
import type { ResourceLeaseControl } from "../../../../../../🔒️leases/🟦️.ts";
import type { NativeFixedPlatformOptionsV1 } from "../../../🔌️port/🟦️.ts";
import type { NativeImageStorageV1 } from "../../../🌐️platform/📋️contract/🟦️.ts";
import { readNativeImageRetirementFileV1 } from "../../../📄️retirement-file/🟦️.ts";
import { readDarwinHostContainerObservationV1 } from "../../🪪️identity/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

const protocol=schema.$defs.Protocol.const;
/** 🪪️ Hashes only reboot-stable volume, physical file, geometry and immutable receipt evidence. */
export function darwinMountedBackingKeyV1(input:Readonly<{volume:string;inode:string;birth:string;filesystem:number;physical:number;receipt:string}>):string{
 if(!/^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/iu.test(input.volume)||!/[1-9a-f]/iu.test(input.volume)||!/^[1-9][0-9]*$/u.test(input.inode)||!/^[1-9][0-9]*$/u.test(input.birth)||!Number.isSafeInteger(input.filesystem)||input.filesystem<=0||!Number.isSafeInteger(input.physical)||input.physical<=0||!/^[a-f0-9]{64}$/u.test(input.receipt))throw Error("Exact stable Darwin image backing evidence required");
 return createHash("sha256").update(JSON.stringify([protocol.hashDomain,input.volume.toLowerCase(),input.inode,input.birth,input.filesystem,input.physical,input.receipt])).digest("hex");
}
type BackingEvidence=Readonly<{containerUuid:string;backing:string}>;
async function observe(target:string,filesystem:number,physical:number,control:ResourceLeaseControl,recheck:()=>Promise<void>):Promise<BackingEvidence>{
 const image=join(target,"fixed.dmg"),receipt=join(target,"image.json");
 await recheck();
 const before=lstatSync(image,{bigint:true}),original=readNativeImageRetirementFileV1(receipt,protocol.maximumReceiptBytes);
 if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.ino<=0n||before.birthtimeNs<=0n)throw Error("Exact original physical image backing required");
 const host=await readDarwinHostContainerObservationV1(dirname(target),control);
 await recheck();
 const after=lstatSync(image,{bigint:true}),current=readNativeImageRetirementFileV1(receipt,protocol.maximumReceiptBytes);
 if(!after.isFile()||after.isSymbolicLink()||after.nlink!==1n||after.dev!==before.dev||after.ino!==before.ino||after.birthtimeNs!==before.birthtimeNs||current.stamp!==original.stamp||!current.bytes.equals(original.bytes))throw Error("Original mounted image backing changed");
 const receiptHash=createHash("sha256").update(original.bytes).digest("hex"),backing=darwinMountedBackingKeyV1({volume:host.volumeUuid,inode:String(before.ino),birth:String(before.birthtimeNs),filesystem,physical,receipt:receiptHash});
 return Object.freeze({containerUuid:host.containerUuid.toLowerCase(),backing});
}
/** 🔗️ Observes stable backing identity only within the genuine mounted image borrower. */
export async function withDarwinMountedHostBackingV1<T>(image:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,body:(evidence:BackingEvidence,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const platform=await import("../../../🌐️platform/🟦️.ts"),expected=Object.freeze({...input});
 if(typeof body!=="function"||platform.nativePlatformImageBackendV1(image)!=="mounted-image")throw Error("Actual mounted Darwin image required");
 return platform.withNativePlatformImageOperationV1(image,expected.control,async actual=>{
  const check=async()=>{platform.requireNativePlatformImageBindingV1(image,actual,expected);if(image.image!==join(expected.directory,"fixed.dmg"))throw Error("Exact mounted Darwin image path required");await platform.readNativePlatformImageBackingV1(image,actual);};
  const before=await observe(expected.directory,expected.filesystemBytes,expected.maximumPhysicalBytes,actual,check),result=await body(before,actual),after=await observe(expected.directory,expected.filesystemBytes,expected.maximumPhysicalBytes,actual,check);
  if(before.containerUuid!==after.containerUuid||before.backing!==after.backing)throw Error("Original mounted Darwin image evidence changed");return result;
 });
}
/** 👁️ Observes an already-mounted image without creating or attaching a backing. */
export async function withDarwinExistingMountedHostBackingV1<T>(input:NativeFixedPlatformOptionsV1,body:(evidence:BackingEvidence,control:ResourceLeaseControl,requireLive:()=>void,read:import("../../../🌐️platform/🟦️.ts").NativeExistingImageReadV1)=>Promise<T>):Promise<T>{
 const platform=await import("../../../🌐️platform/🟦️.ts"),expected=Object.freeze({...input});
 if(typeof body!=="function")throw Error("Actual mounted Darwin observation required");
 return platform.withNativePlatformFundedDarwinExistingReadV1(expected,async read=>{
  const requireLive=()=>{platform.requireNativePlatformExistingImageReadV1(read,expected.control);if(read.image!==join(expected.directory,"fixed.dmg")||read.filesystemBytes!==expected.filesystemBytes||read.maximumPhysicalBytes!==expected.maximumPhysicalBytes)throw Error("Exact existing mounted Darwin image required");};
  const check=async()=>{requireLive();await read.recheck(expected.control);requireLive();};
  const before=await observe(expected.directory,expected.filesystemBytes,expected.maximumPhysicalBytes,expected.control,check),result=await body(before,expected.control,requireLive,read),after=await observe(expected.directory,expected.filesystemBytes,expected.maximumPhysicalBytes,expected.control,check);
  if(before.containerUuid!==after.containerUuid||before.backing!==after.backing)throw Error("Original existing mounted Darwin evidence changed");return result;
 });
}
