import type{NativeExistingImageReadV1,NativeImageStorageV1}from"../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import type{NativeStoragePolicyV1}from"../../../📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import type{ResourceLeaseControl}from"../../../🔒️leases/🟦️.ts";
import type{ScriptInvocation}from"../../../🧭️routing/📥️invocation/🟦️.ts";
import{captureNativePersistentStateExistingBackingContentV1}from"../../🟦️.ts";
import{persistentStateHandoffLayoutV1}from"../../📋️layout/🟦️.ts";
import{readPersistentStateRecordV1}from"../../🧾️records/🟦️.ts";
import{withNativePersistentStateTransferredDataV1}from"../../📂️data/🤝️transfer/🟦️.ts";
import{readNativePersistentStateTransferAcceptedIncomingV1,withNativePersistentStateTransferActivationV1,withNativePersistentStateTransferStageV1}from"../🟦️.ts";
import{observeNativePersistentStateTransferReadyBackingV1,writeNativePersistentStateTransferBackingV1}from"../📤️stage/🟦️.ts";
import{withNativePersistentStateImportedBackingV1}from"../📤️publication/🍎️native/🟦️.ts";
import{bindNativePersistentStateTransferredBackingV1}from"../📤️publication/📜️binding/🟦️.ts";
import{settleNativePersistentStateTransferV1}from"../📤️publication/🧾️settlement/🟦️.ts";

type SourceBody<T>=(read:NativeExistingImageReadV1,parentPolicy:NativeStoragePolicyV1,actual:ResourceLeaseControl)=>Promise<T>;
type Request=Readonly<{parent:NativeImageStorageV1;parentPolicy:NativeStoragePolicyV1;invocation:ScriptInvocation;control:ResourceLeaseControl;withSource:<T>(body:SourceBody<T>)=>Promise<T|undefined>;progress?:(bytes:number,totalBytes:number)=>void}>;

/** 🚚️ Recovers the exact pending destination or transfers it from the genuine inactive source. */
export async function prepareNativePersistentStateTransferDestinationV1(request:Request):Promise<void>{
 const {parent,parentPolicy,invocation,control,withSource,progress}=request;
 await settleNativePersistentStateTransferV1({parent,parentPolicy,invocation,control});
 if(await readPersistentStateRecordV1(persistentStateHandoffLayoutV1(parent.root).completed,control))return;
 let incoming=await readNativePersistentStateTransferAcceptedIncomingV1(parent,invocation,control);
 if(!incoming)incoming=await withSource(async(read,sourcePolicy,sourceControl)=>{
  const source=await captureNativePersistentStateExistingBackingContentV1({read,parentPolicy:sourcePolicy,invocation,control:sourceControl});
  return withNativePersistentStateTransferStageV1({parent,parentPolicy,invocation,control:sourceControl,source},async(stage,actual)=>{
   await writeNativePersistentStateTransferBackingV1({stage,parent,source:{read,parentPolicy:sourcePolicy},invocation,control:actual,progress});
   const {sha256,byteLength,dev,ino,mtimeNs}=await observeNativePersistentStateTransferReadyBackingV1({stage,parent,invocation,control:actual});
   return {version:1 as const,sha256,byteLength,dev,ino,mtimeNs};
  });
 });
 if(!incoming)throw Error("Actual inactive persistent State source required");
 await withNativePersistentStateTransferActivationV1({parent,parentPolicy,invocation,control,incoming},(activation,actual)=>
  withNativePersistentStateImportedBackingV1({activation,parent,invocation,control:actual,leaseDirectory:parentPolicy.leaseDirectory},(proof,child,childControl)=>
   withNativePersistentStateTransferredDataV1({activation,proof,parent,child,invocation,control:childControl},(data,dataControl)=>
    bindNativePersistentStateTransferredBackingV1({activation,proof,data,parent,child,invocation,control:dataControl}))));
 if(!await settleNativePersistentStateTransferV1({parent,parentPolicy,invocation,control}))throw Error("Exact imported State settlement required");
}
