import {nativeStorageFundedChildChargeV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/🟦️.ts";
import type {NativeStorageStateV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import {bindNativeBackingIdentityV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🩹️recovery/📋️plan/🟦️.ts";
import {DARWIN_RUST_SUBSTRATE_RECEIPT_V1 as receipt} from "../../🧾️receipt/🟦️.ts";

/** 🧾️ Selects the one committed journal allocation that charges the funded compiler child standing at `directory` with the size it was born with: the owner, the policy, the parent backing, the directory and both sizes must agree exactly, so a foreign, rebound or half-retired row never selects. `undefined` unless exactly one row qualifies.
 * @see ./🧪️tests/allocation.json */
export function selectDarwinCompilerChildAllocationV1(input:Readonly<{directory:string;pinned:Readonly<{filesystemBytes:number;maximumPhysicalBytes:number}>;parentIdentity:string;state:NativeStorageStateV1}>):string|undefined{
 const {directory,pinned,parentIdentity,state}=input;
 const charge=nativeStorageFundedChildChargeV1({version:1,maximumPhysicalBytes:pinned.maximumPhysicalBytes,metadataBytes:receipt.metadataBytes});
 const rows=state.allocations.filter(row=>{
  const held=row.child;
  return row.kind==="compiler-state"&&row.owner===receipt.owner&&row.phase==="committed"&&row.bytes===charge&&held!==undefined&&held.directory===directory&&held.allocation===row.id
   &&bindNativeBackingIdentityV1(held.parentIdentity,parentIdentity)!=="mismatch"&&held.policySha256===receipt.policySha256
   &&held.filesystemBytes===pinned.filesystemBytes&&held.maximumPhysicalBytes===pinned.maximumPhysicalBytes;
 });
 return rows.length===1?rows[0]?.id:undefined;
}
