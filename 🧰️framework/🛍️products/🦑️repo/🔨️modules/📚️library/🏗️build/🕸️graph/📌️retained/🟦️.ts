import{readNativeStorageReservationPolicyV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import type {BuildGraphV1} from "../📋️model/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {constants} from "node:fs";
import {withArtifactDescriptorV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {acquireQueuedResourceLease} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {decodeGraphRecordsV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📇️records/🟨️.mjs";
import {withRepositoryBuildGraphConsumerV1} from "../../📥️inputs/💾️storage/🟨️.mjs";
import type {RepositoryCacheStoreV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {graphSnapshotPolicyV1,GRAPH_LIMITS_V1,graphPinSchemaV1} from "../📏️policy/🟦️.ts";
import {lstat,open,readFile} from "node:fs/promises";
import {dirname,isAbsolute,join} from "node:path";
import {createHash,randomBytes} from "node:crypto";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import {withGraphReadProjectionV1,type GraphProjectionBindingV1,type GraphReadProjectionV1} from "./🎫️projection/🟦️.ts";

type GraphProjectionV1<T> = (pin:Readonly<{store:string;digest:string}>,control:ResourceLeaseControl)=>Promise<T|undefined>;
/** 🎟️ Projects this exact retained graph lease only for the duration of a bound child. */
export type RetainedGraphChildProjectionV1=<T>(binding:GraphProjectionBindingV1,verifySource:()=>Promise<void>,body:(reference:GraphReadProjectionV1)=>Promise<T>)=>Promise<T>;

/** 📌️ Reads immutable snapshot bytes while the original Graph store and exact content reader lease remain held. */
async function withRetainedGraphSnapshotV1<T>(store:RepositoryCacheStoreV1,path:string,control:ResourceLeaseControl,
 digest:string,run:(source:Buffer,child:RetainedGraphChildProjectionV1)=>Promise<T>,project?:GraphProjectionV1<T>):Promise<T>{
 const policy=graphSnapshotPolicyV1,leaseDirectory=readNativeStorageReservationPolicyV1(store.storage,store.control).leaseDirectory,lease=await acquireQueuedResourceLease({directory:leaseDirectory,resource:"build-graph:"+path,mode:"shared",owner:randomBytes(16).toString("base64url"),control,signal:control.signal});
 let failed=false;
 try{
  await store.recheck();checkResourceLeaseControl(control);
  const directory=dirname(path),parent=await lstat(directory,{bigint:true}),before=await lstat(path,{bigint:true});
  checkResourceLeaseControl(control);
  if(!parent.isDirectory()||parent.isSymbolicLink()||!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size<0n||before.size>BigInt(policy.maximumSnapshotBytes))throw refuseBuildV1("invalid","graph.original-bounded-graph-snapshot-required");
  return await withArtifactDescriptorV1(()=>open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0)),async file=>{
   const verify=async()=>{
    await store.recheck();checkResourceLeaseControl(control);requireNativeStoragePathV1(store.root,path);
    const linked=await lstat(path,{bigint:true}),opened=await file.stat({bigint:true}),actualParent=await lstat(directory,{bigint:true});
    checkResourceLeaseControl(control);
    if(!actualParent.isDirectory()||actualParent.isSymbolicLink()||actualParent.dev!==parent.dev||actualParent.ino!==parent.ino||[linked,opened].some(row=>!row.isFile()||row.isSymbolicLink()||["dev","ino","size","nlink","mtimeNs"].some(key=>row[key as keyof typeof row]!==before[key as keyof typeof before])))throw refuseBuildV1("failed","graph.retained-graph-snapshot-descriptor-changed");
   };
   await verify();
   if(project){
    const value=await project(Object.freeze({store:store.root,digest}),control);
    await verify();
    if(value!==undefined)return value;
   }
   const bytes=Buffer.alloc(Number(before.size));
   try{
    let offset=0;
    while(offset<bytes.length){
     await verify();
     const row=await file.read(bytes,offset,Math.min(GRAPH_LIMITS_V1.snapshotReadChunkBytes,bytes.length-offset),offset);
     checkResourceLeaseControl(control);
     if(!row.bytesRead)throw refuseBuildV1("failed","graph.retained-graph-snapshot-shortened");
     offset+=row.bytesRead;await control.yieldContinuation();
    }
    if((await file.read(Buffer.alloc(1),0,1,bytes.length)).bytesRead)throw refuseBuildV1("failed","graph.retained-graph-snapshot-grew");
    await verify();
     const child:RetainedGraphChildProjectionV1=(binding,verifySource,body)=>{if(binding.graphPath!==path||binding.graphDigest!==digest)throw Error("Exact retained graph projection required");return withGraphReadProjectionV1(lease,leaseDirectory,binding,control,verify,verifySource,body)};
     const value=await run(bytes,child);
    await verify();
    return value;
   }finally{bytes.fill(0);}
  });
 }catch(error){failed=true;throw error;}
 finally{try{lease.release();}catch(error){if(!failed)throw error;}}
}

/** 🏪️ Delivers the pinned reusable graph through its original Store consumer and retained exact content descriptor. */
export function withRepositoryBuildGraphPublicationV1<T>(root:string,control:ResourceLeaseControl,
 body:(graph:BuildGraphV1,digest:string,actual:ResourceLeaseControl,child:RetainedGraphChildProjectionV1)=>Promise<T>,project?:GraphProjectionV1<T>):Promise<T>{
 const pin={path:process.env.SEMIO_BUILD_GRAPH_PATH,digest:process.env.SEMIO_BUILD_GRAPH_DIGEST};
 if(validateJsonSchemaSubset(graphPinSchemaV1,pin).length||!isAbsolute(pin.path!))throw refuseBuildV1("invalid","graph.original-immutable-build-graph-path-and-digest");
 return withRepositoryBuildGraphConsumerV1(root,control,async(store,actual)=>{
  await store.recheck();checkResourceLeaseControl(actual);
  const expected=requireNativeStoragePathV1(store.root,join(store.root,"snapshots",pin.digest+".json"));
  if(pin.path!==expected)throw refuseBuildV1("invalid","graph.original-retained-graph-snapshot-identity-required");
  return withRetainedGraphSnapshotV1(store,expected,actual,pin.digest!,async(source,child)=>{
   if(createHash("sha256").update(source).digest("hex")!==pin.digest)throw refuseBuildV1("invalid","graph.pinned-build-graph-digest-differs-from-original");
   let reads=0;
   const records=dirname(expected),graph=await decodeGraphRecordsV1(source,async digest=>{
    if(++reads%64===0)await store.recheck();
    checkResourceLeaseControl(actual);
    const path=requireNativeStoragePathV1(store.root,join(records,digest+".gz")),status=await lstat(path);
    if(!status.isFile()||status.isSymbolicLink()||status.nlink!==1||status.size>graphSnapshotPolicyV1.maximumSnapshotBytes)throw refuseBuildV1("invalid","graph.original-bounded-graph-record-required");
    return readFile(path);
   },{policy:graphSnapshotPolicyV1.records as never}) as BuildGraphV1;
   checkResourceLeaseControl(actual);
   const value=await body(graph,pin.digest!,actual,child);
   await store.recheck();checkResourceLeaseControl(actual);
   return value;
  },project);
 });
}
