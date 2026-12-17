import {randomBytes} from "node:crypto";
import {lstatSync} from "node:fs";
import {acquireQueuedResourceLease} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {acquireResourceLeaseNamespaceGuardV1,resourceLeaseNamespaceDataPathV1} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/📦️namespace/🚧️fence/🟦️.ts";
import {createNativeDirectorySharedReaderV1,nativeDirectorySharedLeasePortV1,nativeDirectorySharedReadResourceV1,type NativeDirectorySharedLeasePortV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🤲️shared-read/🟦️.ts";
import {repositoryCacheControlDirectoryV1,repositoryPartitionBaseDirectoryV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";

/** 📖️ Retains the Graph partition while the sidecar reads generations and their progress. */
export function createSidecarGraphReaderV1(workspace:string,signal:AbortSignal,timeoutMs?:number){
 const partition=repositoryPartitionBaseDirectoryV1(workspace,"leases"),directory=repositoryCacheControlDirectoryV1(workspace),binding={directory,partition};
 const leaseDirectory=resourceLeaseNamespaceDataPathV1(partition),imageDirectory=repositoryPartitionBaseDirectoryV1(workspace,"graph");
 const identity=()=>[directory,leaseDirectory].map(path=>{
  const row=lstatSync(path,{bigint:true,throwIfNoEntry:false});
  if(!row?.isDirectory()||row.isSymbolicLink())throw Error("Original sidecar Graph lease directory required");
  return String(row.dev)+":"+String(row.ino);
 }).join("/");
 const port:NativeDirectorySharedLeasePortV1={async acquire(input){
  const signal=input.timeoutMs===undefined?input.signal:AbortSignal.any([input.signal,AbortSignal.timeout(input.timeoutMs)]);
  const guard=await acquireResourceLeaseNamespaceGuardV1(binding,async()=>{
   const before=identity();
   const lease=await acquireQueuedResourceLease({directory,resource:nativeDirectorySharedReadResourceV1(partition),mode:"shared",owner:randomBytes(16).toString("base64url"),sharedCohort:true,signal,timeoutMs:input.timeoutMs,maximumDatabaseBytes:16384});
   return {before,release:()=>lease.release()};
  });
  try{
   if(identity()!==guard.before)throw Error("Original sidecar Graph lease backing changed");
   const graph=await nativeDirectorySharedLeasePortV1.acquire({...input,signal});
   return {release(){try{graph.release();}finally{guard.release();}}};
  }catch(error){
   try{guard.release();}catch(closing){if(!Object.is(error,closing))throw new AggregateError([error,closing],"Sidecar Graph admission and release failed");}
   throw error;
  }
 }};
 return Object.freeze({...createNativeDirectorySharedReaderV1({leaseDirectory,imageDirectory,signal,timeoutMs,port}),leaseDirectory,imageDirectory});
}
