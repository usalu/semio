import {directoryPartitionPublicationOperationsV1} from "./📤️publication/🟦️.ts";
import {openExistingNativeFixedPlatformV1,openNativeFixedPlatformV1,retireNativeFixedPlatformV1,captureFixedNativeImageCleanupV1,captureFixedNativeProtectedMaintenanceV1,captureFixedNativeProtectedParentV1,requireFixedNativeImageCloseV1,retireFixedNativeFundedChildV1,retireNativeFixedPlatformWithWriterV1,withFixedNativeChildStorageV1,withFixedNativeDisposableChildStorageV1,withFixedNativeFundedChildStorageV1,withFixedNativeImageCleanupReadV1,withFixedNativeMaintenanceChildStorageV1} from "../../🧱️fixed/🟦️.ts";
import {withAcceptedPhysicalCleanupV1,beginAcceptedPhysicalCleanupV1} from "../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../🔒️leases/🟦️.ts";
import type {NativeImageRetirementRequestV1} from "../../🌐️platform/📋️contract/🟦️.ts";
import type {NativePlatformRecomputableRetirementV1} from "../../🧹️whole/🟦️.ts";
import {directoryPartitionHostV1} from "./🏠️host/🟦️.ts";
import type {NativeFixedPlatformOptionsV1} from "../../🔌️port/🟦️.ts";
import type {NativeImageStorageV1} from "../../🌐️platform/📋️contract/🟦️.ts";
import {bindNativeStorageOperationsV1,type NativeStorageOperationsV1} from "../📋️contract/🟦️.ts";
import "./📐️geometry/🟦️.ts";

/** 📁️ Opens the first-party directory-partition backend without a caller-supplied platform capability. */
function openDirectoryPartitionStorageV1(options:NativeFixedPlatformOptionsV1):Promise<NativeImageStorageV1>{checkResourceLeaseControl(options.control);if(!directoryPartitionHostV1())throw Error("Directory partition backend unavailable on this platform");return openNativeFixedPlatformV1(options);}
/** ♻️ Retires only through the first-party directory-partition backend and exact retained writer protocol. */
function retireDirectoryPartitionStorageV1(options:NativeFixedPlatformOptionsV1,request?:NativeImageRetirementRequestV1,recomputable?:NativePlatformRecomputableRetirementV1):Promise<boolean>{if(!directoryPartitionHostV1())throw Error("Directory partition backend unavailable on this platform");return retireNativeFixedPlatformV1(options,request,recomputable);}

/** 🗜️ Runs one body inside the directory partition and its accepted physical cleanup: the body receives the cleanup's body control, so a failure inside it is contained by the cleanup and settles with the backing's close instead of failing the admission of the original that owns it. */
function withDirectoryPartitionStorageV1<T>(options:NativeFixedPlatformOptionsV1,run:(image:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>,open:(options:NativeFixedPlatformOptionsV1)=>Promise<NativeImageStorageV1>):Promise<T>{
 const resource="native-fixed-image:"+options.directory;
 return withAcceptedPhysicalCleanupV1(options.control,{version:1,kind:"native-image",resource,reserveMilliseconds:10000},async(cleanup,bodyControl)=>{
  let value:T|undefined,failed=false,primary:unknown;const failures:unknown[]=[];
  const retain=(error:unknown):void=>{if(!failures.some(row=>Object.is(row,error)))failures.push(error);};
  let image:NativeImageStorageV1|undefined;
  try{image=await open(Object.freeze({...options,control:bodyControl}));value=await run(image,bodyControl);}catch(error){failed=true;primary=error;}
  if(failed)retain(primary);
  if(image)try{await image.close();}catch(error){retain(error);}
  try{await beginAcceptedPhysicalCleanupV1(cleanup);}catch(error){retain(error);}
  if(failures.length>1)throw new AggregateError(failures,"Native body, backing close and physical cleanup failed");
  if(failures.length)throw failures[0];
  return value as T;
 });
}

/** 📁️ Routes the storage operations to the portable directory partition that runs unprivileged on every desktop host. */
export const directoryPartitionStorageOperationsV1=Object.freeze<NativeStorageOperationsV1>({
 publication:directoryPartitionPublicationOperationsV1,
 open:openDirectoryPartitionStorageV1,
 openExisting:(options,mode)=>{if(mode!=="mounted"&&mode!=="maintenance"&&mode!=="remounting")throw Error("Declared existing directory scope required");if(!directoryPartitionHostV1())throw Error("Directory partition backend unavailable on this platform");return openExistingNativeFixedPlatformV1(options);},
 withStorage:withDirectoryPartitionStorageV1,
 retire:retireDirectoryPartitionStorageV1,
 retireWithWriter:retireNativeFixedPlatformWithWriterV1,
 captureCleanup:captureFixedNativeImageCleanupV1,
 withCleanupRead:withFixedNativeImageCleanupReadV1,
 requireClose:requireFixedNativeImageCloseV1,
 withChild:withFixedNativeChildStorageV1,
 withMaintenanceChild:withFixedNativeMaintenanceChildStorageV1,
 withDisposableChild:withFixedNativeDisposableChildStorageV1,
 withFundedChild:withFixedNativeFundedChildStorageV1,
 retireFundedChild:retireFixedNativeFundedChildV1,
 captureProtectedParent:captureFixedNativeProtectedParentV1,
 captureProtectedMaintenance:captureFixedNativeProtectedMaintenanceV1
});
bindNativeStorageOperationsV1("directory-partition",directoryPartitionStorageOperationsV1);
