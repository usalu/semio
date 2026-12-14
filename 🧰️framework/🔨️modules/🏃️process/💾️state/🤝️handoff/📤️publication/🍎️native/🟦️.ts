import{lstatSync}from"node:fs";
import{createHash}from"node:crypto";
import{join}from"node:path";
import{withNativePlatformImportedStateChildStorageV1,requireNativePlatformChildV1,type NativeImageStorageV1}from"../../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import{withNativePersistentStateChildAuthorityV1}from"../../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🔒️state-child/🟦️.ts";
import{preparePersistentNativeImportedBackingV1}from"../../../../📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/📦️import/🟦️.ts";
import{readNativeImageRetirementFileV1}from"../../../../📦️artifacts/🏗️native-build/💾️storage/📄️retirement-file/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../🔒️leases/🟦️.ts";
import type{ScriptInvocation}from"../../../../🧭️routing/📥️invocation/🟦️.ts";
import{persistentStatePolicyV1,persistentStateLayoutV1}from"../../../📋️layout/🟦️.ts";
import{readNativePersistentStateTransferActivationV1,recordNativePersistentStateTransferNativeReceiptV1,requireNativePersistentStateTransferActivationV1,type NativePersistentStateTransferActivationV1}from"../../🟦️.ts";

declare const brand:unique symbol;
/** 🧬️ Names the backend-confirmed copied backing only during its charged mounted State callback. */
export interface NativePersistentStateImportedContentV1{readonly[brand]:true}

type Request=Readonly<{activation:NativePersistentStateTransferActivationV1;parent:NativeImageStorageV1;invocation:ScriptInvocation;control:ResourceLeaseControl;leaseDirectory:string}>;
type Scope={activation:NativePersistentStateTransferActivationV1;parent:NativeImageStorageV1;child:NativeImageStorageV1;invocation:ScriptInvocation;dev:number;ino:string;length:number;directory:string;receipt:string;live:boolean};
const scopes=new WeakMap<NativePersistentStateImportedContentV1,Scope>();

/** 🔐️ Checks the live activation, mounted child and exact durable imported image receipt. */
export function requireNativePersistentStateImportedContentV1(proof:NativePersistentStateImportedContentV1,activation:NativePersistentStateTransferActivationV1,parent:NativeImageStorageV1,child:NativeImageStorageV1,invocation:ScriptInvocation,control:ResourceLeaseControl):void{
 const scope=proof&&scopes.get(proof);
 if(!scope?.live||scope.activation!==activation||scope.parent!==parent||scope.child!==child||scope.invocation!==invocation)throw Error("Actual mounted State import proof required");
 requireNativePersistentStateTransferActivationV1(activation,parent,invocation,control);
 requireNativePlatformChildV1(parent,child,control);
 const file=lstatSync(child.image),directory=lstatSync(scope.directory),record=readNativeImageRetirementFileV1(join(scope.directory,"image.json"),4096);
 if(!file.isFile()||file.isSymbolicLink()||file.nlink!==1||file.dev!==scope.dev||String(file.ino)!==scope.ino||file.size!==scope.length||!directory.isDirectory()||directory.isSymbolicLink()||directory.dev!==file.dev||createHash("sha256").update(record.bytes).digest("hex")!==scope.receipt)throw Error("Imported State backing or receipt changed");
}

/** 🔄️ Reconciles the immutable receipt ledger while the copied State child is still live. */
export async function recheckNativePersistentStateImportedContentV1(proof:NativePersistentStateImportedContentV1,activation:NativePersistentStateTransferActivationV1,parent:NativeImageStorageV1,child:NativeImageStorageV1,invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 requireNativePersistentStateImportedContentV1(proof,activation,parent,child,invocation,control);
 const transfer=await readNativePersistentStateTransferActivationV1(activation,parent,invocation,control);
 if(transfer.nativeReceiptSha256!==scopes.get(proof)!.receipt)throw Error("Durable State import receipt proof changed");
 requireNativePersistentStateImportedContentV1(proof,activation,parent,child,invocation,control);
}

/** 💿️ Mounts the genuine transferred backing under its existing State reservation and lends content custody to one callback. */
export async function withNativePersistentStateImportedBackingV1<T>(request:Request,body:(proof:NativePersistentStateImportedContentV1,child:NativeImageStorageV1,actual:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const {activation,parent,invocation,control,leaseDirectory}=request;
 const transfer=await readNativePersistentStateTransferActivationV1(activation,parent,invocation,control),{reservation,incoming,stage,directory}=transfer,policy=persistentStatePolicyV1();
 if(typeof body!=="function"||directory!==persistentStateLayoutV1(parent.root).directory)throw Error("Exact imported State recipient required");
 const options={directory,leaseDirectory,filesystemBytes:policy.filesystemBytes,maximumPhysicalBytes:policy.maximumBackingBytes,control};
 let receipt:string|undefined;
 return withNativePersistentStateChildAuthorityV1(parent,reservation,control,()=>withNativePlatformImportedStateChildStorageV1(parent,options,async writer=>{
  const check=()=>{writer.check();requireNativePersistentStateTransferActivationV1(activation,parent,invocation,writer.control);};
  receipt=await preparePersistentNativeImportedBackingV1({...options,root:parent.root,stage,claim:incoming,writer:writer.proof,control:writer.control,receiptSha256:transfer.nativeReceiptSha256},check);
  check();
  await recordNativePersistentStateTransferNativeReceiptV1(activation,parent,invocation,writer.control,{sha256:receipt});
  check();
 },async(child,actual)=>{
  if(!receipt)throw Error("Actual unpublished State import did not produce its receipt");
  const file=lstatSync(child.image),proof=Object.freeze({}) as NativePersistentStateImportedContentV1;
  const scope:Scope={activation,parent,child,invocation,dev:file.dev,ino:incoming.ino,length:incoming.byteLength,directory,receipt,live:true};
  scopes.set(proof,scope);
  try{
   await recheckNativePersistentStateImportedContentV1(proof,activation,parent,child,invocation,actual);
   const result=await body(proof,child,actual);
   await recheckNativePersistentStateImportedContentV1(proof,activation,parent,child,invocation,actual);
   return result;
  }finally{scope.live=false;}
 }));
}
