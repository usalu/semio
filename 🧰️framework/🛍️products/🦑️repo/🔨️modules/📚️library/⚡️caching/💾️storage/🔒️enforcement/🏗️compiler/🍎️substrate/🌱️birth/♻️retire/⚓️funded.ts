import { randomBytes } from "node:crypto";
import { acquireQueuedResourceLease,type ResourceLeaseControl } from "../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import { observeNativeStorageStateV1,readNativeStorageReservationPolicyV1,recoverNativeStorageReservationV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import { requireRepositoryCacheStoreV1,retireRepositoryCacheStoreFundedChildStorageV1,type RepositoryCacheStoreV1 } from "../../../../📦️budget/📥️opening/🏪️store/🟦️.ts";
import { repositoryPartitionBaseDirectoryV1 } from "../../../../📦️budget/🟦️.ts";
import { DARWIN_RUST_COMPILER_SUBSTRATE_V1 as protocol } from "../../🟦️.ts";

import { nativeStorageFundedChildChargeV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/🟦️.ts";
import { nativeStorageUsedBytesV1,type NativeStorageStateV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import { nativeStorageSiblingHashV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts";
import { bindNativeBackingIdentityV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🩹️recovery/📋️plan/🟦️.ts";
import { DARWIN_RUST_SUBSTRATE_RECEIPT_V1 as receipt } from "../🧾️receipt/🟦️.ts";
import { persistentFundedRetirementPendingV1 } from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/🟦️.ts";

type CompilerRetirementPlacementV1=Readonly<{
 parent:Readonly<{directory:string}>;
 child:Readonly<{directory:string;filesystemBytes:number;maximumPhysicalBytes:number}>;
}>;

/** ♻️ Selects the single compiler-owned sibling whose exact charge would make room for the current placement. */
export function selectObsoleteDarwinCompilerChildV1(input:Readonly<{placement:CompilerRetirementPlacementV1;parentIdentity:string;capacityBytes:number;state:NativeStorageStateV1}>):string|undefined{
 const {placement,parentIdentity,capacityBytes,state}=input,{parent,child}=placement;
 const room=capacityBytes-nativeStorageUsedBytesV1(state);
 const charge=nativeStorageFundedChildChargeV1({version:1,maximumPhysicalBytes:child.maximumPhysicalBytes,metadataBytes:receipt.metadataBytes});
 if(room<0||room>=charge||state.allocations.some(row=>row.child?.directory===child.directory))return;
 const eligible=state.allocations.filter(row=>{
  const held=row.child;
  return row.kind==="compiler-state"&&row.owner===receipt.owner&&(row.phase==="committed"||row.phase==="retiring")&&row.bytes===charge&&
   held!==undefined&&held.allocation===row.id&&bindNativeBackingIdentityV1(held.parentIdentity,parentIdentity)!=="mismatch"&&held.policySha256===receipt.policySha256&&
   held.filesystemBytes===child.filesystemBytes&&held.maximumPhysicalBytes===child.maximumPhysicalBytes&&nativeStorageSiblingHashV1(parent.directory,held.directory)!==undefined;
 });
 return eligible.length===1?eligible[0]?.id:undefined;
}

/** 🧹️ Rechecks an obsolete candidate under the original compiler writer before entering native retirement. */
export async function makeRoomForDarwinCompilerChildV1(workspace:string,parent:RepositoryCacheStoreV1,placement:CompilerRetirementPlacementV1,control:ResourceLeaseControl):Promise<void>{
 requireRepositoryCacheStoreV1(parent,workspace,"darwinCompilerParent");
 const policy=readNativeStorageReservationPolicyV1(parent.storage,parent.control),port=parent.image.port;
 const {identity:parentIdentity,maximumPhysicalBytes}=parent.storage.backing;
 const capacityBytes=Math.min(policy.capacityBytes,maximumPhysicalBytes);
 const reservationOptions={policy,port,control};
 const find=async()=>selectObsoleteDarwinCompilerChildV1({placement,parentIdentity,capacityBytes,state:await observeNativeStorageStateV1(reservationOptions)});
 if(!await find())return;
 const resource=protocol.resourcePrefix+repositoryPartitionBaseDirectoryV1(workspace,protocol.partition),start=performance.now();
 await control.publish({resource:"compiler-child:retirement-wait",mode:"exclusive",elapsedMs:0});
 const writer=await acquireQueuedResourceLease({directory:policy.leaseDirectory,resource,mode:"exclusive",owner:randomBytes(16).toString("hex"),control,signal:control.signal});
 try{
  const id=await find();
  if(!id)return;
  await control.publish({resource:"compiler-child:retiring-obsolete",mode:"exclusive",elapsedMs:performance.now()-start});
  const reservation=await recoverNativeStorageReservationV1({...reservationOptions,id});
  await retireRepositoryCacheStoreFundedChildStorageV1(parent,reservation,control,control,"recoverable");
 }finally{writer.release();}
}

/** 🪪️ Selects only the requested compiler child when its one original funded row agrees with the current parent. */
export function selectPendingDarwinCompilerChildV1(input:Readonly<{placement:CompilerRetirementPlacementV1;parentIdentity:string;state:NativeStorageStateV1}>):string|undefined{
 const {placement,parentIdentity,state}=input,{parent,child}=placement;
 const rows=state.allocations.filter(row=>row.child?.directory===child.directory);
 if(rows.length!==1)return;
 const row=rows[0]!,held=row.child!;
 const charge=nativeStorageFundedChildChargeV1({version:1,maximumPhysicalBytes:child.maximumPhysicalBytes,metadataBytes:receipt.metadataBytes});
 if(row.kind!=="compiler-state"||row.owner!==receipt.owner||(row.phase!=="committed"&&row.phase!=="retiring")||row.bytes!==charge||
    held.allocation!==row.id||bindNativeBackingIdentityV1(held.parentIdentity,parentIdentity)==="mismatch"||held.policySha256!==receipt.policySha256||
    held.filesystemBytes!==child.filesystemBytes||held.maximumPhysicalBytes!==child.maximumPhysicalBytes||
    nativeStorageSiblingHashV1(parent.directory,held.directory)===undefined)return;
 return row.id;
}

/** 🔎️ Observes only the selected compiler child’s own unresolved retirement markers. */
export function pendingDarwinCompilerChildRetirementV1(placement:CompilerRetirementPlacementV1):boolean{return persistentFundedRetirementPendingV1(placement.child.directory);}

/** ♻️ Resumes only this placement's recorded retirement through the actual issued parent and recovered child charge. */
export async function recoverPendingDarwinCompilerChildV1(workspace:string,parent:RepositoryCacheStoreV1,placement:CompilerRetirementPlacementV1,control:ResourceLeaseControl):Promise<boolean>{
 requireRepositoryCacheStoreV1(parent,workspace,"darwinCompilerParent");
 if(!persistentFundedRetirementPendingV1(placement.child.directory))return false;
 const policy=readNativeStorageReservationPolicyV1(parent.storage,parent.control),port=parent.image.port;
 const options={policy,port,control},find=async()=>selectPendingDarwinCompilerChildV1({placement,parentIdentity:parent.storage.backing.identity,state:await observeNativeStorageStateV1(options)});
 const initial=await find();if(!initial)throw Error("Exact original pending compiler allocation required");
 const resource=protocol.resourcePrefix+repositoryPartitionBaseDirectoryV1(workspace,protocol.partition),start=performance.now();
 await control.publish({resource:"compiler-child:retirement-recovery-wait",mode:"exclusive",elapsedMs:0});
 const writer=await acquireQueuedResourceLease({directory:policy.leaseDirectory,resource,mode:"exclusive",owner:randomBytes(16).toString("hex"),control,signal:control.signal});
 try{
  if(!persistentFundedRetirementPendingV1(placement.child.directory))return false;
  const id=await find();if(id!==initial)throw Error("Original pending compiler allocation changed");
  const reservation=await recoverNativeStorageReservationV1({...options,id});
  await control.publish({resource:"compiler-child:recovering-retirement",mode:"exclusive",elapsedMs:performance.now()-start});
  await retireRepositoryCacheStoreFundedChildStorageV1(parent,reservation,control,control,"resume-only");
  return true;
 }finally{writer.release();}
}
