import{profilePhaseV1,repoProfileV1}from"../../../../../🏗️build/⏱️profile/🟨️.mjs";
import{profileRegistryIntegrityV1}from"./⏱️.ts";
import{machinePathV1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {cargoRegistryReadSelectionV1} from "../📋️selection/🟦️.ts";
import {readNativeCallerAuthorityV1,requireNativeCallerCheckoutV1} from "../../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {AsyncLocalStorage} from "node:async_hooks";
import {concurrentEditV1,retryOnConcurrentEditV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,withIssuedResourceOperationV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import continuationSchema from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️inputs/🤲️continuations/🧬️schema/🔣️json/🟦️.ts";
import {createHash,randomBytes} from "node:crypto";
import {mkdir,writeFile,rename,rm,lstat,readFile} from "node:fs/promises";
import {dirname,join,relative,resolve,isAbsolute,sep} from "node:path";
import {acquireQueuedResourceLease,checkResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireNativeStorageReservationV1,withNativeStorageReadCustodyV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {readPhysicalCargoSourceV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/📖️read/🟦️.ts";
import {captureOwnedCommandV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {repositoryRustToolchainIdentityV1} from "../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/📥️installation/🟦️.ts";
import {cargoRegistryReadyPathV1,cargoRegistryReadyResolutionV1,type CargoRegistryReadyResolutionV1} from "../🟦️.ts";
import type {RepositoryCargoInputsV1} from "../../📋️contract/🟦️.ts";
import type {PlaygroundSourceCutV1,PlaygroundSourceOverlayV1} from "../../../../../🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {openDigestMemoV1,type DigestMemoV1} from "../🧊️digest-memo/🟦️.ts";
import digestMemoSchema from "../🧊️digest-memo/🧬️schema/🔣️.json" with {type:"json"};
import {createReadStream,lstatSync,readdirSync} from "node:fs";
import {installUnpackedV1} from "../../🧾️fetched/🧱️install/🟦️.ts";
import {captureFetchedV1,fetchedArchivesHoldV1,fetchedHoldsV1,fetchedReceiptRowsV1,fetchedLockedOfV1,fetchedSourcesV1,readFetchedReceiptV1,fetchedEntryNameV1,type FetchedPortV1,type FetchedReceiptV1} from "../../🧾️fetched/🟦️.ts";
import { runtimeSupportsV1 } from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import { runtimeParseTomlV1 } from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import { runtimeWhichV1 } from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts";
const digestMemoPolicyV1=digestMemoSchema.definitions.Policy.const,protocol=schema.definitions.Protocol.const,hash=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
interface ReadyInput {readonly path:string;readonly digest:string|null;readonly bytes:number}
interface ReadyReceipt {readonly version:1;readonly request:string;readonly resolutions:readonly CargoRegistryReadyResolutionV1[];readonly inputs:readonly ReadyInput[]}
interface ReadySelection {readonly manifest:string;readonly cwd:string;readonly args:readonly string[]}
interface ReadyOptions extends RepositoryCargoInputsV1 {readonly requests:readonly ReadySelection[];readonly home:string;readonly registrySource?:RegistrySourceV1}

type RegistrySourceV1={readonly invocation:ScriptInvocation;readonly control:ResourceLeaseControl;readonly workspace:string;readonly root:string;readonly digest:string;readonly recheck:()=>Promise<void>;readonly managed?:true;live:boolean;accepting:boolean;pending:Set<Promise<unknown>>;failed:boolean;failure:unknown};
const registrySourcesV1=new AsyncLocalStorage<RegistrySourceV1>();
/** 📸️ Holds and byte-verifies one managed checkout while its registry and compiler consume it. */
export async function withManagedCheckoutCargoRegistrySourceV1<T>(workspace:string,digest:string,invocation:ScriptInvocation,control:ResourceLeaseControl,body:(source:Readonly<{root:string;origin:string;digest:string}>)=>Promise<T>):Promise<T>{
 const {withVerifiedCheckoutSnapshotV1}=await import("../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
 return withVerifiedCheckoutSnapshotV1({workspace,digest,signal:control.signal},async held=>{
  requireIssuedResourceControlInvocationV1(control,invocation);const scope:RegistrySourceV1={invocation,control,workspace,root:held.root,digest:held.digest,managed:true,recheck:async()=>{if(!scope.live)throw Error("Original managed Cargo registry source expired");await held.requireFiles([]);},live:true,accepting:true,pending:new Set(),failed:false,failure:undefined};let result:T|undefined,failed=false,failure:unknown;
  try{try{result=await registrySourcesV1.run(scope,()=>body(Object.freeze({root:held.root,origin:held.origin,digest:held.digest})));}catch(error){failed=true;failure=error;}scope.accepting=false;while(scope.pending.size)await Promise.allSettled([...scope.pending]);if(failed)throw failure;if(scope.failed)throw scope.failure;await scope.recheck();return result as T;}finally{scope.accepting=false;scope.live=false;}
 });
}
/** 📸️ Borrows the actual retained preparation overlay for registry source reads within this callback. */
export async function withRetainedCargoRegistrySourceV1<T>(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl,body:()=>Promise<T>):Promise<T>{
 const {recheckRetainedPlaygroundPreparationOverlayV1}=await import("../../../../../🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts");
 const facts=await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);const scope:RegistrySourceV1={invocation,control,workspace:facts.workspace,root:facts.overlayRoot,digest:facts.sourceDigest,recheck:async()=>{if(!scope.live)throw Error("Original retained Cargo registry source expired");const current=await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);if(current.workspace!==scope.workspace||current.overlayRoot!==scope.root||current.sourceDigest!==scope.digest||!scope.live)throw Error("Original retained Cargo registry source changed");},live:true,accepting:true,pending:new Set(),failed:false,failure:undefined};let result:T|undefined,failed=false,failure:unknown;
 try{try{result=await registrySourcesV1.run(scope,body);}catch(error){failed=true;failure=error;}scope.accepting=false;while(scope.pending.size)await Promise.allSettled([...scope.pending]);if(failed)throw failure;if(scope.failed)throw scope.failure;await scope.recheck();return result as T;}finally{scope.accepting=false;scope.live=false;}
}

type RegistryReadScopeV1={readonly options:ReadyOptions;readonly selections:ReadonlySet<string>;readonly proof?:()=>Promise<boolean>;live:boolean;accepting:boolean;pending:Set<Promise<unknown>>;failed:boolean;failure:unknown;refusal?:Promise<never>};
const registryReadersV1=new AsyncLocalStorage<RegistryReadScopeV1>(),maximumRegistryPendingV1=continuationSchema.const.maximumInputs;
const registrySelectionV1=(row:ReadySelection):string=>cargoRegistryReadSelectionV1({manifest:resolve(row.manifest),cwd:resolve(row.cwd),offline:row.args.includes("--offline")});
/** 🔒️ An offline read only observes what an online declaration already covers; the converse stays refused. */
const registryCoveredV1=(scope:RegistryReadScopeV1,row:ReadySelection):boolean=>scope.selections.has(registrySelectionV1(row))||row.args.includes("--offline")&&scope.selections.has(cargoRegistryReadSelectionV1({manifest:resolve(row.manifest),cwd:resolve(row.cwd),offline:false}));
/** 🔍️ Names the first reason a nested registry read is refused by the reader that spans it, so a refusal is attributable without a debugger. */
function registryRefusalV1(scope:RegistryReadScopeV1,options:ReadyOptions):string|undefined{
 if(!scope.live)return "the spanning reader ended";if(!scope.accepting)return "the spanning reader stopped accepting reads";if(scope.pending.size>=maximumRegistryPendingV1)return "pending reads reached "+maximumRegistryPendingV1;
 if(scope.options.storage!==options.storage)return "another storage reservation";if(scope.options.home!==options.home)return "another Cargo home";
 const row=options.requests.find(value=>!registryCoveredV1(scope,value));return row?"undeclared selection "+registrySelectionV1(row)+" (declared "+[...scope.selections].join(", ")+")":undefined;
}
function registryReadOperationV1<T>(scope:RegistryReadScopeV1,options:ReadyOptions,body:()=>Promise<T>):Promise<T>{
 const control=options.control;requireIssuedResourceControlRefinementV1(scope.options.control,control);const refusal=registryRefusalV1(scope,options);if(refusal){scope.refusal??=withIssuedResourceOperationV1(control,async()=>{throw Error("Exact live declared Cargo registry reader required: "+refusal);});return scope.refusal;}
 const task=withIssuedResourceOperationV1(control,async()=>{checkResourceLeaseControl(control);await options.storage.recheck();checkResourceLeaseControl(control);const result=await body();checkResourceLeaseControl(control);await options.storage.recheck();return result;});scope.pending.add(task);void task.then(()=>scope.pending.delete(task),error=>{scope.pending.delete(task);if(!scope.failed){scope.failed=true;scope.failure=error;}});return task;
}
/** 🔎️ Rechecks the original receipt under its still-live registry reader and issued control. */
export async function recheckRepositoryCargoRegistryReadyV1(options:ReadyOptions):Promise<void>{
 const scope=registryReadersV1.getStore();if(!scope)throw Error("Exact live declared Cargo registry reader required");
 await registryReadOperationV1(scope,options,async()=>{if(options.workspace!==scope.options.workspace||options.requests.length===0)throw Error("Original Cargo registry workspace and selection required");if(!scope.proof)throw Error("Original Cargo registry ready receipt required");await scope.options.registrySource?.recheck();if(!await scope.proof())throw cargoInputsMovedV1(scope.options,"Original Cargo registry readiness changed before consumption");await scope.options.registrySource?.recheck();});
}
async function withRegistryReadScopeV1<T>(options:ReadyOptions,body:()=>Promise<T>,proof?:()=>Promise<boolean>):Promise<T>{
 const scope:RegistryReadScopeV1={options:Object.freeze({...options}),selections:new Set(options.requests.map(registrySelectionV1)),proof,live:true,accepting:true,pending:new Set(),failed:false,failure:undefined};let failed=false,failure:unknown,result:T|undefined;
 try{try{result=await registryReadersV1.run(scope,body);}catch(error){failed=true;failure=error;}scope.accepting=false;while(scope.pending.size)await Promise.allSettled([...scope.pending]);if(failed)throw failure;if(scope.failed)throw scope.failure;return result as T;}finally{scope.accepting=false;scope.live=false;}
}

class UnsupportedReadySource extends Error{}
function ownedSource(root:string,path:string):string{const local=relative(root,resolve(path)).split(sep).join("/");if(!cargoRegistryReadyPathV1(local))throw new UnsupportedReadySource("Repository-owned Cargo ready Source required");return local;}
function firstPartyLock(value:Record<string,any>|undefined):boolean{return Boolean(value&&Array.isArray(value.package)&&value.package.every((row:any)=>row&&typeof row==="object"&&row.source===undefined));}
const readyRootV1=(options:ReadyOptions):string=>options.registrySource?.root??options.workspace;
async function sourceBytes(options:ReadyOptions,path:string,remainingFiles:number){const root=readyRootV1(options);return readPhysicalCargoSourceV1(join(root,path),{expectedBytes:null,version:1,root,maximumBytes:protocol.maximumInputBytes,remainingFiles},options.control);}
function requestIdentity(options:ReadyOptions):string|undefined{
 if(!runtimeSupportsV1("which")||!options.requests.every(row=>row.args.some(value=>value==="--locked"||value==="--frozen"))||!options.environment.RUSTC||["RUSTC_WRAPPER","RUSTC_WORKSPACE_WRAPPER","CARGO_BUILD_RUSTC","CARGO_BUILD_RUSTC_WRAPPER","CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER"].some(name=>Boolean(options.environment[name])))return;
 const program=runtimeWhichV1(options.environment.RUSTC,{PATH:options.environment.PATH,cwd:options.cwd});if(!program)return;let toolchain:string;try{toolchain=repositoryRustToolchainIdentityV1(program);}catch{return;}
 let configurations:unknown;try{configurations=JSON.parse(options.environment.SEMIO_CARGO_CONFIGURATION_DIGESTS??"null");}catch{return;}if(!Array.isArray(configurations)||configurations.length!==options.requests.length||configurations.some(value=>typeof value!=="string"||!/^[a-f0-9]{64}$/u.test(value)))return;
 try{const root=readyRootV1(options);return hash(JSON.stringify({version:protocol.version,toolchain,configurations,...options.registrySource?{retained:{root,digest:options.registrySource.digest}}:{},selections:options.requests.map(row=>{const cwd=relative(root,resolve(row.cwd)).split(sep).join("/");if(cwd&&!cargoRegistryReadyPathV1(cwd))throw new UnsupportedReadySource();return{manifest:ownedSource(root,row.manifest),cwd,offline:row.args.includes("--offline")};})}));}catch(error){if(error instanceof UnsupportedReadySource)return;throw error;}
}
async function readyInputs(options:ReadyOptions,row:ReadyReceipt):Promise<boolean>{
 const root=readyRootV1(options);
 if(!runtimeSupportsV1("which")||row.resolutions.length!==options.requests.length||row.resolutions.some(value=>!cargoRegistryReadyResolutionV1(value)))return false;
 const paths=new Set(row.inputs.map(value=>value.path));if(paths.size!==row.inputs.length||row.inputs.some(value=>!cargoRegistryReadyPathV1(value.path)||value.digest===null&&value.bytes!==0)||row.inputs.reduce((sum,row)=>sum+row.bytes,0)>protocol.maximumTotalInputBytes)return false;
 for(const selection of options.requests)if(!paths.has(ownedSource(root,selection.manifest)))return false;
 for(const resolution of row.resolutions)for(const path of[resolution.workspaceManifest,resolution.lock,...resolution.packages.map(value=>value.manifest)])if(!paths.has(path))return false;
 const documents=new Map<string,Record<string,any>>();
 for(let index=0;index<row.inputs.length;index++){const input=row.inputs[index]!,actual=await sourceBytes(options,input.path,row.inputs.length-index);if(input.digest===null?actual!==undefined:!actual||actual.byteLength!==input.bytes||hash(actual)!==input.digest)return false;if(actual){try{documents.set(input.path,runtimeParseTomlV1(Buffer.from(actual).toString("utf8")) as Record<string,any>);}catch{return false;}}}
 for(const resolution of row.resolutions)if(!firstPartyLock(documents.get(resolution.lock)))return false;
 const owners=(manifest:string,document:Record<string,any>)=>{if(typeof document.package?.workspace==="string"){const path=ownedSource(root,resolve(root,dirname(manifest),document.package.workspace,"Cargo.toml")),owner=documents.get(path);return owner?{path,document:owner}:undefined;}let directory=dirname(manifest);for(let index=0;index<64;index++){const path=directory==="."?"Cargo.toml":directory+"/Cargo.toml",owner=documents.get(path);if(owner?.workspace)return{path,document:owner};if(directory===".")break;directory=dirname(directory);}return undefined;};
 for(const[manifest,document]of documents){if(!manifest.endsWith("Cargo.toml"))continue;const groups=[document.dependencies,document["dev-dependencies"],document["build-dependencies"],document.workspace?.dependencies,...Object.values(document.target??{}).flatMap((value:any)=>[value.dependencies,value["dev-dependencies"],value["build-dependencies"]])];
  if(document.patch!==undefined||document.replace!==undefined)return false;
  for(const key of["members","exclude","default-members"]){const members=document.workspace?.[key]??[];if(!Array.isArray(members)||members.some(value=>typeof value!=="string"||/[?*\[\]{}()!\\]/u.test(value)))return false;if(key!=="exclude")for(const member of members)if(!documents.has(ownedSource(root,resolve(root,dirname(manifest),member,"Cargo.toml"))))return false;}
  for(const group of groups){if(group===undefined)continue;if(!group||typeof group!=="object"||Array.isArray(group))return false;for(const[name,raw]of Object.entries(group)){let dependency=raw as any,owner=manifest;if(dependency?.workspace===true){const inherited=owners(manifest,document);if(!inherited)return false;owner=inherited.path;dependency=inherited.document.workspace?.dependencies?.[name];}if(!dependency||typeof dependency!=="object"||typeof dependency.path!=="string"||dependency.git!==undefined||dependency.registry!==undefined)return false;const source=ownedSource(root,resolve(root,dirname(owner),dependency.path,"Cargo.toml"));if(!documents.has(source))return false;}}
 }
 return true;
}
async function readReady(options:ReadyOptions,file:string,request:string):Promise<ReadyReceipt|undefined>{
 const bytes=await readPhysicalCargoSourceV1(file,{expectedBytes:null,version:1,root:options.storage.backing.root,maximumBytes:protocol.maximumReceiptBytes,remainingFiles:1},options.control);if(!bytes)return;let value:unknown;try{value=JSON.parse(Buffer.from(bytes).toString("utf8"));}catch{return;}
 if(validateJsonSchemaSubset(schema.definitions.Receipt,value,schema).length)return;const row=value as ReadyReceipt;try{if(row.request===request&&await readyInputs(options,row))return row;}catch(error){if(!(error instanceof UnsupportedReadySource))throw error;}
}
async function captureReady(options:ReadyOptions,request:string):Promise<ReadyReceipt|undefined>{
 if(!runtimeSupportsV1("which"))return;const root=readyRootV1(options),inputs=new Map<string,ReadyInput>(),documents=new Map<string,Record<string,any>>();let total=0;
 const observe=async(absolute:string)=>{const path=ownedSource(root,absolute);if(inputs.has(path))return documents.get(path);if(inputs.size>=protocol.maximumFiles)throw new UnsupportedReadySource("Bounded Cargo ready Source file capacity exceeded");const bytes=await sourceBytes(options,path,protocol.maximumFiles-inputs.size);total+=bytes?.byteLength??0;if(total>protocol.maximumTotalInputBytes)throw new UnsupportedReadySource("Bounded Cargo ready Source byte capacity exceeded");inputs.set(path,{path,digest:bytes?hash(bytes):null,bytes:bytes?.byteLength??0});if(!bytes)return;let value:Record<string,any>;try{value=runtimeParseTomlV1(Buffer.from(bytes).toString("utf8")) as Record<string,any>;}catch{throw new UnsupportedReadySource("Unsupported Cargo ready TOML syntax");}documents.set(path,value);return value;};
 for(const selection of options.requests){let directory=dirname(selection.manifest),owner:string|undefined;for(let depth=0;depth<64;depth++){const document=await observe(join(directory,"Cargo.toml"));if(document?.workspace){owner=directory;break;}if(typeof document?.package?.workspace==="string"){const explicit=resolve(directory,document.package.workspace);if(!(await observe(join(explicit,"Cargo.toml")))?.workspace)return;owner=explicit;break;}if(resolve(directory)===resolve(root))break;directory=dirname(directory);}if(!owner||!firstPartyLock(await observe(join(owner,"Cargo.lock"))))return;}
 const resolutions:CargoRegistryReadyResolutionV1[]=[];
 for(const selection of options.requests){
  let metadataText:string;try{metadataText=await captureOwnedCommandV1("cargo",["metadata","--locked","--offline","--format-version=1","--manifest-path",selection.manifest],selection.cwd,{control:options.control,env:{...options.environment,CARGO_NET_OFFLINE:"true"},output:{maximumBytes:protocol.maximumMetadataBytes,maximumLines:65536}});}catch{checkResourceLeaseControl(options.control);return;}const values=metadataText.split("\n").flatMap(line=>{try{const row=JSON.parse(line);return row&&Array.isArray(row.packages)?[row]:[];}catch{return [];}});
  if(values.length!==1)return;const metadata=values[0];if(typeof metadata.workspace_root!=="string"||!Array.isArray(metadata.packages)||metadata.packages.length>protocol.maximumFiles||!Array.isArray(metadata.resolve?.nodes)||metadata.packages.some((row:any)=>row.source!==null||typeof row.id!=="string"||typeof row.manifest_path!=="string"))return;
  const workspaceManifest=ownedSource(root,join(metadata.workspace_root,"Cargo.toml")),lock=ownedSource(root,join(metadata.workspace_root,"Cargo.lock")),members:string[]=[];
  await observe(join(root,workspaceManifest));await observe(join(root,lock));
  for(const item of metadata.packages){let directory=dirname(item.manifest_path);for(let depth=0;depth<64;depth++){
   const document=await observe(join(directory,"Cargo.toml"));if(document?.workspace){for(const key of["members","exclude"]){const rows=document.workspace[key]??[];if(!Array.isArray(rows)||rows.some((row:unknown)=>typeof row!=="string"))return;members.push(...rows);}break;}
   if(typeof document?.package?.workspace==="string"){const owner=await observe(resolve(directory,document.package.workspace,"Cargo.toml"));if(!owner?.workspace)return;for(const key of["members","exclude"])members.push(...(owner.workspace[key]??[]));break;}
   if(resolve(directory)===resolve(metadata.workspace_root)||resolve(directory)===resolve(root))break;const parent=dirname(directory),distance=relative(root,parent);if(parent===directory||isAbsolute(distance)||distance===".."||distance.startsWith(".."+sep))return;directory=parent;
  }}
  const resolution:CargoRegistryReadyResolutionV1={version:1,workspaceManifest,lock,members,packages:metadata.packages.map((row:any)=>({id:row.id,manifest:ownedSource(root,row.manifest_path),source:row.source})),resolved:metadata.resolve.nodes.map((row:any)=>row.id)};
  if(!cargoRegistryReadyResolutionV1(resolution))return;resolutions.push(resolution);
 }
 const receipt:ReadyReceipt={version:1,request,resolutions,inputs:[...inputs.values()].sort((a,b)=>a.path.localeCompare(b.path))};if(validateJsonSchemaSubset(schema.definitions.Receipt,receipt,schema).length||Buffer.byteLength(JSON.stringify(receipt))+1>protocol.maximumReceiptBytes||!await readyInputs(options,receipt))return;return receipt;
}

async function publishReady(options:ReadyOptions,namespace:string,file:string,encoded:string):Promise<void>{
 requireNativeStoragePathV1(options.storage.backing.root,namespace);await mkdir(namespace,{recursive:true});const temporary=requireNativeStoragePathV1(options.storage.backing.root,file+protocol.stageSuffix);
 let created=false;try{const previous=await lstat(temporary).catch(error=>{if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;});if(previous){if(!previous.isFile()||previous.isSymbolicLink()||previous.nlink!==1||previous.size>protocol.maximumReceiptBytes)throw Error("Original bounded Cargo ready stage required");await rm(temporary);}await writeFile(temporary,encoded,{flag:"wx"});created=true;checkResourceLeaseControl(options.control);await rename(temporary,file);}finally{if(created)await rm(temporary,{force:true});}
}

const archiveDigestsV1=new Map<string,string>(),digestMemosV1=new Map<string,DigestMemoV1>();
/** 🧊️ The persisted digest memo of one store root, shared by every process of the store. */
const digestMemoOfV1=(root:string):DigestMemoV1=>{let memo=digestMemosV1.get(root);if(!memo){memo=openDigestMemoV1(join(root,digestMemoPolicyV1.fileName));digestMemosV1.set(root,memo);}return memo;};
/** 💾️ Persists the digests computed since the last flush; a failed write costs only the next hash. */
const flushDigestMemoV1=(root:string):void=>{digestMemosV1.get(root)?.flush();};
/** 🔐️ SHA-256 of one regular, non-symlink registry archive; memoized per path by device, inode, size and nanosecond mtime so an untouched archive is hashed once and a rewritten one never reuses a stale digest. */
async function archiveDigestV1(root:string,path:string):Promise<string|undefined>{
 try{requireNativeStoragePathV1(root,path);const row=lstatSync(path,{bigint:true});if(!row.isFile()||row.isSymbolicLink())return undefined;
  const key=path+"\0"+row.dev+"\0"+row.ino+"\0"+row.size+"\0"+row.mtimeNs,memo=digestMemoOfV1(root),known=archiveDigestsV1.get(key)??memo.get(path,row);if(known)return known;
  const hash=createHash("sha256");for await(const chunk of createReadStream(path))hash.update(chunk as Buffer);
  const after=lstatSync(path,{bigint:true});if(after.ino!==row.ino||after.size!==row.size||after.mtimeNs!==row.mtimeNs)return undefined;
  const digest=hash.digest("hex");if(archiveDigestsV1.size>=16384)archiveDigestsV1.clear();archiveDigestsV1.set(key,digest);memo.set(path,row,digest);return digest;
 }catch{return undefined;}
}
/** 📥️ The bytes of one regular, non-symlink registry archive, bounded by 128 MiB. */
async function archiveBytesV1(root:string,path:string):Promise<Uint8Array|undefined>{
 try{requireNativeStoragePathV1(root,path);const row=lstatSync(path,{bigint:true});if(!row.isFile()||row.isSymbolicLink()||row.size>134217728n)return undefined;return new Uint8Array(await readFile(path));}catch{return undefined;}
}
/** 🗂️ The SHA-256 of every regular file below one extracted package directory keyed by relative path; symlinks are refused and an absent directory yields `undefined`. */
async function unpackedDigestsV1(root:string,path:string):Promise<ReadonlyMap<string,string>|undefined>{
 try{requireNativeStoragePathV1(root,path);if(!lstatSync(path).isDirectory())return undefined;const rows=new Map<string,string>();
  for(const entry of readdirSync(path,{withFileTypes:true,recursive:true})){if(entry.isDirectory())continue;if(!entry.isFile())return undefined;const full=join(entry.parentPath,entry.name),digest=await archiveDigestV1(root,full);if(digest===undefined)return undefined;rows.set(relative(path,full).split(sep).join("/"),digest);}
  return rows;
 }catch{return undefined;}
}
/** ♻️ Completes one extracted package directory in place from the given files; it is never moved aside or removed, so concurrent Cargo extractions and readers never see a partial or missing package. */
async function restoreUnpackedV1(root:string,path:string,files:ReadonlyMap<string,Uint8Array>):Promise<void>{requireNativeStoragePathV1(root,path);await installUnpackedV1(path,files);}
/** 📇️ Files an archive listing digest in the digest memo under its content checksum: a fixed stamp, because the answer depends on archive content alone. */
const listingKeyV1="archive-listing:",listingStampV1={dev:0n,ino:0n,size:0n,mtimeNs:0n};
/** 🧾️ Observes the registry directories of the image-resident Cargo home and the repository Source without granting any write. */
function fetchedPortV1(options:ReadyOptions):FetchedPortV1{const root=options.storage.backing.root;return{read:async path=>(await sourceBytes(options,path,protocol.maximumFiles))??undefined,digest:path=>archiveDigestV1(root,path),archive:path=>archiveBytesV1(root,path),unpacked:path=>unpackedDigestsV1(root,path),restore:(path,files)=>restoreUnpackedV1(root,path,files),listing:checksum=>digestMemoOfV1(root).get(listingKeyV1+checksum,listingStampV1),remember:(checksum,listing)=>digestMemoOfV1(root).set(listingKeyV1+checksum,listingStampV1,listing),list:path=>{try{requireNativeStoragePathV1(root,path);return readdirSync(path,{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>entry.name);}catch{return undefined;}}};}
/** 🕰️ Reports a changed Cargo readiness snapshot to the layer that owns the retry. */
function cargoInputsMovedV1(options:ReadyOptions,message:string):Error{return concurrentEditV1("generation",options.workspace,message,"snapshot");}
/** 🔎️ Proves an already complete locked registry without fetching, repair, or a persisted receipt. */
async function captureTransientFetchedV1(options:ReadyOptions,port:FetchedPortV1,sourcesIntact:(repair:boolean)=>Promise<boolean>):Promise<FetchedReceiptV1|undefined>{
 if(!options.requests.every(row=>row.args.includes("--locked")||row.args.includes("--frozen"))){console.log("[cargo registry] transient proof: unlocked / temporärer Nachweis: nicht gesperrt");return;}
 try{const manifests=options.requests.map(row=>ownedSource(readyRootV1(options),row.manifest)),request=hash(JSON.stringify([readyRootV1(options),manifests,options.requests.map(row=>row.args)]));
  const receipt=await captureFetchedV1({request,manifests,home:options.home},port);if(!receipt){console.log("[cargo registry] transient proof: archives unavailable / temporärer Nachweis: Archive fehlen");return;}if(!await sourcesIntact(false)){console.log("[cargo registry] transient proof: sources differ / temporärer Nachweis: Quellen abweichend");return;}
  if(!await fetchedReceiptRowsV1(receipt,port)||!await fetchedHoldsV1(receipt,options.home,port)){console.log("[cargo registry] transient proof: changed / temporärer Nachweis: geändert");return;}console.log("[cargo registry] transient proof: complete / temporärer Nachweis: vollständig");return receipt;
 }catch(error){if(error instanceof UnsupportedReadySource){console.log("[cargo registry] transient proof: source outside held checkout / temporärer Nachweis: Quelle außerhalb des gehaltenen Quellstands");return;}throw error;}
}
/** 🟢️ Refreshes Cargo readiness before lending the retained registry to a one-shot consumer. */
export function withRepositoryCargoRegistryReadyV1<T>(options:ReadyOptions,custody:(body:()=>Promise<void>)=>Promise<void>,fetch:()=>Promise<void>,body:()=>Promise<T>):Promise<T>{
 const scope=registrySourcesV1.getStore();let source=scope;if(scope){if(!scope.live||!scope.accepting||scope.workspace!==options.workspace)throw Error("Original retained Cargo registry source required");if(options.sourceRoot!==scope.root){const authority=readNativeCallerAuthorityV1(options.invocation.capabilities);requireIssuedResourceControlInvocationV1(options.control,options.invocation);requireNativeCallerCheckoutV1(authority,options.workspace,"orchestration.cargo-network-workspace-refused");if(options.sourceRoot!==authority.repositoryRoot)throw Error("Original retained Cargo registry source required");source=undefined;}}
 const selected:ReadyOptions=source?{...options,requests:Object.freeze(options.requests.map(row=>Object.freeze({...row,args:Object.freeze([...row.args])}))),environment:Object.freeze({...options.environment}),registrySource:source}:{...options,registrySource:undefined};if(source){if(source.invocation!==selected.invocation)throw Error("Original retained Cargo registry source required");if(source.managed)requireIssuedResourceControlInvocationV1(selected.control,source.invocation);else requireIssuedResourceControlRefinementV1(source.control,selected.control);for(const row of selected.requests){ownedSource(source.root,row.manifest);const cwd=relative(source.root,resolve(row.cwd));if(isAbsolute(cwd)||cwd===".."||cwd.startsWith(".."+sep))throw Error("Original retained Cargo registry selection required");}}
 let consumed=false;
 const consume=():Promise<T>=>{consumed=true;return body();};
 const task=retryOnConcurrentEditV1("snapshot",async()=>{if(scope)await scope.recheck();const result=await withRepositoryCargoRegistryReadyOnceV1(selected,custody,fetch,consume);if(scope)await scope.recheck();return result;},{signal:options.control.signal,retryable:()=>!consumed});if(scope){scope.pending.add(task);void task.then(()=>scope.pending.delete(task),error=>{scope.pending.delete(task);if(!scope.failed){scope.failed=true;scope.failure=error;}});}return task;
}
async function withRepositoryCargoRegistryReadyOnceV1<T>(options:ReadyOptions,custody:(body:()=>Promise<void>)=>Promise<void>,fetch:()=>Promise<void>,body:()=>Promise<T>):Promise<T>{
 const {control,storage}=options;requireNativeStorageReservationV1(storage,control);const held=registryReadersV1.getStore();if(held)return registryReadOperationV1(held,options,body);if(storage.allocation.kind!=="compiler-workspace"||options.home!==options.environment.CARGO_HOME||options.requests.length<1||options.requests.length>64)throw Error("Original bounded Cargo ready storage and selection required");await storage.recheck();const directory=machinePathV1(options.workspace,".cache/b/l/m/data"),resource="cargo:registry:"+options.home,lease={directory,resource,signal:control.signal,control},identity=requestIdentity(options),fetchLease={directory,resource:"cargo:registry-fetch:"+options.home+":"+(identity??"-"),signal:control.signal,control},namespace=requireNativeStoragePathV1(storage.backing.root,join(options.home,protocol.namespace)),file=identity?requireNativeStoragePathV1(storage.backing.root,join(namespace,String(Number.parseInt(identity.slice(0,8),16)%protocol.slots)+protocol.entrySuffix)):undefined;
 const fetchedFile=identity?requireNativeStoragePathV1(storage.backing.root,join(namespace,fetchedEntryNameV1(Number.parseInt(identity.slice(0,8),16)%protocol.slots))):undefined,fetchedPort=fetchedPortV1(options);
 const sourcesIntact=(repair:boolean):Promise<boolean>=>profilePhaseV1("cargo.registry.sources-intact",async()=>{
  const profile=repoProfileV1();
  let rows;
  try {
   rows=await profile.phase("cargo.registry.lock-preparation",()=>fetchedLockedOfV1(
    options.requests.map(row=>ownedSource(readyRootV1(options),row.manifest)),fetchedPort.read,
   ));
  } catch(error) {
   if(error instanceof UnsupportedReadySource)return true;
   throw error;
  }
  return profileRegistryIntegrityV1(
   profile,
   async()=>rows===undefined||await fetchedSourcesV1(options.home,fetchedPort,rows,repair),
   ()=>flushDigestMemoV1(options.storage.backing.root),
  );
 },repair?"repair":"check");
 const readFetched=():Promise<FetchedReceiptV1|undefined>=>profilePhaseV1("cargo.registry.fetched-receipt",async()=>{if(!identity||!fetchedFile)return;const bytes=await readPhysicalCargoSourceV1(fetchedFile,{expectedBytes:null,version:1,root:storage.backing.root,maximumBytes:protocol.maximumReceiptBytes,remainingFiles:1},options.control);if(!bytes)return;const receipt=readFetchedReceiptV1(Buffer.from(bytes).toString("utf8"),identity);return receipt&&await fetchedHoldsV1(receipt,options.home,fetchedPort)?receipt:undefined;});
 const consume=async()=>{const reader=await acquireQueuedResourceLease({...lease,owner:randomBytes(8).toString("base64url"),mode:"shared",sharedCohort:true});try{await storage.recheck();const receipt=identity&&file?await readReady(options,file,identity):undefined,fetched=receipt?undefined:await readFetched()??await captureTransientFetchedV1(options,fetchedPort,sourcesIntact);const rows=fetched?await fetchedReceiptRowsV1(fetched,fetchedPort):undefined;if((receipt||rows)&&await sourcesIntact(false)){const proof=async()=>requestIdentity(options)===identity&&(receipt?await readyInputs(options,receipt):!!fetched&&await fetchedHoldsV1(fetched,options.home,fetchedPort));const value=await withRegistryReadScopeV1(options,body,proof);if(receipt&&!await readyInputs(options,receipt))throw cargoInputsMovedV1(options,"Original Cargo ready inputs changed during consumption");if(fetched&&!await fetchedHoldsV1(fetched,options.home,fetchedPort))throw cargoInputsMovedV1(options,"Original Cargo fetched registry changed during consumption");await storage.recheck();return{hit:true as const,value};}return{hit:false as const};}finally{reader.release();}};
 {const ready=await consume();if(ready.hit)return ready.value;}
 let claimed:ReadyReceipt|undefined,fetchedClaim:FetchedReceiptV1|undefined;await custody(()=>withNativeStorageReadCustodyV1(storage,control,1,async()=>{const writer=await acquireQueuedResourceLease({...fetchLease,owner:randomBytes(8).toString("base64url"),mode:"exclusive"});try{
  await sourcesIntact(true);
  claimed=identity&&file?await readReady(options,file,identity):undefined;if(!claimed){fetchedClaim=await readFetched();if(!fetchedClaim){await fetch();await sourcesIntact(true);}if(!fetchedClaim&&identity&&file){let receipt:ReadyReceipt|undefined;try{receipt=await captureReady(options,identity);}catch(error){if(!(error instanceof UnsupportedReadySource))throw error;}if(receipt){const encoded=JSON.stringify(receipt)+"\n";await publishReady(options,namespace,file,encoded);claimed=await readReady(options,file,identity);if(!claimed)throw Error("Original Cargo ready publication changed");}}
  if(!claimed&&!fetchedClaim&&identity&&fetchedFile){let manifests:string[]|undefined;try{manifests=options.requests.map(row=>ownedSource(readyRootV1(options),row.manifest));}catch(error){if(!(error instanceof UnsupportedReadySource))throw error;}const captured=manifests&&await captureFetchedV1({request:identity,manifests,home:options.home},fetchedPort);if(captured){await publishReady(options,namespace,fetchedFile,JSON.stringify(captured)+"\n");fetchedClaim=await readFetched();}}}
 }finally{writer.release();}}));
 const reader=await acquireQueuedResourceLease({...lease,owner:randomBytes(8).toString("base64url"),mode:"shared",sharedCohort:true});try{await storage.recheck();if(claimed&&!await readyInputs(options,claimed))throw cargoInputsMovedV1(options,"Original Cargo ready inputs changed before consumption");const rows=fetchedClaim?await fetchedReceiptRowsV1(fetchedClaim,fetchedPort):undefined;if(fetchedClaim&&!(rows&&await fetchedArchivesHoldV1(fetchedClaim,rows,options.home,fetchedPort)))throw cargoInputsMovedV1(options,"Original Cargo fetched registry changed before consumption");const proof=claimed||fetchedClaim?async()=>requestIdentity(options)===identity&&(claimed?await readyInputs(options,claimed):!!fetchedClaim&&await fetchedHoldsV1(fetchedClaim,options.home,fetchedPort)):undefined;const value=await withRegistryReadScopeV1(options,body,proof);if(claimed&&!await readyInputs(options,claimed))throw cargoInputsMovedV1(options,"Original Cargo ready inputs changed during consumption");if(fetchedClaim&&rows&&!await fetchedArchivesHoldV1(fetchedClaim,rows,options.home,fetchedPort))throw cargoInputsMovedV1(options,"Original Cargo fetched registry changed during consumption");await storage.recheck();return value;}finally{reader.release();}
}
