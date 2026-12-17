import {dirname} from "node:path";
import {existsSync,lstatSync,mkdirSync,statfsSync} from "node:fs";
import {isRustPartitionSetupV1} from "../../../../../../🏗️build/🧰️tool-setup/🎯️role-scope/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {repositoryStrictStorageV1} from "../../../🟦️.ts";
import {readPartitionReceiptBytesV1} from "../../../📦️budget/📌️receipt/🟦️.ts";
import {openRepositoryCachePartitionV1} from "../../../📦️budget/📥️opening/♻️reset/🟦️.ts";
import {DARWIN_RUST_COMPILER_SUBSTRATE_V1,requireDarwinRustCompilerSubstrateV1} from "../🟦️.ts";
import {readIssuedScriptProcessEnvelopeV1,requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,withRequestedIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {openNativeImageStorageV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🟦️.ts";
import {openPersistentNativeExistingImageV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts";
import * as persistentNativeOwner from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts";
import {nativeDirectoryCaseModeV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {nativeImageSparseAdmissionBytesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import {resolveDiskWatermarksV1} from "../../../../../../🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
import {createDiskWatermarkOverrideReaderV1} from "../../../../../../🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts";
import type {NativeImageStorageV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";

type NativeNestedDirectoryOwnerV1=<T>(parent:NativeImageStorageV1,input:Readonly<{directory:string;leaseDirectory:string;filesystemBytes:number;maximumPhysicalBytes:number;control:ResourceLeaseControl}>,mode:"create"|"existing",body:(child:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>)=>Promise<T>;

/** 🔒️ Requires the actual scoped nested-image owner before any parent or child effects. */
function requirePersistentNestedOwnerV1():NativeNestedDirectoryOwnerV1{
 const owner=Reflect.get(persistentNativeOwner,"withPersistentNativeNestedDirectoryV1");
 if(typeof owner!=="function")throw Object.assign(Error("Native nested compiler partition owner unavailable"),{code:"SEMIO_NATIVE_NESTED_OWNER_UNAVAILABLE"});
 return owner as NativeNestedDirectoryOwnerV1;
}

/** 📐️ The outer image covers the whole nested partition and one Native metadata unit. */
function parentOptionsV1(workspace:string,control:ResourceLeaseControl,capacity?:number){const authored=repositoryStrictStorageV1(workspace),{allocationUnitBytes:unit,parentOverheadUnits}=DARWIN_RUST_COMPILER_SUBSTRATE_V1,declaration=capacity===undefined?authored:Object.freeze({...authored,capacityBytes:capacity,filesystemBytes:capacity-unit}),maximumPhysicalBytes=declaration.capacityBytes+parentOverheadUnits*unit,filesystemBytes=maximumPhysicalBytes-unit;if(!Number.isSafeInteger(maximumPhysicalBytes))throw Error("Finite Rust parent capacity required");return {declaration,options:{directory:dirname(dirname(declaration.directory)),leaseDirectory:declaration.leaseDirectory,filesystemBytes,maximumPhysicalBytes,control}};}

/** 📌️ Recovers the exact bounded child capacity from the parent and any mounted child receipt. */
export function recoverDarwinRustCapacityV1(parent:number|null|"missing",child:number|null|"missing",declared:number,minimum:number):number{const {allocationUnitBytes:unit,parentOverheadUnits}=DARWIN_RUST_COMPILER_SUBSTRATE_V1,capacity=typeof parent==="number"?parent-parentOverheadUnits*unit:NaN;if(!Number.isSafeInteger(capacity)||capacity%unit!==0||capacity<minimum||capacity>declared||child===null||typeof child==="number"&&child!==capacity)throw Error("Exact bounded Rust receipt geometry required");return capacity;}

function existingOptionsV1(workspace:string,control:ResourceLeaseControl){const initial=parentOptionsV1(workspace,control),d=initial.declaration,capacity=recoverDarwinRustCapacityV1(readPartitionReceiptBytesV1(initial.options.directory),"missing",d.capacityBytes,d.maximumWorkspaceBytes+d.maximumArtifactBytes+DARWIN_RUST_COMPILER_SUBSTRATE_V1.allocationUnitBytes);return parentOptionsV1(workspace,control,capacity);}

async function openExistingParentV1(options:ReturnType<typeof parentOptionsV1>["options"]){try{return await openPersistentNativeExistingImageV1(options,"mounted");}catch(error){if(!(error instanceof Error)||error.message!=="Existing mounted Native image required")throw error;return openPersistentNativeExistingImageV1(options,"maintenance");}}

function requireExistingChildGeometryV1(declaration:ReturnType<typeof parentOptionsV1>["declaration"]){const receipt=readPartitionReceiptBytesV1(declaration.directory);if(receipt==="missing"||receipt!==declaration.capacityBytes)throw Error("Exact existing Rust child geometry required");}

/** 🌱️ Selects setup recovery only for an absent child or its exact recorded geometry. */
export function selectDarwinRustSetupChildV1(receipt:number|null|"missing",exists:boolean,capacity:number):"create"|"existing"{if(receipt==="missing"&&!exists)return"create";if(receipt===capacity)return"existing";throw Error("Exact or absent Rust child required");}

/** 📐️ Quotes only capacity that fits Native first-birth admission above the active hard watermark. */
export function selectDarwinRustCapacityV1(input:Readonly<{free:number;hard:number;initial:number;declared:number;minimum:number}>):number|null{const {allocationUnitBytes:unit,parentOverheadUnits}=DARWIN_RUST_COMPILER_SUBSTRATE_V1;if(Object.values(input).some(value=>!Number.isSafeInteger(value)||value<0))throw Error("Finite Rust capacity facts required");const capacity=Math.floor(Math.min(input.declared,input.free-input.hard-input.initial-parentOverheadUnits*unit)/unit)*unit;return capacity>=input.minimum?capacity:null;}

/** 🏠️ Creates only the private owner directory and rejects foreign or linked ancestors. */
export function prepareDarwinRustParentDirectoryV1(directory:string,control:ResourceLeaseControl):()=>void{
 const path=dirname(directory),home=dirname(path),uid=process.getuid?.();checkResourceLeaseControl(control);if(uid===undefined)throw Error("Actual Darwin user required");
 const user=lstatSync(home,{bigint:true});if(!user.isDirectory()||user.isSymbolicLink()||user.uid!==BigInt(uid))throw Error("Owned Rust parent home required");
 try{mkdirSync(path,{mode:0o700});}catch(error){if((error as NodeJS.ErrnoException)?.code!=="EEXIST")throw error;}
 const first=lstatSync(path,{bigint:true});if(!first.isDirectory()||first.isSymbolicLink()||first.uid!==BigInt(uid)||(first.mode&0o077n)!==0n||first.dev!==user.dev)throw Error("Private owned Rust parent directory required");
 return()=>{checkResourceLeaseControl(control);const next=lstatSync(path,{bigint:true}),current=lstatSync(home,{bigint:true});if(!next.isDirectory()||next.isSymbolicLink()||next.dev!==first.dev||next.ino!==first.ino||next.uid!==first.uid||(next.mode&0o077n)!==0n||current.dev!==user.dev||current.ino!==user.ino)throw Error("Original Rust parent directory changed");};
}

/** 🌱️ Births or verifies the Rust child only under the actual setup-all invocation. */
export async function birthRepositoryDarwinRustPartitionV1(invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);const authority=readNativeCallerAuthorityV1(readIssuedScriptProcessEnvelopeV1(invocation).capabilities);
 if(process.platform!=="darwin"||authority.role!=="build-orchestration"||!("arguments" in authority.original)||!isRustPartitionSetupV1(authority.original.arguments[0]==="repo"?authority.original.arguments.slice(1):authority.original.arguments))throw Error("Exact Darwin Rust setup authority required");
 const nested=requirePersistentNestedOwnerV1(),workspace=authority.repositoryRoot,initial=parentOptionsV1(workspace,control),leases=await openRepositoryCachePartitionV1(workspace,"leases",control);let parent:NativeImageStorageV1|undefined,failed=false,failure:unknown;
 try{await leases.recheck();const recheck=prepareDarwinRustParentDirectoryV1(initial.options.directory,control);recheck();const fresh=readPartitionReceiptBytesV1(initial.options.directory)==="missing";let selected=initial;if(fresh){
  if(existsSync(initial.options.directory))throw Error("Unpublished Rust parent retained");const space=statfsSync(dirname(initial.options.directory)),total=space.blocks*space.bsize,free=space.bavail*space.bsize,override=createDiskWatermarkOverrideReaderV1({workspace})();if(override.error)throw Error(override.error);const hard=resolveDiskWatermarksV1({platform:"darwin",totalBytes:total,override:override.value}).hardBytes,quote=selectDarwinRustCapacityV1({free,hard,initial:nativeImageSparseAdmissionBytesV1(0),declared:initial.declaration.capacityBytes,minimum:initial.declaration.maximumWorkspaceBytes+initial.declaration.maximumArtifactBytes+DARWIN_RUST_COMPILER_SUBSTRATE_V1.allocationUnitBytes});if(quote===null)throw Error("Insufficient space for funded Rust compiler parent");selected=parentOptionsV1(workspace,control,quote);
 }else selected=existingOptionsV1(workspace,control);const {declaration,options}=selected;recheck();parent=fresh?await openNativeImageStorageV1(options):await openExistingParentV1(options);recheck();const mode=selectDarwinRustSetupChildV1(readPartitionReceiptBytesV1(declaration.directory),existsSync(declaration.directory),declaration.capacityBytes);await nested(parent,{directory:declaration.directory,leaseDirectory:declaration.leaseDirectory,filesystemBytes:declaration.filesystemBytes,maximumPhysicalBytes:declaration.capacityBytes,control},mode,async(child,actual)=>{const caseMode=nativeDirectoryCaseModeV1(dirname(child.image));if(caseMode!==DARWIN_RUST_COMPILER_SUBSTRATE_V1.caseMode)throw Error("Case-sensitive Rust partition required");requireDarwinRustCompilerSubstrateV1(workspace,child,actual,caseMode,declaration);});recheck();}catch(error){failed=true;failure=error;}
 for(const owned of[parent,leases])try{await owned?.close();}catch(error){if(failed&&!Object.is(failure,error))failure=new AggregateError([failure,error],"Rust setup and owned close failed");else{failed=true;failure=error;}}if(failed)throw failure;
}

/** 🔒️ Retains the exact existing parent and nested child until the caller closes the child. */
export async function openRepositoryDarwinRustPartitionV1(workspace:string,control:ResourceLeaseControl):Promise<Readonly<{image:NativeImageStorageV1;control:ResourceLeaseControl;recheck:(control:ResourceLeaseControl)=>Promise<void>;close:()=>Promise<void>}>>{
 const nested=requirePersistentNestedOwnerV1(),{declaration,options}=existingOptionsV1(workspace,control),parent=await openExistingParentV1(options);let release!:()=>void,accept!:(value:Readonly<{image:NativeImageStorageV1;control:ResourceLeaseControl}>)=>void,reject!:(error:unknown)=>void;
 const held=new Promise<void>(done=>{release=done;}),ready=new Promise<Readonly<{image:NativeImageStorageV1;control:ResourceLeaseControl}>>((yes,no)=>{accept=yes;reject=no;});let admitted=false;
 if(control.signal.aborted)release();else control.signal.addEventListener("abort",release,{once:true});
 const work=(async()=>{let failed=false,failure:unknown;try{requireExistingChildGeometryV1(declaration);await nested(parent,{directory:declaration.directory,leaseDirectory:declaration.leaseDirectory,filesystemBytes:declaration.filesystemBytes,maximumPhysicalBytes:declaration.capacityBytes,control},"existing",async(image,actual)=>{admitted=true;accept(Object.freeze({image,control:actual}));await held;});}catch(error){failed=true;failure=error;}try{await parent.close();}catch(error){if(failed&&!Object.is(failure,error))failure=new AggregateError([failure,error],"Rust child and parent close failed");else{failed=true;failure=error;}}finally{control.signal.removeEventListener("abort",release);}if(failed)throw failure;})();
 work.then(()=>{if(!admitted)reject(Error("Actual nested Rust child required"));},error=>{if(!admitted)reject(error);});const selected=await ready;
 const recheck=(requested:ResourceLeaseControl)=>{requireIssuedResourceControlRefinementV1(control,requested);return withRequestedIssuedResourceControlV1(selected.control,0,async actual=>{await parent.recheck(actual);await selected.image.recheck(actual);await parent.recheck(actual);},requested.signal,requested);};
 let closing:Promise<void>|undefined;return Object.freeze({...selected,recheck,close:()=>closing??=(release(),work)});
}
