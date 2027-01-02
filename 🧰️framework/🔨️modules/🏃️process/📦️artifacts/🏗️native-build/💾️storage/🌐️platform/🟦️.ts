import{requireNativeStorageRootCapabilityV1}from"../🛂️root-capability/🟦️.ts";
import{nativeRecoveredChildRetirementFailureV1}from"./🧾️failure/🟦️.ts";
import{captureNativeRecomputableRetirementV1,readNativeRecomputableRetirementV1,resumeNativeRecomputableRetirementV1,withNativeRecomputableRetirementCoordinatorV1,requireNativeRecomputableRetirementSettledV1,type NativePlatformRecomputableRetirementV1,type NativeRecomputableRetirementObserverV1,type NativeRetirementPortsV1}from"../🧹️whole/🟦️.ts";
import{holdNativeLiveChildV1}from"../🧷️live-children/🟦️.ts";
import{nativeStorageMappingResourceV1}from"../🔒️mapping/🟦️.ts";
import{openNativeExistingRemountingV1}from"../🧹️cleanup/🎛️command/🪫️unmounted/🟦️.ts";
export type{NativePlatformRecomputableRetirementV1,NativeRecomputableRetirementProgressV1,NativeRecomputableRetirementObserverV1}from"../🧹️whole/🟦️.ts";
import{observeExistingNativeStorageStateV1,type NativeStorageExistingSnapshotV1}from"../🟦️.ts";
import{acceptNativeStorageCleanupV1,requireNativeStorageChildCleanupV1,settleSuccessfulNativeStorageChildV1,settleAbsentNativeStorageChildV1,settleVerifiedNativeStorageChildV1,withNativeStorageCleanupV1,readNativeStorageReservationPolicyV1,type NativeStorageCleanupV1}from"../🟦️.ts";
import{withIssuedResourceOperationV1,withAcceptedPhysicalCleanupV1,beginAcceptedPhysicalCleanupV1,requireIssuedResourceControlInvocationV1}from"../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{readNativeStorageFundedFactoryV1,type NativeStorageChildFundingV1}from"../🌱️birth/🟦️.ts";
import{requireIssuedResourceControlRefinementV1}from"../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import type{AcceptedPhysicalCleanupV1}from"../../../../🧭️routing/📥️invocation/🏃️process/🧹️cleanup/🟦️.ts";
import type{NativeImageRetainedCleanupV1,NativeImageCleanupFactsV1,NativeImageCleanupReadV1,NativeFundedImageStageV1,NativeFundedImageMountedVerificationV1}from"../🧹️cleanup/♻️retirement/📋️contract/🟦️.ts";
import{existingResourceLeasesPublishedV1,acquireQueuedResourceLease,captureResourceLeaseWriterProofV1,checkResourceLeaseControl,requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl,type ResourceLeaseWriterProofV1}from"../../../../🔒️leases/🟦️.ts";
import{isNativePersistentStateChildV1}from"./🔒️state-child/🟦️.ts";
import{randomBytes}from"node:crypto";
import type {NativeFixedPlatformOptionsV1} from "../🔌️port/🟦️.ts";
import "../🔌️backends/🧩️builtin/🟦️.ts";
import {requireDarwinHostCommitmentV1,type DarwinHostCommitmentV1} from "../🍎️host/🧮️commitment/🟦️.ts";
import {nativeStorageBackendOfDirectoryV1,nativeStorageOperationsV1,type NativeStorageSelectionV1} from "../🔌️backends/📋️contract/🟦️.ts";
import type {NativeImageStorageV1,NativeImageMaintenanceRequestV1,NativeImageRetirementRequestV1,NativeImageMaintenanceCustodyV1} from "./📋️contract/🟦️.ts";
export {nativeImageRootV1,requireNativeStoragePathV1,requireNativeStorageChildPathV1} from "./📋️contract/🟦️.ts";
export type {NativeImageStorageV1,NativeImageMaintenanceRequestV1,NativeImageRetirementRequestV1};
export type {NativeImageMaintenanceWaitObservationV1,NativeImageMaintenanceWaitObserverV1} from "./📋️contract/🟦️.ts";

/** 🧭️ Selects the observed backend under the effective selection while preserving retained retirement access. */
function nativePlatformBackendV1(directory:string,selection:NativeStorageSelectionV1|undefined,reuse:boolean):string{return nativeStorageBackendOfDirectoryV1(directory,selection,reuse).id;}


/** 🌐️ Opens the host's actual finite backing while preserving original system capability admission. */
/** 💿️ Opens the mounted Darwin adapter only while the host owner retains funding for this exact backing. */
export async function openNativePlatformHostFundedDarwinStorageV1(input:NativeFixedPlatformOptionsV1,commitment:DarwinHostCommitmentV1):Promise<NativeImageStorageV1>{
 const options=Object.freeze({...input}),verify=()=>requireDarwinHostCommitmentV1(commitment,options.directory,options.maximumPhysicalBytes,options.control);
 verify();
 requireNativeRecomputableRetirementSettledV1(options.directory,options.control);
 const image=await nativeStorageOperationsV1("mounted-image").open(options);
 try{
  verify();const registered=registerNativePlatformImageV1(image,options,"mounted-image");
  const {bindDarwinHostCommitmentV1}=await import("../🍎️host/🧮️commitment/🟦️.ts");
  await bindDarwinHostCommitmentV1(commitment,registered,options);verify();
  return registered;
 }
 catch(error){try{await image.close();}catch(closeError){throw new AggregateError([error,closeError],"Funded Darwin backing validation and close failed");}throw error;}
}
export async function openNativePlatformStorageV1(options:NativeFixedPlatformOptionsV1,selection?:NativeStorageSelectionV1):Promise<NativeImageStorageV1>{options=Object.freeze({...options});requireNativeRecomputableRetirementSettledV1(options.directory,options.control);const backend=nativePlatformBackendV1(options.directory,selection,false);const image=await nativeStorageOperationsV1(backend).open(options);return registerNativePlatformImageV1(image,options,backend);}

/** 🧭️ Opens an existing mounted-image backing for recovery without creating a capsule or queueing behind an image holder; a backend without mounted images refuses. */
export function openExistingNativePlatformImageV1(input:NativeFixedPlatformOptionsV1,mode:"mounted"|"maintenance"):Promise<NativeImageStorageV1>{
 return openExistingPlatformBackingV1(input,mode);
}

/** 🔁️ Opens a published backing and remounts it under the same admitted operation when needed. */
export function openRemountedExistingNativePlatformImageV1(input:NativeFixedPlatformOptionsV1):Promise<NativeImageStorageV1>{
 return openNativeExistingRemountingV1(mode=>openExistingPlatformBackingV1(input,mode));
}

async function openExistingPlatformBackingV1(input:NativeFixedPlatformOptionsV1,mode:"mounted"|"maintenance"|"remounting"):Promise<NativeImageStorageV1>{
 const options=Object.freeze({...input}),backend=nativePlatformBackendV1(options.directory,undefined,false),operations=nativeStorageOperationsV1(backend);
 requireNativeRecomputableRetirementSettledV1(options.directory,options.control);
 return registerNativePlatformImageV1(await operations.openExisting(options,mode),options,backend);
}

/** 🗜️ Runs one body inside the selected backend's actual finite backing and its accepted physical cleanup. The body receives the cleanup's body control on every host, so a failure inside it is contained by the cleanup and settles with the backing's close instead of failing the admission of the original that owns it. */
export function withNativePlatformImageStorageV1<T>(options:NativeFixedPlatformOptionsV1,run:(image:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>,selection?:NativeStorageSelectionV1):Promise<T>{
 return nativeStorageOperationsV1(nativePlatformBackendV1(options.directory,selection,false)).withStorage(options,run,opened=>openNativePlatformStorageV1(opened,selection));
}

/** 🧭️ Creates consumer custody while bounded preparation remains an authenticated refinement of that same owner. */
export function openPreparedNativePlatformStorageV1(options:NativeFixedPlatformOptionsV1,preparation:ResourceLeaseControl,selection?:NativeStorageSelectionV1):Promise<NativeImageStorageV1>{requireIssuedResourceControlRefinementV1(options.control,preparation);if(checkResourceLeaseControl(preparation)===null)throw Error("Finite Native preparation control required");return openNativePlatformStorageV1(Object.freeze({...options,preparationControl:preparation}),selection);}

/** ♻️ Retires only an exclusively held exact native backing through its declared host protocol. */
export async function retireNativePlatformStorageV1(options:NativeFixedPlatformOptionsV1,request?:NativeImageRetirementRequestV1,selection?:NativeStorageSelectionV1):Promise<boolean>{requireNativeStorageRootCapabilityV1(options.directory,"retire-storage");requireNativeImageEnvelopeV1(options);const admitted=readNativeImageRetirementRequestV1(request??{version:1,wait:true});return nativeStorageOperationsV1(nativePlatformBackendV1(options.directory,selection,true)).retire(options,admitted);}

import {nativeImageRootV1,requireNativeImageEnvelopeV1,readNativeImageRetirementRequestV1} from "./📋️contract/🟦️.ts";
import {existsSync} from "node:fs";
import { refuseNativeBuildV1 } from "../../📖️texts/🟦️.ts";

const platformImages=new WeakMap<NativeImageStorageV1,Readonly<{backend:string;opening:Readonly<{directory:string;leaseDirectory:string;filesystemBytes:number;maximumPhysicalBytes:number;maximumLeaseDatabaseBytes?:number}>;control:ResourceLeaseControl;directory:string;leaseDirectory:string;root:string;image:string;maximumPhysicalBytes:number;filesystemBytes:number;port:NativeImageStorageV1["port"];recheck:NativeImageStorageV1["recheck"];close:NativeImageStorageV1["close"];maintenance:NativeImageStorageV1["withExclusiveMaintenance"]}>>();
const platformChildren=new WeakMap<NativeImageStorageV1,NativeImageStorageV1>();
/** 🖼️ Retains only the actual canonical platform result through its authentic Native operation. */
export function requireNativePlatformImageV1(image:NativeImageStorageV1,control:ResourceLeaseControl):void{const scope=platformImages.get(image);if(!scope||scope.root!==image.root||scope.image!==image.image||scope.maximumPhysicalBytes!==image.maximumPhysicalBytes||scope.filesystemBytes!==image.filesystemBytes||scope.port!==image.port||scope.recheck!==image.recheck||scope.close!==image.close||scope.maintenance!==image.withExclusiveMaintenance)throw Error("Exact canonical Native image required");requireIssuedResourceControlRefinementV1(scope.control,control);}
/** 💻️ Requires the private opening policy to match an exact domain-owned partition declaration. */
export function requireNativePlatformImageBindingV1(image:NativeImageStorageV1,control:ResourceLeaseControl,expected:Readonly<{directory:string;leaseDirectory:string;filesystemBytes:number;maximumPhysicalBytes:number}>):void{requireNativePlatformImageV1(image,control);const scope=platformImages.get(image)!.opening;if(scope.directory!==expected.directory||scope.leaseDirectory!==expected.leaseDirectory||scope.filesystemBytes!==expected.filesystemBytes||scope.maximumPhysicalBytes!==expected.maximumPhysicalBytes)throw Error("Exact canonical Native image opening binding required");}
/** 🔐️ Requires the privately enrolled image and its matching live original exclusive lease. */
export function requireNativePlatformImageWriterV1(image:NativeImageStorageV1,custody:NativeImageMaintenanceCustodyV1):void{
 if(custody.kind!=="kernel-ex")throw Error("Actual canonical Native image writer required");requireNativePlatformImageV1(image,custody.control);const scope=platformImages.get(image)!,resource="native-fixed-image:"+scope.directory;requireResourceLeaseWriterProofV1(custody.proof,{directory:scope.leaseDirectory,resource,path:resourceLeasePathV1(scope.leaseDirectory,resource)},custody.control);
}
/** 💿️ Joins actual Native descendants beneath the captured canonical image. */
export function withNativePlatformImageOperationV1<T>(image:NativeImageStorageV1,control:ResourceLeaseControl,body:(actualControl:ResourceLeaseControl)=>Promise<T>):Promise<T>{requireNativePlatformImageV1(image,control);return platformImages.get(image)!.port.withOperation(control,body);}
const platformCleanups=new WeakMap<NativeImageRetainedCleanupV1,Readonly<{backend:string;token:NativeImageRetainedCleanupV1}>>();
/** 🪪️ Names the backend that issued one canonical image. */
export function nativePlatformImageBackendV1(image:NativeImageStorageV1):string{const scope=platformImages.get(image);if(!scope)throw Error("Actual Native platform image required");return scope.backend;}
/** 🛟️ Binds genuine canonical image custody to its exact already funded body before cleanup starts. */
export function captureNativePlatformImageCleanupV1(image:NativeImageStorageV1,body:ResourceLeaseControl,enrollment:AcceptedPhysicalCleanupV1):NativeImageRetainedCleanupV1{requireNativePlatformImageV1(image,body);const backend=nativePlatformImageBackendV1(image),actual=nativeStorageOperationsV1(backend).captureCleanup(image,body,enrollment),token=Object.freeze({})as NativeImageRetainedCleanupV1;platformCleanups.set(token,Object.freeze({backend,token:actual}));return token;}
/** 📖️ Dispatches only privately issued provider custody; immutable observations never become a Native port. */
export function withNativePlatformImageCleanupReadV1<T>(token:NativeImageRetainedCleanupV1,body:(read:NativeImageCleanupReadV1)=>Promise<T>):Promise<T>{const scope=platformCleanups.get(token);if(!scope)throw Error("Actual canonical Native cleanup owner required");return nativeStorageOperationsV1(scope.backend).withCleanupRead(scope.token,body);}

/** 📋️ Observes backing only from the actual factory envelope retained with the canonical image. */
export async function readNativePlatformImageBackingV1(image:NativeImageStorageV1,control:ResourceLeaseControl):Promise<import("../🟦️.ts").NativeStorageBackingV1>{requireNativePlatformImageV1(image,control);const scope=platformImages.get(image)!,backing=await scope.port.observe({version:1,root:scope.root,leaseDirectory:scope.leaseDirectory,capacityBytes:scope.maximumPhysicalBytes,maximumWorkspaceBytes:scope.filesystemBytes,maximumArtifactBytes:scope.filesystemBytes},control);requireNativePlatformImageV1(image,control);if(!backing||backing.root!==scope.root||backing.maximumPhysicalBytes!==scope.maximumPhysicalBytes||typeof backing.identity!=="string"||!backing.identity)throw Error("Exact actual platform backing required");return Object.freeze({...backing});}

function registerNativePlatformImageV1(image:NativeImageStorageV1,options:NativeFixedPlatformOptionsV1,backend:string):NativeImageStorageV1{Object.freeze(image.port);Object.freeze(image);platformImages.set(image,Object.freeze({backend,opening:Object.freeze({directory:options.directory,leaseDirectory:options.leaseDirectory,filesystemBytes:options.filesystemBytes,maximumPhysicalBytes:options.maximumPhysicalBytes,...(options.maximumLeaseDatabaseBytes===undefined?{}:{maximumLeaseDatabaseBytes:options.maximumLeaseDatabaseBytes})}),control:options.control,directory:options.directory,leaseDirectory:options.leaseDirectory,root:image.root,image:image.image,maximumPhysicalBytes:image.maximumPhysicalBytes,filesystemBytes:image.filesystemBytes,port:image.port,recheck:image.recheck,close:image.close,maintenance:image.withExclusiveMaintenance}));return image;}
/** 🗄️ Opens only beneath an actual factory-issued parent retained through complete child close. */
export function withNativePlatformChildStorageV1<T>(parent:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,body:(child:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{const options=Object.freeze({...input}),owner=parent;checkResourceLeaseControl(options.control);requireNativePlatformImageV1(owner,options.control);if(typeof body!=="function")throw Error("Actual Native child body required");const backend=nativePlatformImageBackendV1(owner);return nativeStorageOperationsV1(backend).withChild(owner,options,async(child,actual)=>{const registered=registerNativePlatformImageV1(child,Object.freeze({...options,control:actual}),backend);platformChildren.set(registered,owner);try{return await body(registered,actual);}finally{platformChildren.delete(registered);}});}

/** 🧾️ Lends the authenticated mounted child under the original Fixed parent read lifetime. */
export function withNativePlatformRecoveredMountedChildV1<T>(
 parent:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,body:(child:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>,
):Promise<T>{
 const options=Object.freeze({...input});
 checkResourceLeaseControl(options.control);requireNativePlatformImageV1(parent,options.control);
 if(typeof body!=="function")throw Error("Actual recovered mounted child reader required");
 const operations=nativeStorageOperationsV1(nativePlatformImageBackendV1(parent));
 if(!operations.withRecoveredMountedChild)throw Error("Actual recovered mounted child reader required");
 return operations.withRecoveredMountedChild(parent,options,async(child,actual)=>{
  const registered=registerNativePlatformImageV1(child,Object.freeze({...options,control:actual}),"mounted-image");
  platformChildren.set(registered,parent);
  try{return await body(registered,actual);}finally{platformChildren.delete(registered);}
 });
}

/** 🧷️ Borrows a committed mounted child through the genuine read-only parent kept by host recovery. */
export function withNativePlatformRecoveredMountedChildOfReadV1<T>(parent:NativeExistingImageReadV1,options:NativeFixedPlatformOptionsV1,body:(child:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 requireNativePlatformExistingImageReadV1(parent,options.control);
 return withNativePlatformRecoveredMountedChildV1(platformReads.get(parent)!.image,options,body);
}

/** 🔒️ Retains the issued mounted parent while the exact committed child has its exclusive repair custody. */
export function withNativePlatformCommittedChildRepairOfReadV1<T>(parent:NativeExistingImageReadV1,options:NativeFixedPlatformOptionsV1,body:(custody:Readonly<{control:ResourceLeaseControl;check:()=>void;recheck:()=>Promise<void>}>)=>Promise<T>):Promise<T>{
 requireNativePlatformExistingImageReadV1(parent,options.control);const image=platformReads.get(parent)!.image;
 if(nativePlatformImageBackendV1(image)!=="mounted-image")throw Error("Actual mounted-image parent required");
 return import("../🧹️cleanup/🎛️command/🟦️.ts").then(owner=>owner.withPersistentNativeCommittedChildRepairV1(image,options,body));
}

/** 🧲️ The exclusive writer of one State child directory while its transferred backing is installed and before any image is mounted. */
export type NativeImportedStateWriterV1=Readonly<{proof:ResourceLeaseWriterProofV1;control:ResourceLeaseControl;check():void}>;
/** 🚚️ Lends the exclusive child-directory writer to one preparation, releases it, then opens the prepared backing as the ordinary charged State child under its authenticated parent. */
export async function withNativePlatformImportedStateChildStorageV1<T>(parent:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,prepare:(writer:NativeImportedStateWriterV1)=>Promise<void>,body:(child:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const options=Object.freeze({...input});checkResourceLeaseControl(options.control);requireNativePlatformImageV1(parent,options.control);
 if(typeof prepare!=="function"||typeof body!=="function"||!isNativePersistentStateChildV1(parent,options))throw Error("Actual charged persistent State import callbacks required");
 const resource="native-fixed-image:"+options.directory,directory=options.leaseDirectory,binding={directory,resource,path:resourceLeasePathV1(directory,resource)},lease=await acquireQueuedResourceLease({directory,resource,mode:"exclusive",owner:randomBytes(12).toString("hex"),signal:options.control.signal,control:options.control});
 let failed=false,failure:unknown;
 try{
  const proof=captureResourceLeaseWriterProofV1(lease,directory,resource,options.control);
  await prepare(Object.freeze({proof,control:options.control,check:()=>{checkResourceLeaseControl(options.control);requireNativePlatformImageV1(parent,options.control);requireResourceLeaseWriterProofV1(proof,binding,options.control);}}));
 }catch(error){failed=true;failure=error;throw error;}
 finally{try{lease.release();}catch(error){if(failed&&!Object.is(error,failure))throw new AggregateError([failure,error],"State import preparation and writer release failed");throw error;}}
 return withNativePlatformChildStorageV1(parent,options,body);
}

/** 🔗️ Requires the exact live parent and child held by their original nested owner. */
export function requireNativePlatformChildV1(parent:NativeImageStorageV1,child:NativeImageStorageV1,control:ResourceLeaseControl):void{requireNativePlatformImageV1(parent,control);requireNativePlatformImageV1(child,control);if(platformChildren.get(child)!==parent)throw Error("Exact live Native parent and child required");}
/** 🏦️ Joins exact privately registered parent EX custody without a new shared acquisition. */
export function withNativePlatformMaintenanceChildStorageV1<T>(parent:NativeImageStorageV1,custody:NativeImageMaintenanceCustodyV1,input:NativeFixedPlatformOptionsV1,body:(child:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{const options=Object.freeze({...input}),owner=parent,held=custody;checkResourceLeaseControl(options.control);requireNativePlatformImageV1(owner,options.control);if(typeof body!=="function")throw Error("Actual Native maintenance child body required");const backend=nativePlatformImageBackendV1(owner);return nativeStorageOperationsV1(backend).withMaintenanceChild(owner,held,options,(child,actual)=>body(registerNativePlatformImageV1(child,Object.freeze({...options,control:actual}),backend),actual));}

/** 🛑️ Checks actual registered parent context before any caller-owned close admission or drainage changes. */
export function requireNativePlatformImageCloseV1(image:NativeImageStorageV1):void{if(!platformImages.has(image))throw Error("Actual Native platform image required");nativeStorageOperationsV1(nativePlatformImageBackendV1(image)).requireClose(image);}

import{bindNativeDisposableImageAllocationV1,type NativeDisposableImageV1}from"../🧹️cleanup/♻️retirement/📋️contract/🟦️.ts";
import type{NativeStorageReservationV1}from"../🟦️.ts";
export type{NativeDisposableImageV1}from"../🧹️cleanup/♻️retirement/📋️contract/🟦️.ts";
/** 🧪️ Retains a real parent through pre-funded disposable birth, body drain and exact terminal retirement. */
export function withNativePlatformDisposableChildStorageV1<T>(parent:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,body:(child:NativeImageStorageV1,control:ResourceLeaseControl,owner:NativeDisposableImageV1)=>Promise<T>):Promise<T>{const release=holdNativeLiveChildV1(input.directory);try{return withNativePlatformDisposableChildStorageInnerV1(parent,input,body).finally(release);}catch(error){release();throw error;}}
function withNativePlatformDisposableChildStorageInnerV1<T>(parent:NativeImageStorageV1,input:NativeFixedPlatformOptionsV1,body:(child:NativeImageStorageV1,control:ResourceLeaseControl,owner:NativeDisposableImageV1)=>Promise<T>):Promise<T>{const options=Object.freeze({...input}),image=parent;checkResourceLeaseControl(options.control);requireNativePlatformImageV1(image,options.control);if(typeof body!=="function")throw Error("Actual disposable child body required");const backend=nativePlatformImageBackendV1(image);return nativeStorageOperationsV1(backend).withDisposableChild(image,options,(child,actual,owner)=>body(registerNativePlatformImageV1(child,Object.freeze({...options,control:actual}),backend),actual,owner));}
/** 🪢️ Binds only the real child reservation to its exact once-only live terminal owner. */
export function bindNativePlatformDisposableAllocationV1(owner:NativeDisposableImageV1,reservation:NativeStorageReservationV1,control:ResourceLeaseControl):void{bindNativeDisposableImageAllocationV1(owner,reservation,control);}

/** 💰️ Computes the exact charge and opens through the original funded creator. */
export function withNativePlatformFundedChildStorageV1<T>(
 parent:NativeImageStorageV1,
 input:NativeFixedPlatformOptionsV1,
 fundingInput:NativeStorageChildFundingV1,
 body:(child:NativeImageStorageV1,reservation:NativeStorageReservationV1,control:ResourceLeaseControl)=>Promise<T>,
 lifecycle?:Readonly<{stage:NativeFundedImageStageV1;verifyMounted:NativeFundedImageMountedVerificationV1}>,
):Promise<T>{
 const {options,funding}=readNativeStorageFundedFactoryV1(input,fundingInput);
 checkResourceLeaseControl(options.control);requireNativePlatformImageV1(parent,options.control);
 if(typeof body!=="function")throw Error("Actual funded child body required");
 const backend=nativePlatformImageBackendV1(parent),operations=nativeStorageOperationsV1(backend);
 const childBackend=lifecycle===undefined?backend:"mounted-image";
 const consume=(child:NativeImageStorageV1,reservation:NativeStorageReservationV1,actual:ResourceLeaseControl)=>
  body(registerNativePlatformImageV1(child,Object.freeze({...options,control:actual}),childBackend),reservation,actual);
 if(lifecycle===undefined)return operations.withFundedChild(parent,options,funding,consume);
 const {stage,verifyMounted}=lifecycle;
 if(!operations.withFundedMountedChild||typeof stage!=="function"||typeof verifyMounted!=="function")
  throw Error("Exact funded mounted creator and both lifecycle hooks required");
 return operations.withFundedMountedChild(parent,options,funding,consume,stage,verifyMounted);
}

/** 🧲️ Joins recovered physical retirement and original reader closure before discharging its actual parent charge. */
export function retireNativePlatformFundedChildStorageV1(parent:NativeImageStorageV1,reservation:NativeStorageReservationV1,reservationControl:ResourceLeaseControl,control:ResourceLeaseControl,invocation:import("../../../../🧭️routing/📥️invocation/🟦️.ts").ScriptInvocation,mode:"ordinary"|"recoverable"|"resume-only"="ordinary",beforeRetirement?:(root:string)=>void):Promise<void>{
 requireNativePlatformImageV1(parent,control);requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlInvocationV1(reservationControl,invocation);requireIssuedResourceControlRefinementV1(reservationControl,control);
 const policy=readNativeStorageReservationPolicyV1(reservation,reservationControl),child=reservation.allocation.child,phase=reservation.allocation.phase;
 if(!child||phase!=="committed"&&!(phase==="retiring"&&!existsSync(child.directory))||reservation.allocation.kind!=="compiler-state"||reservation.backing.root!==parent.root||policy.root!==parent.root)throw nativeRecoveredChildRetirementFailureV1({allocationId:reservation.allocation.id,phase,kind:reservation.allocation.kind,child:!!child,backingRoot:reservation.backing.root,policyRoot:policy.root,parentRoot:parent.root});
 const directory=child.directory,options=Object.freeze({directory,leaseDirectory:policy.leaseDirectory,filesystemBytes:child.filesystemBytes,maximumPhysicalBytes:child.maximumPhysicalBytes,control});
 return withNativePlatformImageOperationV1(parent,control,held=>withIssuedResourceOperationV1(held,()=>{
  let failed=false,failure:unknown;const retain=(error:unknown)=>{if(!failed){failed=true;failure=error;}},finish=()=>{if(failed)throw failure;};
  return withAcceptedPhysicalCleanupV1(held,{version:1,kind:"native-image",resource:"native-fixed-image:"+directory,reserveMilliseconds:10000},async(enrollment,actual)=>{
   let cleanup:NativeStorageCleanupV1|undefined,custody:NativeImageMaintenanceCustodyV1|undefined,request:import("../📜️journal/🟦️.ts").NativeStorageChildRequestV1|undefined,completion:import("../🔌️backends/📋️contract/🔌️operations/🟦️.ts").NativeFundedRetirementCompletionV1|undefined;
   const absent=!existsSync(directory),mounted=nativeStorageOperationsV1("mounted-image"),actualOptions=Object.freeze({...options,control:actual});
   try{
    cleanup=await acceptNativeStorageCleanupV1(reservation,reservationControl,actual,actual,enrollment);
    request=requireNativeStorageChildCleanupV1(cleanup,enrollment,child,parent,absent&&phase==="retiring"?"retiring":"committed");
    if(!mounted.fundedRetirementPending||!mounted.resumeFundedChild||!mounted.finishFundedChild)throw Error("Mounted funded retirement operations required");
    const pending=mounted.fundedRetirementPending(directory);
    if(mode==="resume-only"&&!pending)throw Error("Original funded retirement intent is no longer pending");
    if(pending){
     const resumed=await mounted.resumeFundedChild(parent,actualOptions,cleanup,enrollment,request,phase);
     if(resumed==="present"&&(absent||mode==="resume-only"))throw Error("Original funded retirement intent is no longer pending");
     if(resumed!=="present")completion=resumed;
    }
    if(!completion&&!absent){const owner=cleanup,ownedRequest=request;await withNativePlatformChildStorageV1(parent,actualOptions,async image=>{
     const retiring=nativeStorageOperationsV1(nativePlatformImageBackendV1(image));
     if(mode!=="ordinary"&&(!retiring.resumeFundedChild||!retiring.finishFundedChild))throw Error("Restart-safe funded child retirement required");
      const result=await image.withExclusiveMaintenance({version:1,wait:true},async(_port,writer)=>{beforeRetirement?.(image.root);custody=writer;completion=(await nativeStorageOperationsV1(nativePlatformImageBackendV1(image)).retireFundedChild(image,writer,owner,enrollment,ownedRequest))||undefined;});
     if(!result.acquired)throw Error("Actual terminal child writer required");
    });}
   }catch(error){retain(error);}
   try{await beginAcceptedPhysicalCleanupV1(enrollment);}catch(error){retain(error);}
   if(cleanup)try{
    if(!failed&&completion&&request){await settleVerifiedNativeStorageChildV1(cleanup,enrollment,completion);await mounted.finishFundedChild!(parent,actualOptions,cleanup,enrollment,request,completion);}
    else if(!failed&&custody)await settleSuccessfulNativeStorageChildV1(cleanup,enrollment,custody);
    else if(!failed&&absent)await settleAbsentNativeStorageChildV1(cleanup,enrollment);
    else await withNativeStorageCleanupV1(cleanup,async()=>{});
   }catch(error){retain(error);}
  }).then(finish,error=>{retain(error);return finish();});
 }));
}

import{readNativeProtectedParentRequestV1,readNativeProtectedParentGrantV1,type NativeProtectedParentV1,type NativeProtectedParentJournalV1,type NativeProtectedParentReadV1}from"./📋️contract/🟦️.ts";
import{observeNativeStorageJournalV1,readNativeStorageObservationPolicyV1,retainNativeStorageFailureV1 as protectedParentFailureV1}from"../🟦️.ts";
import type{NativeStoragePolicyV1}from"../📜️journal/🟦️.ts";
import{acquireResourceLease,requireMaterializedPathV1}from"../../../../🔒️leases/🟦️.ts";
import{acceptNativeImageMaintenanceV1,acceptNativeImageBorrowerCleanupV1,withNativeImageBorrowerOperationV1,closeNativeImageBorrowerCleanupV1,type NativeImageBorrowerV1}from"../📥️borrower/🟦️.ts";
import{requireArtifactDescriptorClosureV1}from"../../../../../📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import storageSchema from"../🧬️schema/🔣️.json" with { type: "json" };
import type{AcceptedResourceLeaseCleanupV1,ResourceLease}from"../../../../🔒️leases/🟦️.ts";
const protectedParents=new WeakMap<NativeProtectedParentV1,{control:ResourceLeaseControl;read:NativeProtectedParentReadV1;options:NativeFixedPlatformOptionsV1;live:boolean;accepting:boolean}>(),unresolvedProtectedParents=new Set<unknown>();
/** 🏛️ Retains actual nonwaiting parent EX through a real maintenance borrower and its prefunded cleanup. */
export function withNativePlatformProtectedParentV1<T>(input:NativeFixedPlatformOptionsV1,value:unknown,body:(parent:NativeProtectedParentV1,actual:ResourceLeaseControl)=>Promise<T>,selection?:NativeStorageSelectionV1):Promise<import("./📋️contract/🟦️.ts").NativeImageMaintenanceResultV1<T>>{
 const options=Object.freeze({...input}),request=readNativeProtectedParentRequestV1(value),control=options.control,run=body,resource="native-fixed-image:"+options.directory;requireIssuedResourceControlRefinementV1(control,control);checkResourceLeaseControl(control);readNativeProtectedParentGrantV1(control);requireNativeImageEnvelopeV1(options);if(nativeImageRootV1(options.directory)!==requireMaterializedPathV1(nativeImageRootV1(options.directory))||requireMaterializedPathV1(options.directory)!==options.directory||requireMaterializedPathV1(options.leaseDirectory)!==options.leaseDirectory||typeof run!=="function")throw Error("Exact protected parent entry required");const protocol=storageSchema.definitions.ProtectedParentProtocol.const;
 return withIssuedResourceOperationV1(control,()=>withAcceptedPhysicalCleanupV1(control,{version:1,kind:"native-image",resource,reserveMilliseconds:protocol.reserveMilliseconds},async(enrollment,actual)=>{let lease:ResourceLease|undefined,owner:NativeImageBorrowerV1|undefined,loan:AcceptedResourceLeaseCleanupV1|undefined,token:NativeProtectedParentV1|undefined,result:import("./📋️contract/🟦️.ts").NativeImageMaintenanceResultV1<T>|undefined;const failures:unknown[]=[];try{try{lease=await acquireResourceLease({directory:options.leaseDirectory,resource,mode:"exclusive",control:actual,signal:actual.signal,timeoutMs:0,...(options.maximumLeaseDatabaseBytes===undefined?{}:{maximumDatabaseBytes:options.maximumLeaseDatabaseBytes})});}catch(error){checkResourceLeaseControl(actual);if(error instanceof Error&&error.message==="Resource lease timed out: "+resource)result=Object.freeze({acquired:false});else throw error;}if(lease){owner=acceptNativeImageMaintenanceV1({lease,leaseDirectory:options.leaseDirectory,resource,control:actual,leaseControl:actual});loan=acceptNativeImageBorrowerCleanupV1(owner,actual,enrollment);const held=owner,proof=captureResourceLeaseWriterProofV1(lease,options.leaseDirectory,resource,actual),factory=nativeStorageOperationsV1(nativePlatformBackendV1(options.directory,selection,true)).captureProtectedParent;result=await withNativeImageBorrowerOperationV1(held,actual,async selected=>{const read=await factory(Object.freeze({...options,control:actual}),request,held,proof);token=Object.freeze({})as NativeProtectedParentV1;const scope={control:selected,read,options,live:true,accepting:true};protectedParents.set(token,scope);let value:T;try{value=await run(token,selected);}finally{scope.accepting=false;}await read.verify(selected);return Object.freeze({acquired:true as const,value});});}}catch(error){protectedParentFailureV1(failures,error);}if(token){const scope=protectedParents.get(token);if(scope){scope.accepting=false;scope.live=false;}}try{await beginAcceptedPhysicalCleanupV1(enrollment);}catch(error){protectedParentFailureV1(failures,error);}if(owner&&loan)try{for(const error of await closeNativeImageBorrowerCleanupV1(owner,loan,enrollment))protectedParentFailureV1(failures,error);}catch(error){unresolvedProtectedParents.add(owner);protectedParentFailureV1(failures,error);}else if(lease){unresolvedProtectedParents.add(lease);protectedParentFailureV1(failures,Error("Protected parent cleanup enrollment remains unresolved"));}try{requireArtifactDescriptorClosureV1();}catch(error){protectedParentFailureV1(failures,error);}if(failures.length>1)throw new AggregateError(failures,"Protected parent body and accepted drainage failed");if(failures.length)throw failures[0];return result!;}));
}
/** 📓️ Admits only a privately issued live callback token and the actual refining read phase. */
export function readNativePlatformProtectedParentJournalV1(parent:NativeProtectedParentV1,control:ResourceLeaseControl,policy:NativeStoragePolicyV1):Promise<NativeProtectedParentJournalV1>{const scope=protectedParents.get(parent);if(!scope?.live||!scope.accepting)throw Error("Live private protected parent callback required");requireIssuedResourceControlRefinementV1(scope.control,control);const captured=readNativeStorageObservationPolicyV1(policy);scope.read.port.check(control);if(captured.root!==nativeImageRootV1(scope.options.directory)||captured.leaseDirectory!==scope.options.leaseDirectory||captured.capacityBytes!==scope.options.maximumPhysicalBytes||captured.maximumWorkspaceBytes>scope.options.filesystemBytes||captured.maximumArtifactBytes>scope.options.filesystemBytes)throw refuseNativeBuildV1("invalid","storage.exact-protected-parent-journal-policy-required");return observeNativeStorageJournalV1({policy:captured,control,port:scope.read.port}).then(result=>Object.freeze({...result,descendants:scope.read.descendants}));}


/** 🎟️ Captures only an exact live original whole-image charge beneath actual canonical EX. */
export function captureNativePlatformRecomputableRetirementV1(image:NativeImageStorageV1,custody:NativeImageMaintenanceCustodyV1,reservations:readonly import("../🟦️.ts").NativeStorageReservationV1[],reservationControl:ResourceLeaseControl):Promise<NativePlatformRecomputableRetirementV1>{requireNativePlatformImageWriterV1(image,custody);const scope=platformImages.get(image)!;return captureNativeRecomputableRetirementV1(image,custody,reservations,reservationControl,Object.freeze({...scope.opening,control:scope.control}),retirementPortsV1);}
/** 🔌️ The terminal retirement drives the images through this facade: it opens and retires through the bound backend registry. */
const retirementPortsV1:NativeRetirementPortsV1=Object.freeze({requireWriter:requireNativePlatformImageWriterV1,requireBinding:requireNativePlatformImageBindingV1,readBacking:readNativePlatformImageBackingV1,open:options=>openNativePlatformStorageV1(options),retire:(options,request,token)=>nativeStorageOperationsV1(nativePlatformBackendV1(options.directory,undefined,false)).retire(options,request,token)});
/** 🎯️ Resumes exact current physical state through the actual Native factory and its real inside journal. */
export function resumeNativePlatformRecomputableRetirementV1(options:NativeFixedPlatformOptionsV1,observer?:NativeRecomputableRetirementObserverV1):Promise<boolean>{return resumeNativeRecomputableRetirementV1(options,observer,retirementPortsV1);}
/** 🗃️ Reacquires canonical EX and removes only the privately captured complete recomputable image. */
export function retireNativePlatformRecomputableStorageV1(token:NativePlatformRecomputableRetirementV1,control:ResourceLeaseControl,observer?:import("../🧹️whole/🟦️.ts").NativeRecomputableRetirementObserverV1,wait=true):Promise<boolean>{const scope=readNativeRecomputableRetirementV1(token,control,observer),request=Object.freeze({version:1 as const,wait,expectedImage:scope.expectation});return withNativeRecomputableRetirementCoordinatorV1(scope.options,()=>nativeStorageOperationsV1(nativePlatformBackendV1(scope.options.directory,undefined,false)).retire(scope.options,request,token),wait);}

/** 🔏️ Names one retained journal observation of a strict read; only its own read accepts it. */
declare const existingJournalBrand:unique symbol;
export interface NativeExistingJournalProofV1{readonly[existingJournalBrand]:true}
/** 👁️ Shared existing-only view of one mounted image under its retained shared guard: no port, no mutation, no journal cache. */
export interface NativeExistingImageReadV1{
 readonly root:string;readonly image:string;readonly filesystemBytes:number;readonly maximumPhysicalBytes:number;
 withJournal<T>(policy:NativeStoragePolicyV1,control:ResourceLeaseControl,body:(proof:NativeExistingJournalProofV1,journal:NativeStorageExistingSnapshotV1,actual:ResourceLeaseControl)=>Promise<T>):Promise<T>;
 recheckJournal(proof:NativeExistingJournalProofV1,control:ResourceLeaseControl):Promise<void>;
 recheck(control:ResourceLeaseControl):Promise<void>;
}
const platformReads=new WeakMap<NativeExistingImageReadV1,{image:NativeImageStorageV1;live:boolean;control:ResourceLeaseControl}>();
/** 🔐️ Requires a read that is still live inside its original body. */
export function requireNativePlatformExistingImageReadV1(read:NativeExistingImageReadV1,control:ResourceLeaseControl):void{const scope=platformReads.get(read);if(!scope?.live)throw Error("Actual live read-only image required");requireNativePlatformImageV1(scope.image,control);}
/** 🧭️ Reads the backend only from the live original existing-image custody. */
export function nativePlatformExistingImageReadBackendV1(read:NativeExistingImageReadV1,control:ResourceLeaseControl):string{requireNativePlatformExistingImageReadV1(read,control);return nativePlatformImageBackendV1(platformReads.get(read)!.image);}
/** 🔭️ Tells without side effects whether the lease databases an existing-only read of the image at `directory` holds (its image guard and its mapping) were ever published, so that the read is entered only when it can succeed. */
export function nativePlatformExistingImageCustodyPublishedV1(leaseDirectory:string,directory:string):boolean{return existingResourceLeasesPublishedV1(leaseDirectory,["native-fixed-image:"+directory,nativeStorageMappingResourceV1(nativeImageRootV1(directory))]);}
/** 👁️ Holds an already published mounted image shared while the body observes it; nothing is created, mounted, repaired or rewritten. */
export async function withNativePlatformExistingImageReadV1<T>(options:NativeFixedPlatformOptionsV1,body:(read:NativeExistingImageReadV1)=>Promise<T>):Promise<T>{
 const image=await openRemountedExistingNativePlatformImageV1(options);
 return withRegisteredExistingNativeImageReadV1(image,options,body);
}

/** 🔐️ Reads a published Darwin backing under existing lease custody for exact host commitment recovery. */
export async function withNativePlatformFundedDarwinExistingReadV1<T>(input:NativeFixedPlatformOptionsV1,body:(read:NativeExistingImageReadV1)=>Promise<T>):Promise<T>{
 const options=Object.freeze({...input,existingLeaseOnly:true as const});
 checkResourceLeaseControl(options.control);
 if(process.platform!=="darwin"||typeof body!=="function"||nativeStorageBackendOfDirectoryV1(options.directory).id!=="mounted-image")throw Error("Original mounted Darwin recovery backing required");
 requireNativeRecomputableRetirementSettledV1(options.directory,options.control);
 const image=await openRemountedExistingNativePlatformImageV1(options);
 return withRegisteredExistingNativeImageReadV1(image,options,body);
}

async function withRegisteredExistingNativeImageReadV1<T>(image:NativeImageStorageV1,options:NativeFixedPlatformOptionsV1,body:(read:NativeExistingImageReadV1)=>Promise<T>):Promise<T>{
 const proofs=new WeakMap<NativeExistingJournalProofV1,{policy:NativeStoragePolicyV1;sha256:string}>();
 const scope={image,live:true,control:options.control},observe=(policy:NativeStoragePolicyV1,control:ResourceLeaseControl)=>{if(!scope.live)throw Error("Actual live read-only image required");return observeExistingNativeStorageStateV1({image,policy,control});};
 const read:NativeExistingImageReadV1=Object.freeze<NativeExistingImageReadV1>({
  root:image.root,image:image.image,filesystemBytes:image.filesystemBytes,maximumPhysicalBytes:image.maximumPhysicalBytes,
  async withJournal(policy,control,run){const snapshot=await observe(policy,control),proof=Object.freeze({})as NativeExistingJournalProofV1;proofs.set(proof,{policy:Object.freeze({...policy}),sha256:snapshot.journal.sha256});try{return await run(proof,snapshot,control);}finally{proofs.delete(proof);}},
  async recheck(control){if(!scope.live)throw Error("Actual live read-only image required");await image.recheck(control);},
  async recheckJournal(proof,control){const row=proofs.get(proof);if(!row)throw Error("Actual retained journal proof required");const current=await observe(row.policy,control);if(proofs.get(proof)!==row)throw Error("Actual retained journal proof required");if(current.journal.sha256!==row.sha256)throw Error("Existing native journal changed under its shared read");}
 });
 platformReads.set(read,scope);let failed=false,failure:unknown,value:T|undefined;
 try{value=await body(read);}catch(error){failed=true;failure=error;}
 scope.live=false;
 try{await image.close();}catch(error){if(!failed)throw error;if(!Object.is(error,failure))throw new AggregateError([failure,error],"Existing native read body and close failed");}
 if(failed)throw failure;return value as T;
}
