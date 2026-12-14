import{lstat}from"node:fs/promises";
import{createHash,randomBytes}from"node:crypto";
import{join}from"node:path";
import{validateJsonSchemaSubset}from"../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{acquireQueuedResourceLease,captureResourceLeaseWriterProofV1,checkResourceLeaseControl,requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl}from"../../../../🔒️leases/🟦️.ts";
import{requireIssuedResourceControlInvocationV1}from"../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import type{ScriptInvocation}from"../../../../🧭️routing/📥️invocation/🟦️.ts";
import{observeNativeStorageStateV1,recoverNativeStorageReservationV1}from"../../../../📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import type{NativeStoragePolicyV1}from"../../../../📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import{requireNativePlatformChildV1,requireNativePlatformImageV1,withNativePlatformChildStorageV1,type NativeImageStorageV1}from"../../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import{withNativePersistentStateChildAuthorityV1}from"../../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🔒️state-child/🟦️.ts";
import{withNativeImageMetadataV1,type NativeImageMetadataV1}from"../../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🧾️metadata/🟦️.ts";
import{persistentStateChargeOwnerV1}from"../../../📥️recovery/🟦️.ts";
import{persistentStateHandoffLayoutV1,persistentStateLayoutV1,persistentStatePolicyV1}from"../../../📋️layout/🟦️.ts";
import{readPersistentStateRecordV1,writePersistentStateRecordV1}from"../../../🧾️records/🟦️.ts";
import{requireNativePersistentStateCustodyProofV1,withNativePersistentStateCustodyProofV1,withNativePersistentStateV1,type NativePersistentStateCustodyProofV1}from"../../../🟦️.ts";
import{readCommittedPersistentDataDirectoryV1}from"../../../📂️data/🟦️.ts";
import{readNativePersistentStateTransferredDataV1,type NativePersistentStateTransferredDataV1}from"../../../📂️data/🤝️transfer/🟦️.ts";
import{readNativePersistentStateTransferActivationV1,type NativePersistentStateTransferActivationV1}from"../../🟦️.ts";
import type{NativePersistentStateImportedContentV1}from"../🍎️native/🟦️.ts";
import{retirePersistentStateTransferMarkersV1}from"../🧹️markers/🟦️.ts";
import stateSchema from"../../../🧬️schema/🔣️.json" with{type:"json"};
import schema from"./🧬️schema/🔣️.json" with{type:"json"};

const policy=persistentStatePolicyV1(),owner=persistentStateChargeOwnerV1();
const hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
const policyDigest=hash(JSON.stringify(policy));
type Certificate=Readonly<{version:1;allocation:string;dataAllocation:string;receipt:string;outerIntent:string;outerBinding:string;dataBinding:string;source:Readonly<{sha256:string;byteLength:number}>;markers:Readonly<{intent:string;charge:string;acceptance:string;nativeReceipt:string;data:string|null}>}>;
type Parent=Readonly<{parent:NativeImageStorageV1;invocation:ScriptInvocation;control:ResourceLeaseControl}>;
type Author=Parent&Readonly<{activation:NativePersistentStateTransferActivationV1;proof:NativePersistentStateImportedContentV1;data:NativePersistentStateTransferredDataV1;child:NativeImageStorageV1;metadata:NativeImageMetadataV1}>;
type Binding={allocation:string;owner:string;bytes:number;directory:string;policy:string;receipt:string;dev:number;ino:number;size:number};

async function record(path:string,control:ResourceLeaseControl):Promise<Uint8Array>{
 const bytes=await readPersistentStateRecordV1(path,control);
 if(!bytes||await readPersistentStateRecordV1(path+".new",control))throw Error("Exact settled State record required");
 return bytes;
}

async function outer(parent:NativeImageStorageV1,control:ResourceLeaseControl){
 const layout=persistentStateLayoutV1(parent.root);
 const [intentBytes,bindingBytes]=await Promise.all([record(layout.intent,control),record(layout.binding,control)]);
 const intent=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(intentBytes));
 const binding=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bindingBytes)) as Binding;
 if(validateJsonSchemaSubset(stateSchema.definitions.Intent,intent,stateSchema).length||validateJsonSchemaSubset(stateSchema.definitions.Binding,binding,stateSchema).length||intent.allocation!==binding.allocation||intent.directory!==layout.directory||binding.directory!==layout.directory||binding.owner!==owner||intent.policy!==policyDigest||binding.policy!==policyDigest||binding.bytes!==policy.chargeBytes)throw Error("Exact ordinary State binding required");
 return {binding,layout,intentDigest:hash(intentBytes),bindingDigest:hash(bindingBytes)};
}

/** 📜️ Records completion evidence while the original activation, data gate and both bindings are live. */
export async function recordNativePersistentStateTransferSettlementV1({activation,proof,data,parent,child,invocation,control,metadata}:Author):Promise<void>{
 const transfer=await readNativePersistentStateTransferActivationV1(activation,parent,invocation,control),paths=persistentStateHandoffLayoutV1(parent.root);
 const [state,inner,intent,charge,acceptance,nativeReceipt]=await Promise.all([outer(parent,control),readNativePersistentStateTransferredDataV1(data,activation,proof,parent,child,invocation,control),record(paths.intent,control),record(paths.charge,control),record(paths.acceptance,control),record(paths.nativeReceipt,control)]);
 if(transfer.allocationPhase!=="committed"||state.binding.allocation!==transfer.reservation.allocation.id||state.binding.receipt!==transfer.nativeReceiptSha256||state.layout.root!==child.root)throw Error("Exact committed State transfer required before settlement");
 const certificate:Certificate={version:1,allocation:state.binding.allocation,dataAllocation:inner.allocation,receipt:state.binding.receipt,outerIntent:state.intentDigest,outerBinding:state.bindingDigest,dataBinding:inner.bindingSha256,source:{sha256:transfer.incoming.sha256,byteLength:transfer.incoming.byteLength},markers:{intent:hash(intent),charge:hash(charge),acceptance:hash(acceptance),nativeReceipt:hash(nativeReceipt),data:inner.markerSha256??null}};
 await writePersistentStateRecordV1(paths.settlement,certificate,control,metadata);
 const final=await record(paths.settlement,control);
 if(!Buffer.from(final).equals(Buffer.from(JSON.stringify(certificate)+"\n")))throw Error("State settlement certificate changed");
}

async function withSettlementGate<T>(leaseDirectory:string,resource:string,control:ResourceLeaseControl,body:(check:()=>void)=>Promise<T>):Promise<T>{
 const gate=await acquireQueuedResourceLease({directory:leaseDirectory,resource,mode:"exclusive",owner:randomBytes(12).toString("hex"),signal:control.signal,control});
 let failed=false,failure:unknown;
 try{
  const proof=captureResourceLeaseWriterProofV1(gate,leaseDirectory,resource,control);
  const binding={directory:leaseDirectory,resource,path:resourceLeasePathV1(leaseDirectory,resource)};
  return await body(()=>{checkResourceLeaseControl(control);requireResourceLeaseWriterProofV1(proof,binding,control);});
 }catch(error){failed=true;failure=error;throw error;}
 finally{try{gate.release();}catch(error){if(failed&&!Object.is(error,failure))throw new AggregateError([failure,error],"State settlement and gate release failed");throw error;}}
}

/** 🪪️ Replays settlement from the durable certificate and removes its admission fence last. */
export function settleNativePersistentStateTransferV1(request:Parent&Readonly<{parentPolicy:NativeStoragePolicyV1}>):Promise<boolean>{
 const {parent,invocation,control}=request,parentPolicy=Object.freeze({...request.parentPolicy}),leaseDirectory=parentPolicy.leaseDirectory;
 requireIssuedResourceControlInvocationV1(control,invocation);
 requireNativePlatformImageV1(parent,control);
 if(parentPolicy.root!==parent.root||parentPolicy.capacityBytes!==parent.maximumPhysicalBytes||parent.filesystemBytes<policy.chargeBytes)throw Error("Actual State settlement parent required");
 return withNativeImageMetadataV1(parent,control,(metadata,actual)=>withSettlementGate(leaseDirectory,"persistent-state:"+parent.root,actual,async gate=>{
  const check=()=>{gate();requireNativePlatformImageV1(parent,actual);};
  const paths=persistentStateHandoffLayoutV1(parent.root);
  check();
  const certificateBytes=await readPersistentStateRecordV1(paths.settlement,actual);
  if(!certificateBytes)return false;
  const certificate=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(certificateBytes)) as Certificate;
  if(validateJsonSchemaSubset(schema,certificate,schema).length||await readPersistentStateRecordV1(paths.settlement+".new",actual))throw Error("Exact published State settlement certificate required");
  const [state,journal]=await Promise.all([outer(parent,actual),observeNativeStorageStateV1({policy:parentPolicy,control:actual,port:parent.port})]);
  const rows=journal.allocations.filter(row=>row.owner===policy.owner||row.owner.startsWith(policy.owner+":")),row=rows[0];
  if(rows.length!==1||!row||row.id!==certificate.allocation||row.owner!==owner||row.kind!=="persistent-state"||row.bytes!==policy.chargeBytes||row.phase!=="committed"||row.child||state.binding.allocation!==row.id||state.binding.receipt!==certificate.receipt||state.intentDigest!==certificate.outerIntent||state.bindingDigest!==certificate.outerBinding)throw Error("Committed State settlement binding changed");
  const reservation=await recoverNativeStorageReservationV1({policy:parentPolicy,control:actual,port:parent.port,id:row.id});
  const options={directory:state.layout.directory,leaseDirectory,filesystemBytes:policy.filesystemBytes,maximumPhysicalBytes:policy.maximumBackingBytes,control:actual};
  await withNativePersistentStateChildAuthorityV1(parent,reservation,actual,()=>withNativePlatformChildStorageV1(parent,options,(child,childControl)=>withNativeImageMetadataV1(child,childControl,(childMetadata,dataControl)=>withSettlementGate(leaseDirectory,"persistent-data:"+child.root,dataControl,async dataGate=>{
   const verify=()=>{check();dataGate();requireNativePlatformChildV1(parent,child,dataControl);};
   verify();
   const receiptPath=join(state.layout.directory,"image.json"),backing=await lstat(child.image),receipt=await record(receiptPath,dataControl);
   if(child.root!==state.layout.root||!backing.isFile()||backing.isSymbolicLink()||backing.nlink!==1||backing.dev!==state.binding.dev||backing.ino!==state.binding.ino||backing.size!==state.binding.size||hash(receipt)!==certificate.receipt)throw Error("Exact settled State Native backing changed");
   const innerPolicy={version:1 as const,root:child.root,leaseDirectory,capacityBytes:policy.maximumBackingBytes,maximumWorkspaceBytes:policy.filesystemBytes,maximumArtifactBytes:policy.filesystemBytes};
   const inner=await observeNativeStorageStateV1({policy:innerPolicy,control:dataControl,port:child.port}),data=inner.allocations[0],bindingPath=join(child.root,"data.binding.json");
   if(inner.allocations.length!==1||!data||data.id!==certificate.dataAllocation||data.child||hash(await record(bindingPath,dataControl))!==certificate.dataBinding)throw Error("Exact settled State data allocation changed");
   await readCommittedPersistentDataDirectoryV1(child.root,data,dataControl);
   await retirePersistentStateTransferMarkersV1([{path:join(child.root,"data.binding.transfer.json"),sha256:certificate.markers.data},{path:bindingPath+".transfer.new",sha256:null}],dataControl,childMetadata,verify);
   verify();
  }))));
  check();
  await reservation.recheck();
  await retirePersistentStateTransferMarkersV1([
   {path:paths.stage,sha256:null},
   {path:paths.nativeReceipt,sha256:certificate.markers.nativeReceipt},
   {path:paths.charge,sha256:certificate.markers.charge},
   {path:paths.intent,sha256:certificate.markers.intent},
   {path:paths.acceptance,sha256:certificate.markers.acceptance},
  ],actual,metadata,check);
  check();
  await writePersistentStateRecordV1(paths.completed,certificate,actual,metadata);
  const completed=await record(paths.completed,actual);
  if(!Buffer.from(completed).equals(Buffer.from(certificateBytes)))throw Error("State transfer completion changed");
  await retirePersistentStateTransferMarkersV1([{path:paths.settlement,sha256:hash(certificateBytes)}],actual,metadata,check);
  return true;
 }));
}

declare const completionBrand:unique symbol;
/** 🧬️ Proves a fully admitted destination that durably completed transfer of the authenticated source backing. */
export interface NativePersistentStateTransferCompletionV1{readonly[completionBrand]:true}
type CompletionScope={invocation:ScriptInvocation;custody:NativePersistentStateCustodyProofV1;source:Certificate["source"];digest:string;path:string;live:boolean};
const completions=new WeakMap<NativePersistentStateTransferCompletionV1,CompletionScope>();

/** 🪪️ Returns the transferred source claim only while the real completed destination remains in custody. */
export async function readNativePersistentStateTransferCompletionV1(token:NativePersistentStateTransferCompletionV1,invocation:ScriptInvocation,control:ResourceLeaseControl){
 const scope=token&&completions.get(token);
 if(!scope?.live||scope.invocation!==invocation)throw Error("Actual completed State transfer required");
 await requireNativePersistentStateCustodyProofV1(scope.custody,invocation,control);
 const bytes=await record(scope.path,control);
 if(hash(bytes)!==scope.digest)throw Error("Durable State transfer completion changed");
 await requireNativePersistentStateCustodyProofV1(scope.custody,invocation,control);
 return Object.freeze({source:scope.source,destinationSha256:scope.digest});
}

/** 🏦️ Retains ordinary destination State and its authenticated completion receipt through a source action. */
export function withNativePersistentStateTransferCompletionV1<T>(request:Parent&Readonly<{parentPolicy:NativeStoragePolicyV1}>,body:(proof:NativePersistentStateTransferCompletionV1,actual:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const {parent,invocation}=request,path=persistentStateHandoffLayoutV1(parent.root).completed;
 if(typeof body!=="function")throw Error("Actual State completion callback required");
 return withNativePersistentStateV1(request,(state,initial)=>withNativePersistentStateCustodyProofV1(state,invocation,initial,async(custody,actual)=>{
  const [bytes,current]=await Promise.all([record(path,actual),outer(parent,actual)]);
  const certificate=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)) as Certificate;
  if(validateJsonSchemaSubset(schema,certificate,schema).length||certificate.allocation!==current.binding.allocation||certificate.receipt!==current.binding.receipt||current.intentDigest!==certificate.outerIntent||current.bindingDigest!==certificate.outerBinding)throw Error("Completed transfer differs from ordinary State custody");
  const token=Object.freeze({}) as NativePersistentStateTransferCompletionV1,scope:CompletionScope={invocation,custody,source:Object.freeze({...certificate.source}),digest:hash(bytes),path,live:true};
  completions.set(token,scope);
  try{
   await readNativePersistentStateTransferCompletionV1(token,invocation,actual);
   const value=await body(token,actual);
   await readNativePersistentStateTransferCompletionV1(token,invocation,actual);
   return value;
  }finally{scope.live=false;}
 }));
}
