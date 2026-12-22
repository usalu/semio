import type {NativeImageRetainedCleanupV1,NativeImageCleanupFactsV1,NativeImageCleanupReadV1,NativeDisposableImageV1} from "../../../📋️contract/🟦️.ts";
export type {NativeImageRetainedCleanupV1,NativeImageCleanupFactsV1,NativeImageCleanupReadV1,NativeDisposableImageV1} from "../../../📋️contract/🟦️.ts";
import{nativeStorageBackendOfDirectoryV1,nativeStorageMountedAtV1}from"../../../🔌️backends/📋️contract/🟦️.ts";
import{dirname,join,resolve}from"node:path";
import{constants,type BigIntStats}from"node:fs";
import{open,lstat}from"node:fs/promises";
import{withArtifactDescriptorV1}from"../../../../../../../📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import storageSchema from"../../../🧬️schema/🔣️.json" with{type:"json"};
import{assertNativeSelectedDescriptorCustodyV1,observeNativeSelectedCensusV1,nativeSelectedDescriptorProtocolV1,type NativeSelectedDescriptorGuardV1}from"../../../../../💾️cache/📂️descriptors/🟦️.ts";
import{captureOwnedCommandResultV1}from"../../../../../../🎛️owned-execution/🟦️.ts";
import{requireNativeDirectoryUnusedV1}from"../../../📁️directory/🟦️.ts";
import type{NativeStorageBackingV1}from"../../../📜️journal/🟦️.ts";
import exportedSchema from"../🧬️schema/🔣️.json" with{type:"json"};
const protocol=Object.freeze({...exportedSchema.definitions.Protocol.const,operations:Object.freeze([...exportedSchema.definitions.Protocol.const.operations])});
/** 🧬️ Captures finite cleanup policy independently of mutable public schema DATA. */
export function nativeImageCleanupProtocolV1():typeof protocol{return protocol;}

import{withIssuedResourceOperationV1,withRequestedIssuedResourceControlV1,withAcceptedPhysicalCleanupV1,beginAcceptedPhysicalCleanupV1,requireIssuedResourceControlInvocationV1,requireIssuedResourceControlDescendantV1,requireIssuedResourceControlRefinementV1}from"../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import type{AcceptedPhysicalCleanupV1}from"../../../../../../🧭️routing/📥️invocation/🏃️process/🧹️cleanup/🟦️.ts";
import{checkResourceLeaseControl,requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl,type ResourceLeaseWriterProofV1}from"../../../../../../🔒️leases/🟦️.ts";
import type{NativeImageStorageV1}from"../../../🌐️platform/📋️contract/🟦️.ts";
import{readNativeStorageImageReservationV1,type NativeStorageReservationV1}from"../../../🟦️.ts";
import type{NativeStorageAllocationV1}from"../../../📜️journal/🟦️.ts";
/** 🔌️ Sequences physical owner implementations; supplied model ports confer no real Native authority. */
export interface NativeDisposableImagePortV1{open(control:ResourceLeaseControl,enrollment:AcceptedPhysicalCleanupV1):Promise<NativeImageStorageV1>;capture(image:NativeImageStorageV1,control:ResourceLeaseControl,enrollment:AcceptedPhysicalCleanupV1):NativeStorageBackingV1;retire(enrollment:AcceptedPhysicalCleanupV1,allocation:NativeStorageAllocationV1|undefined):Promise<void>;unresolved(failure:unknown):void;}
type DisposableScope={image:NativeImageStorageV1;control:ResourceLeaseControl;backing:NativeStorageBackingV1;accepting:boolean;allocation?:NativeStorageAllocationV1};
const disposableImages=new WeakMap<NativeDisposableImageV1,DisposableScope>();
/** 🪢️ Binds once to the actual reservation's privately captured port, backing and issuance phase. */
export function bindNativeDisposableImageAllocationV1(owner:NativeDisposableImageV1,reservation:NativeStorageReservationV1,control:ResourceLeaseControl):void{const scope=disposableImages.get(owner);if(!scope?.accepting||scope.allocation)throw Error("One accepting actual disposable allocation binding required");requireIssuedResourceControlRefinementV1(scope.control,control);scope.allocation=readNativeStorageImageReservationV1(reservation,control,scope.image.port,scope.backing);}
/** 🛟️ Funds terminal work before birth and joins only body descendants before private physical settlement. */
export function runNativeDisposableImageV1<T>(control:ResourceLeaseControl,resource:string,port:NativeDisposableImagePortV1,body:(image:NativeImageStorageV1,control:ResourceLeaseControl,owner:NativeDisposableImageV1)=>Promise<T>):Promise<T>{return withIssuedResourceOperationV1(control,()=>{const failures:unknown[]=[];let value:T|undefined,failed=false,primary:unknown;const retain=(error:unknown)=>{if(!failed){failed=true;primary=error;}if(!failures.some(prior=>Object.is(prior,error)))failures.push(error);},finish=()=>{if(failed)throw primary;return value as T;};return withAcceptedPhysicalCleanupV1(control,{version:1,kind:"native-image",resource,reserveMilliseconds:protocol.disposableReserveMilliseconds},async(enrollment,actual)=>{let scope:DisposableScope|undefined,opened:NativeImageStorageV1|undefined;try{opened=await port.open(actual,enrollment);const image=opened,backing=port.capture(image,actual,enrollment),owner=Object.freeze({})as NativeDisposableImageV1;scope={image,control:actual,backing,accepting:true};disposableImages.set(owner,scope);checkResourceLeaseControl(actual);value=await body(image,actual,owner);checkResourceLeaseControl(actual);}catch(error){retain(error);}if(scope)scope.accepting=false;if(opened)try{await opened.close();}catch(error){retain(error);}try{await beginAcceptedPhysicalCleanupV1(enrollment);}catch(error){retain(error);}try{await port.retire(enrollment,scope?.allocation);}catch(error){const include=(value:unknown)=>{if(failures.some(prior=>Object.is(prior,value)))return;if(value instanceof AggregateError)for(const item of value.errors)include(item);else retain(value);};include(error);try{port.unresolved(error);}catch(secondary){retain(secondary);}}}).then(finish,error=>{const include=(value:unknown)=>{if(failures.some(prior=>Object.is(prior,value)))return;if(value instanceof AggregateError)for(const item of value.errors)include(item);else retain(value);};include(error);return finish();});});}

import{nativeStorageStateV1,nativeStorageEventV1}from"../../../📜️journal/🟦️.ts";
/** 📜️ Derives exact retirement bytes only for an empty image or its sole authentically bound allocation. */
export function nativeDisposableJournalV1(bytes:Uint8Array,capacity:number,allocation:NativeStorageAllocationV1|undefined):Uint8Array{const text=new TextDecoder("utf-8",{fatal:true}).decode(bytes);if(text&&!text.endsWith("\n"))throw Error("Complete disposable allocation journal required");let state=nativeStorageStateV1();for(const line of text?text.slice(0,-1).split("\n"):[])state=nativeStorageEventV1(state,JSON.parse(line),capacity);if(state.allocations.length!==(allocation?1:0))throw Error("Exact disposable allocation census required");if(!allocation)return bytes.slice();const held=state.allocations[0]!;if((["id","owner","kind","bytes"]as const).some(key=>held[key]!==allocation[key])||held.kind==="persistent-state")throw Error("Exact disposable allocation identity required");let suffix="";if(held.phase!=="retiring"){const event={type:"retiring"as const,id:held.id};state=nativeStorageEventV1(state,event,capacity);suffix+=JSON.stringify(event)+"\n";}state=nativeStorageEventV1(state,{type:"retired",id:held.id},capacity);if(state.allocations.length)throw Error("Disposable allocations remain held");return Buffer.from(text+suffix+JSON.stringify({type:"retired",id:held.id})+"\n");}

import{requireNativeStorageReservationV1,withNativeStorageFundedChildReservationV1,settledNativeNoAppendFundingRefusalV1,settleEnteredNativeStorageFundedChildV1,retainNativeStorageFundedChildV1,type NativeStorageFailedBirthRetirementV1}from"../../../🟦️.ts";
import type{NativeStorageChildRequestV1}from"../../../📜️journal/🟦️.ts";
import{readNativeStorageFundedFactoryV1,type NativeStorageChildFundingV1}from"../../../🌱️birth/🟦️.ts";
import type{NativeFixedPlatformOptionsV1}from"../../../🔌️port/🟦️.ts";
/** 🧰️ Identifies the allocated child and its live sibling writer during physical staging. */
export type NativeFundedImageStageReceiptV1=Readonly<{receiptSha256:string}>;
type NativeFundedImageAuthorityV1=Readonly<{reservation:NativeStorageReservationV1;request:NativeStorageChildRequestV1;issuance:ResourceLeaseControl;control:ResourceLeaseControl;writer:ResourceLeaseWriterProofV1;check():void}>;
export type NativeFundedImageStageV1=(authority:NativeFundedImageAuthorityV1)=>Promise<NativeFundedImageStageReceiptV1|void>;
type NativeFundedMountObservationV1=Readonly<{image:string;root:string;device:string;mountedDevice:number;backingIdentity:string;receiptSha256:string}>;
/** 🔍️ Checks the observed mount while the original funded creator still owns the sibling writer. */
export type NativeFundedImageMountedVerificationV1=(authority:NativeFundedImageAuthorityV1&Readonly<{observation:NativeFundedMountObservationV1}>)=>Promise<void>;
type NativeFundedCreatorMountedVerificationV1=(writer:ResourceLeaseWriterProofV1,writerControl:ResourceLeaseControl,observation:NativeFundedMountObservationV1,checkMounted:()=>void)=>Promise<void>;
type NativeFundedCreatorStageV1=(writer:ResourceLeaseWriterProofV1,writerControl:ResourceLeaseControl,checkCreator:()=>void)=>Promise<Readonly<{receiptSha256:string;totalChargeBytes:number;owner:string}>|void>;
/** 🖼️ Actual backends keep their private EX and failed-preparation settlement inside these callbacks. */
export interface NativeFundedImagePortV1{prepare(control:ResourceLeaseControl,enrollment:AcceptedPhysicalCleanupV1):Promise<void>;open(request:NativeStorageChildRequestV1,control:ResourceLeaseControl,stage?:NativeFundedCreatorStageV1,verifyMounted?:NativeFundedCreatorMountedVerificationV1):Promise<NativeImageStorageV1>;settle(enrollment:AcceptedPhysicalCleanupV1):Promise<NativeStorageFailedBirthRetirementV1|undefined>;finish?(enrollment:AcceptedPhysicalCleanupV1,retirement:NativeStorageFailedBirthRetirementV1):Promise<void>;unresolved(failure:unknown):void;}
/** 🎚️ Uses a live writer descendant without dropping restrictions inherited from the original allocation issuance. */
function withNativeFundedImageWriterControlV1<T>(issuance:ResourceLeaseControl,writerControl:ResourceLeaseControl,run:(control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 let base=writerControl;
 try{requireIssuedResourceControlDescendantV1(writerControl,issuance);base=issuance;}catch{}
 requireIssuedResourceControlRefinementV1(issuance,base);
 return withRequestedIssuedResourceControlV1(base,0,run);
}

/** ⏱️ Bounds the retirement of a failed funded birth: a retirement that waits for something it never gets would leave the process idle after the original failure, so the original failure is reported instead and the birth stays recorded as unresolved for the recovery of the next setup. The timer never outlives the settlement.
 * @see ./🧪️tests/🔣️bounded.json */
export async function boundNativeFailedBirthSettlementV1<T>(settlement:Promise<T>,milliseconds:number):Promise<T>{
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{return await Promise.race([settlement,new Promise<never>((_,reject)=>{timer=setTimeout(()=>reject(Error("Failed funded birth retirement did not settle within "+Math.round(milliseconds/1000)+" s; the birth stays unresolved for recovery / Die Ausmusterung der gescheiterten Geburt wurde nicht innerhalb von "+Math.round(milliseconds/1000)+" s abgeschlossen; die Geburt bleibt zur Wiederherstellung ungelöst")),milliseconds);})]);}
 finally{clearTimeout(timer);settlement.catch(()=>{});}
}

type NoAppendRefusal=Readonly<{cause:Error;leaseDirectory:string;resource:string}>;
const nativeNoAppendRefusalsV1=new WeakMap<object,NoAppendRefusal>();

/** 🕰️ Yields a once-settled journal contention fact issued by the original funded image owner. */
export function readNativeNoAppendFundingRefusalV1(error:unknown):NoAppendRefusal|undefined{
 return typeof error==="object"&&error!==null?nativeNoAppendRefusalsV1.get(error):undefined;
}

/** 🏦️ Joins real durable birth and reader close before the same preaccepted cleanup phase begins. */
export function runNativeFundedImageV1<T>(parent:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,fundingInput:NativeStorageChildFundingV1,port:NativeFundedImagePortV1,body:(image:NativeImageStorageV1,reservation:NativeStorageReservationV1,control:ResourceLeaseControl)=>Promise<T>,stage?:NativeFundedImageStageV1,verifyMounted?:NativeFundedImageMountedVerificationV1):Promise<T>{if(verifyMounted&&!stage)throw Error("Mounted verification requires funded staging");const captured=readNativeStorageFundedFactoryV1(input,fundingInput),options=captured.options,funding=captured.funding;requireIssuedResourceControlInvocationV1(options.control,funding.invocation);return withIssuedResourceOperationV1(options.control,()=>{let failed=false,primary:unknown,value:T|undefined;let refusal:NoAppendRefusal|undefined;const failures:unknown[]=[],retain=(error:unknown)=>{if(!failed){failed=true;primary=error;}if(!failures.some(value=>Object.is(value,error)))failures.push(error);},finish=()=>{if(failed){if(refusal&&failures.length===1)nativeNoAppendRefusalsV1.set(refusal.cause,refusal);if(failures.length>1)throw new AggregateError(failures,"Native funded image and cleanup failed");throw primary;}return value as T;};return withAcceptedPhysicalCleanupV1(options.control,{version:1,kind:"native-image",resource:"native-fixed-image:"+options.directory,reserveMilliseconds:protocol.disposableReserveMilliseconds},async(enrollment,actual)=>{let fundingStarted=false,opened:NativeImageStorageV1|undefined;try{await port.prepare(actual,enrollment);fundingStarted=true;await withNativeStorageFundedChildReservationV1({policy:funding.policy,port:parent.port,control:actual,bodyControl:actual,invocation:funding.invocation,enrollment,owner:funding.owner,bytes:captured.bytes,child:{directory:options.directory,filesystemBytes:options.filesystemBytes,maximumPhysicalBytes:options.maximumPhysicalBytes,policySha256:funding.policySha256}},async(reservation,request,selected)=>{
 let accepting=true,staging:ReturnType<NativeFundedCreatorStageV1>|undefined,mounting:Promise<void>|undefined;
 const checkHeld=(writer:ResourceLeaseWriterProofV1,control:ResourceLeaseControl)=>{
  requireNativeStorageReservationV1(reservation,control);
  requireIssuedResourceControlRefinementV1(selected,control);
  const resource="native-fixed-image:"+request.directory;
  requireResourceLeaseWriterProofV1(writer,{directory:options.leaseDirectory,resource,path:resourceLeasePathV1(options.leaseDirectory,resource)},control);
 };
 const create:NativeFundedCreatorStageV1|undefined=stage&&((writer,writerControl,checkCreator)=>{
  if(!accepting||staging)throw Error("One live funded stager required");
  staging=withNativeFundedImageWriterControlV1(selected,writerControl,async control=>{
   let live=true;
   const check=()=>{
    if(!live)throw Error("Funded staging ended");
    checkHeld(writer,control);
    checkCreator();
   };
   try{
    check();await parent.recheck(selected);check();
    const receipt=await stage(Object.freeze({reservation,request,issuance:selected,control,writer,check}));
    const receiptSha256=receipt?receipt.receiptSha256:undefined;
    check();await parent.recheck(selected);check();
    if(receiptSha256!==undefined){
     if(!/^[a-f0-9]{64}$/u.test(receiptSha256))throw Error("Exact funded staged receipt digest required");
     return Object.freeze({receiptSha256,totalChargeBytes:reservation.allocation.bytes,owner:reservation.allocation.owner});
    }
   }finally{live=false;}
  });
  void staging.catch(()=>{});
  return staging;
 });
 const mounted:NativeFundedCreatorMountedVerificationV1|undefined=verifyMounted&&((writer,writerControl,observed,checkMounted)=>{
  if(!accepting||mounting||!staging)throw Error("One live mounted verification after funded staging required");
  const pendingStaging=staging;
  mounting=withNativeFundedImageWriterControlV1(selected,writerControl,control=>verifyNativeFundedMountedObservationV1({
   reservation,request,issuance:selected,control,writer,
   staging:pendingStaging,observed,verifyMounted,
   check:()=>{checkHeld(writer,control);checkMounted();},
   recheckParent:()=>parent.recheck(selected),
  }));
  void mounting.catch(()=>{});
  return mounting;
 });
 try{opened=create?await port.open(request,selected,create,mounted):await port.open(request,selected);}catch(error){retain(error);}finally{accepting=false;}
 if(create)try{if(!staging)throw Error("Actual funded staging required before reader handoff");await staging;}catch(error){retain(error);}
 if(mounted)try{if(!mounting)throw Error("Actual mounted verification required before reader handoff");await mounting;}catch(error){retain(error);}
 if(!failed&&opened)try{value=await body(opened,reservation,selected);checkResourceLeaseControl(selected);}catch(error){retain(error);}
 if(opened)try{await opened.close();}catch(error){retain(error);}if(failed)throw primary;return value as T;});}catch(error){retain(error);}try{await beginAcceptedPhysicalCleanupV1(enrollment);}catch(error){retain(error);}if(failed){let settled=false,retirement:NativeStorageFailedBirthRetirementV1|undefined;try{retirement=await boundNativeFailedBirthSettlementV1(port.settle(enrollment),protocol.failedBirthSettlementMilliseconds);settled=true;}catch(error){retain(error);try{port.unresolved(error);}catch(secondary){retain(secondary);}}if(settled&&fundingStarted)try{if(retirement){await settleEnteredNativeStorageFundedChildV1(enrollment,retirement);if(port.finish)await port.finish(enrollment,retirement);}else await retainNativeStorageFundedChildV1(enrollment);if(failures.length===1)refusal=await settledNativeNoAppendFundingRefusalV1(enrollment,primary);}catch(error){retain(error);try{port.unresolved(error);}catch(secondary){retain(secondary);}}}}).then(finish,error=>{const include=(value:unknown)=>{if(failures.some(prior=>Object.is(prior,value)))return;if(value instanceof AggregateError)for(const item of value.errors)include(item);else retain(value);};include(error);return finish();});});}

/** 📍️ Holds authenticated writer and mount checks only during the matching verification callback. */
async function verifyNativeFundedMountedObservationV1(input:Readonly<Omit<NativeFundedImageAuthorityV1,"check">&{
 staging:ReturnType<NativeFundedCreatorStageV1>;
 observed:NativeFundedMountObservationV1;
 verifyMounted:NativeFundedImageMountedVerificationV1;
 check():void;
 recheckParent():Promise<void>;
}>):Promise<void>{
 const {reservation,request,issuance,control,writer,staging,observed,verifyMounted}=input,observation=Object.freeze({...observed});
 const staged=await staging;
 if(!staged||staged.receiptSha256!==observation.receiptSha256)throw Error("Original funded staged digest required for mounted verification");
 const directory=request.directory;
 if(resolve(directory)!==directory||observation.image!==join(directory,"fixed.dmg")||observation.root!==join(directory,"m"))
  throw Error("Original funded mounted image and root required");
 let live=true,checks=0;
 const check=()=>{
  if(!live)throw Error("Funded mounted verification ended");
  if(++checks>protocol.mountedVerificationMaximumChecks)throw Error("Funded mounted verification check budget exhausted");
  input.check();
 };
 try{
  check();await input.recheckParent();check();
  await verifyMounted(Object.freeze({reservation,request,issuance,control,writer,observation,check}));
  check();await input.recheckParent();check();
 }finally{live=false;}
}

type NativeTerminalDescriptorV1=Readonly<{stamp:BigIntStats;guard:NativeSelectedDescriptorGuardV1;recheck():Promise<void>}>;
const sameNativeTerminalDescriptorV1=(a:BigIntStats,b:BigIntStats)=>a.dev===b.dev&&a.ino===b.ino&&a.mode===b.mode&&a.size===b.size&&a.nlink===b.nlink&&a.mtimeNs===b.mtimeNs&&a.ctimeNs===b.ctimeNs;
async function withNativeTerminalDescriptorV1<T>(path:string,type:"DIR"|"REG",control:ResourceLeaseControl,body:(held:NativeTerminalDescriptorV1)=>Promise<T>):Promise<T>{checkResourceLeaseControl(control);const stamp=await lstat(path,{bigint:true});checkResourceLeaseControl(control);if(stamp.isSymbolicLink()||!(type==="DIR"?stamp.isDirectory():stamp.isFile()))throw Error("Exact selected Native descriptor type required");return withArtifactDescriptorV1(()=>open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0)),async handle=>{const recheck=async()=>{checkResourceLeaseControl(control);const actual=await handle.stat({bigint:true});checkResourceLeaseControl(control);const named=await lstat(path,{bigint:true});checkResourceLeaseControl(control);if(!sameNativeTerminalDescriptorV1(stamp,actual)||!sameNativeTerminalDescriptorV1(stamp,named))throw Error("Actual selected Native descriptor identity changed");};await recheck();const held=Object.freeze({stamp,guard:Object.freeze({fd:handle.fd,path,type}),recheck}),value=await body(held);await recheck();return value;});}
/** 🔎️ Requires complete mounted readers before detach and exact backing readers after kernel inactivity. */
export async function requireNativeSuccessfulChildReadersV1(directory:string,image:Readonly<{root:string;image:string}>,control:ResourceLeaseControl,phase:"mounted"|"inactive"):Promise<void>{checkResourceLeaseControl(control);if(phase!=="mounted"&&phase!=="inactive")throw Error("Closed terminal Native descriptor phase required");if(process.platform==="win32"){if(directory!==resolve(directory)||image.root!==join(directory,"m"))throw Error("Exact terminal Native image layout required");requireNativeDirectoryUnusedV1([directory,phase==="mounted"?image.root:join(directory,"v")]);checkResourceLeaseControl(control);return;}if(process.platform!=="darwin"&&process.platform!=="linux")throw Error("Complete terminal Native descriptor census unavailable");const mounted=nativeStorageMountedAtV1(directory);if(directory!==resolve(directory)||image.root!==join(directory,"m")||image.image!==join(directory,nativeStorageBackendOfDirectoryV1(directory).backingFilename))throw Error("Exact terminal Native image layout required");const bounds=nativeSelectedDescriptorProtocolV1(),output={maximumBytes:bounds.maximumBytes,maximumLines:bounds.maximumLines},cwd=dirname(directory),observe=async(held:readonly NativeTerminalDescriptorV1[],selection:"filesystem"|"exact-files",args:string[],files:readonly NativeSelectedDescriptorGuardV1[])=>{for(const guard of held)await guard.recheck();await observeNativeSelectedCensusV1(async()=>{const result=await captureOwnedCommandResultV1("lsof",["-nP","-F0pcfatn",...args],cwd,{control,output});checkResourceLeaseControl(control);assertNativeSelectedDescriptorCustodyV1({...result,reason:"exit"},{selection,pid:process.pid,files});},protocol.censusAttempts,protocol.censusBackoffMilliseconds,control.signal);for(const guard of held)await guard.recheck();};await withNativeTerminalDescriptorV1(directory,"DIR",control,async heldDirectory=>{if(phase==="mounted")return withNativeTerminalDescriptorV1(image.root,"DIR",control,async heldRoot=>{if(mounted&&heldRoot.stamp.dev===heldDirectory.stamp.dev)throw Error("Actual dedicated selected Native filesystem required");const held=[heldDirectory,heldRoot];await observe(held,"filesystem",mounted?["+f","--",image.root]:["-Q","+D",image.root],[heldRoot.guard]);await observe(held,"exact-files",["-f","--",directory],[heldDirectory.guard]);});return withNativeTerminalDescriptorV1(image.image,"REG",control,heldBacking=>withNativeTerminalDescriptorV1(image.root,"DIR",control,async heldRoot=>{if(heldDirectory.stamp.dev!==heldBacking.stamp.dev||heldRoot.stamp.dev!==heldBacking.stamp.dev)throw Error("Actual inactive Native backing and underlying root required");await observe([heldDirectory,heldBacking,heldRoot],"exact-files",["-f","--",image.image,directory,image.root],[heldBacking.guard,heldDirectory.guard,heldRoot.guard]);}));});}
/** 🧲️ Discardable bounded allocations remain physically covered until the enclosing image is actually removed. */
export function nativeSuccessfulChildJournalV1(bytes:Uint8Array,capacity:number):void{if(bytes.byteLength>storageSchema.definitions.ImageProtocol.const.journalMaximumBytes||!Number.isSafeInteger(capacity)||capacity<1)throw Error("Finite successful child journal required");const text=new TextDecoder("utf-8",{fatal:true}).decode(bytes);if(text&&!text.endsWith("\n"))throw Error("Complete successful child journal required");let state=nativeStorageStateV1();for(const line of text?text.slice(0,-1).split("\n"):[])state=nativeStorageEventV1(state,JSON.parse(line),capacity);if(state.allocations.some(row=>row.child))throw Error("Nested Native child custody remains held");}

/** 🧿️ Proves exact inactive capsule readers without accepting any publication or reset receipt. */
export async function requireNativeInactiveCapsuleReadersV1(directory:string,entries:readonly Readonly<{name:string;type:"DIR"|"REG"}>[],control:ResourceLeaseControl):Promise<void>{
 checkResourceLeaseControl(control);if(process.platform!=="darwin"||directory!==resolve(directory)||directory.length>256||!Array.isArray(entries)||entries.length>protocol.maximumInactiveCapsuleEntries||new Set(entries.map(row=>row.name)).size!==entries.length||entries.some(row=>!row||typeof row.name!=="string"||!row.name||row.name==="."||row.name===".."||/[\\/\u0000-\u001f\u007f]/u.test(row.name)||join(directory,row.name).length>256||row.type!=="DIR"&&row.type!=="REG"))throw Error("Qualified bounded inactive capsule descriptor observation required");
 const selected=Object.freeze(entries.map(row=>Object.freeze({name:row.name,type:row.type}))),bounds=nativeSelectedDescriptorProtocolV1();await withNativeTerminalDescriptorV1(directory,"DIR",control,async heldDirectory=>{const visit=async(index:number,held:readonly NativeTerminalDescriptorV1[]):Promise<void>=>{if(index<selected.length){const row=selected[index]!;return withNativeTerminalDescriptorV1(join(directory,row.name),row.type,control,child=>visit(index+1,[...held,child]));}if(held.some(row=>row.stamp.dev!==heldDirectory.stamp.dev))throw Error("Actual inactive same-volume Native capsule required");for(const row of held)await row.recheck();const result=await captureOwnedCommandResultV1("lsof",["-nP","+w","-F0pcfatn","-f","--",directory,...selected.map(row=>join(directory,row.name))],dirname(directory),{control,output:{maximumBytes:bounds.maximumBytes,maximumLines:bounds.maximumLines}});checkResourceLeaseControl(control);try{assertNativeSelectedDescriptorCustodyV1({...result,reason:"exit"},{selection:"exact-files",pid:process.pid,files:held.map(row=>row.guard)});}catch(error){throw error;}for(const row of held)await row.recheck();};await visit(0,[heldDirectory]);});
}
