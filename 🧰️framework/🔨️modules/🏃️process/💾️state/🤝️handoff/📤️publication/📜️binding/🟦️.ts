import{lstat}from"node:fs/promises";
import{createHash}from"node:crypto";
import{withNativeImageMetadataV1}from"../../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🧾️metadata/🟦️.ts";
import type{NativeImageStorageV1}from"../../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../🔒️leases/🟦️.ts";
import type{ScriptInvocation}from"../../../../🧭️routing/📥️invocation/🟦️.ts";
import{persistentStateLayoutV1,persistentStatePolicyV1}from"../../../📋️layout/🟦️.ts";
import{persistentStateChargeOwnerV1}from"../../../📥️recovery/🟦️.ts";
import{writePersistentStateRecordV1}from"../../../🧾️records/🟦️.ts";
import{recheckNativePersistentStateTransferredDataV1,type NativePersistentStateTransferredDataV1}from"../../../📂️data/🤝️transfer/🟦️.ts";
import{readNativePersistentStateTransferActivationV1,type NativePersistentStateTransferActivationV1}from"../../🟦️.ts";
import type{NativePersistentStateImportedContentV1}from"../🍎️native/🟦️.ts";

import{recordNativePersistentStateTransferSettlementV1}from"../🧾️settlement/🟦️.ts";

type Request=Readonly<{activation:NativePersistentStateTransferActivationV1;proof:NativePersistentStateImportedContentV1;data:NativePersistentStateTransferredDataV1;parent:NativeImageStorageV1;child:NativeImageStorageV1;invocation:ScriptInvocation;control:ResourceLeaseControl}>;
const policy=persistentStatePolicyV1(),owner=persistentStateChargeOwnerV1(),policyDigest=createHash("sha256").update(JSON.stringify(policy)).digest("hex");

/** 🧷️ Commits the original State reservation after the transferred inner data and outer binding are durable. */
export function bindNativePersistentStateTransferredBackingV1({activation,proof,data,parent,child,invocation,control}:Request){
 return withNativeImageMetadataV1(parent,control,async(metadata,actual)=>{
  const requireData=()=>recheckNativePersistentStateTransferredDataV1(data,activation,proof,parent,child,invocation,actual);
  await requireData();
  const {reservation,allocationPhase,incoming,nativeReceiptSha256}=await readNativePersistentStateTransferActivationV1(activation,parent,invocation,actual);
  const {id:allocation}=reservation.allocation,layout=persistentStateLayoutV1(parent.root),file=await lstat(child.image);
  if(!nativeReceiptSha256||child.root!==layout.root||!file.isFile()||file.isSymbolicLink()||file.nlink!==1||String(file.ino)!==incoming.ino||file.size!==incoming.byteLength||![file.dev,file.ino,file.size].every(Number.isSafeInteger))throw Error("Exact imported State publication binding required");
  const intent={version:1 as const,allocation,directory:layout.directory,policy:policyDigest};
  const binding={version:1 as const,allocation,owner,bytes:policy.chargeBytes,directory:layout.directory,policy:policyDigest,receipt:nativeReceiptSha256,dev:file.dev,ino:file.ino,size:file.size};
  await writePersistentStateRecordV1(layout.intent,intent,actual,metadata);
  await requireData();
  await writePersistentStateRecordV1(layout.binding,binding,actual,metadata);
  await requireData();
  await reservation.recheck();
  if(allocationPhase==="reserved")await reservation.commit();
  await reservation.recheck();
  if((await readNativePersistentStateTransferActivationV1(activation,parent,invocation,actual)).allocationPhase!=="committed")throw Error("Exact committed imported State allocation required");
  await requireData();
  await recordNativePersistentStateTransferSettlementV1({activation,proof,data,parent,child,invocation,control:actual,metadata});
  return Object.freeze(binding);
 });
}
