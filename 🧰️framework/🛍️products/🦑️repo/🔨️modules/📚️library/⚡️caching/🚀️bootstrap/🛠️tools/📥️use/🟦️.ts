import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{createIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{withNxSdkDerivativeReaderV1,readNxSdkDerivativeMaterialV1}from"../📦️sdk/📥️source/🔗️derivative/📥️reader/🟦️.ts";
import{nxAuthorizerBundlePolicyV1,nxAuthorizerBundleToolkitV1}from"../🔏️authorizers/📦️bundle/🟦️.ts";
import {repositoryCachePartitionRootV1} from "../../../../📦️packages/🟦️typescript/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {withRepositoryToolingStoreV1} from "../../../../📦️packages/🟦️typescript/💾️storage/🔒️enforcement/🛠️tools/🟦️.ts";
import {callerMachineRootV1} from "../../../../📦️packages/🟦️typescript/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {join,resolve,isAbsolute,basename,dirname} from "node:path";
import {fileURLToPath} from "node:url";
import {mkdirSync,readFileSync,writeFileSync,renameSync,rmSync,lstatSync,realpathSync} from "node:fs";
import {createServer,type Socket} from "node:net";
import {randomUUID,createHash} from "node:crypto";
import {withResourceLeases,requireMaterializedPathV1,checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {receiveScriptProcessInvocation,scriptInvocationEnvironment,checkScriptInvocation,SCRIPT_PROCESS_INVOCATION_ENV,type ScriptInvocation,type ScriptProcessEnvelope} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import witnessSchema from "./🧬️schema/📥️witness.json" with {type:"json"};
import graphBindingSchema from "./🧬️schema/🔍️graph-binding.json" with {type:"json"};
import { refuseCachingV1 } from "../../../📖️texts/🟦️.ts";
import{readNxSdkSourceMetadataReadV1,readNxSdkSourceIndexV1,nxSdkSourceIndexPolicyV1}from"../📦️sdk/📥️source/🔗️derivative/🔏️index/🟦️.ts";
import{assertToolingPatchV1,toolPatchAdditions,verifyToolingPatchImagesV1}from"../🩹️patch/🟦️.ts";
import patchSchema from"../🩹️patch/🧬️schema/🔣️.json" with{type:"json"};
import{requireNxSdkSourceControlV1}from"../📦️sdk/📥️source/🔗️derivative/🔏️index/📂️tree/🟦️.ts";
import{adoptedReadOnlyDirectoryV1}from"../../../../../../../../🔨️modules/🏃️process/🔒️leases/🎛️control/🟦️.ts";
import type{RepositoryToolingStoreV1}from"../../../../📦️packages/🟦️typescript/💾️storage/🔒️enforcement/🛠️tools/🟦️.ts";

export type NxToolingUseStorageV1={readonly directory:string;readonly witnessDirectory:string};
export type NxToolingUseAuthorityV1={readonly identity:string;readonly toolkitRoot:string;readonly authorizer?:string;readonly invocation:ScriptInvocation;readonly reader?:(token:string)=>Promise<object|undefined>};
export type NxToolingUseWitnessV1={readonly version:1;readonly identity:string;readonly toolkitRoot:string;readonly processId:number;readonly nonce:string;readonly startedAt:number;readonly original:ScriptProcessEnvelope;readonly endpoint:{readonly host:"127.0.0.1";readonly port:number}};

type ToolingUseScopeV1={store:RepositoryToolingStoreV1;control:ResourceLeaseControl;invocation:ScriptInvocation;accepting:boolean;pending:Set<Promise<unknown>>;failed:boolean;failure:unknown};
const toolingUseScopesV1=new WeakMap<NxToolingUseWitnessV1,ToolingUseScopeV1>();
/** 🔍️ The live toolkit recipe, shared source index and two observed graph-relevant files. */
export type NxToolingGraphBindingV1=Readonly<{version:1;tooling:string;snapshot:string;sourceIndex:string;entry:string;graphCache:string}>;
/** 🧬️ Captures actual Nx graph files only inside their issued toolkit-use scope. */
export function captureNxToolingGraphBindingV1(witness:NxToolingUseWitnessV1,control:ResourceLeaseControl):Promise<NxToolingGraphBindingV1>{
 const scope=toolingUseScopesV1.get(witness);if(!scope?.accepting)return Promise.reject(refuseCachingV1("invalid","bootstrap.original-live-nx-toolkit-witness-required"));if(scope.pending.size>=graphBindingSchema.$defs.Protocol.const.maximumPending)return Promise.reject(refuseCachingV1("invalid","bootstrap.bounded-nx-toolkit-binding-operations-required"));
 const task=captureNxToolingGraphBindingOwnedV1(witness,control,scope);scope.pending.add(task);void task.then(()=>scope.pending.delete(task),error=>{scope.pending.delete(task);if(!scope.failed){scope.failed=true;scope.failure=error;}});return task;
}
async function captureNxToolingGraphBindingOwnedV1(witness:NxToolingUseWitnessV1,control:ResourceLeaseControl,scope:ToolingUseScopeV1):Promise<NxToolingGraphBindingV1>{
 requireIssuedResourceControlRefinementV1(scope.control,control);requireIssuedResourceControlInvocationV1(control,scope.invocation);checkResourceLeaseControl(control);checkScriptInvocation(scope.invocation);
 const adopted=adoptedReadOnlyDirectoryV1(witness.toolkitRoot),context={root:adopted===undefined?scope.store.root:dirname(dirname(adopted)),control:scope.store.control,check:(actual:ResourceLeaseControl)=>requireNxSdkSourceControlV1(scope.store,actual),recheck:async()=>{await scope.store.recheck();}},read=(name:string)=>readNxSdkSourceMetadataReadV1(join(witness.toolkitRoot,...name.split("/")),context,4194304,control),names=[".semio-nx-tooling.json",".semio-sdk-material.json","package.json","node_modules/nx/dist/bin/nx.js","node_modules/nx/dist/src/project-graph/nx-deps-cache.js"],first:Buffer[]=[];
 await scope.store.recheck();for(const name of names)first.push(await read(name));
 const marker=JSON.parse(first[0]!.toString()),material=readNxSdkDerivativeMaterialV1(JSON.parse(first[1]!.toString())),manifest=JSON.parse(first[2]!.toString()),keys=Object.keys(manifest.patchedDependencies??{}).filter(name=>name.startsWith("nx@")),hash=(bytes:Buffer)=>createHash("sha256").update(bytes).digest("hex"),entry=hash(first[3]!),graphCache=hash(first[4]!);
 if(marker.version!==1||marker.digest!==witness.identity||keys.length!==1||marker.patches?.[keys[0]!]?.files?.["dist/src/project-graph/nx-deps-cache.js"]!==graphCache)throw Error("Exact owned Nx graph patch receipt required");
 for(const[index,name]of names.entries())if(!(await read(name)).equals(first[index]!))throw Error("Nx graph toolkit bytes changed");await scope.store.recheck();checkResourceLeaseControl(control);checkScriptInvocation(scope.invocation);if(toolingUseScopesV1.get(witness)!==scope)throw refuseCachingV1("invalid","bootstrap.original-live-nx-toolkit-witness-required");
 await verifyNxToolingPatchImagesOwnedV1(witness,control,scope);const binding={version:1 as const,tooling:witness.identity,snapshot:material.snapshot,sourceIndex:material.sourceIndex,entry,graphCache};if(validateJsonSchemaSubset(graphBindingSchema,binding).length)throw refuseCachingV1("invalid","bootstrap.closed-nx-graph-toolkit-binding-required");return Object.freeze(binding);
}
/** 🧾️ Compares file bytes to an indexed extent and digest without granting source authority. */
export function requireNxIndexedBytesV1(row:Readonly<{bytes?:number;sha256?:string}>,bytes:Uint8Array):void{if(bytes.byteLength!==row.bytes||createHash("sha256").update(bytes).digest("hex")!==row.sha256)throw refuseCachingV1("invalid","bootstrap.exact-indexed-nx-bytes-required");}
/** 🩹️ Checks indexed Nx files and pristine-derived patch images under issued live custody. */
export function verifyNxToolingPatchImagesV1(witness:NxToolingUseWitnessV1,control:ResourceLeaseControl):Promise<void>{
 const scope=toolingUseScopesV1.get(witness);if(!scope?.accepting)return Promise.reject(refuseCachingV1("invalid","bootstrap.original-live-nx-toolkit-witness-required"));if(scope.pending.size>=graphBindingSchema.$defs.Protocol.const.maximumPending)return Promise.reject(refuseCachingV1("invalid","bootstrap.bounded-nx-toolkit-binding-operations-required"));
 const task=verifyNxToolingPatchImagesOwnedV1(witness,control,scope);scope.pending.add(task);void task.then(()=>scope.pending.delete(task),error=>{scope.pending.delete(task);if(!scope.failed){scope.failed=true;scope.failure=error;}});return task;
}
async function verifyNxToolingPatchImagesOwnedV1(witness:NxToolingUseWitnessV1,control:ResourceLeaseControl,scope:ToolingUseScopeV1):Promise<void>{
 requireIssuedResourceControlRefinementV1(scope.control,control);requireIssuedResourceControlInvocationV1(control,scope.invocation);checkResourceLeaseControl(control);checkScriptInvocation(scope.invocation);
 const adopted=adoptedReadOnlyDirectoryV1(witness.toolkitRoot),context={root:adopted===undefined?scope.store.root:dirname(dirname(adopted)),control:scope.store.control,check:(actual:ResourceLeaseControl)=>requireNxSdkSourceControlV1(scope.store,actual),recheck:async()=>{await scope.store.recheck();}},read=(path:string,maximum:number)=>readNxSdkSourceMetadataReadV1(path,context,maximum,control),tool=(name:string)=>join(witness.toolkitRoot,...name.split("/")),limit=patchSchema.definitions.Protocol.const.maximumBytes,hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
 await scope.store.recheck();const manifestBytes=await read(tool("package.json"),limit),materialBytes=await read(tool(".semio-sdk-material.json"),limit),manifest=JSON.parse(manifestBytes.toString()),material=readNxSdkDerivativeMaterialV1(JSON.parse(materialBytes.toString())),keys=Object.keys(manifest.patchedDependencies??{}).filter(key=>key.startsWith("nx@"));if(keys.length!==1)throw refuseCachingV1("invalid","bootstrap.exact-nx-patch-input-required");const patchPath=manifest.patchedDependencies[keys[0]!];if(typeof patchPath!=="string"||!/^patches\/[a-f0-9]{64}\.patch$/u.test(patchPath))throw refuseCachingV1("invalid","bootstrap.exact-nx-patch-input-required");const patchBytes=await read(tool(patchPath),limit),patch=patchBytes.toString("utf8");assertToolingPatchV1(patch);const paths=[...toolPatchAdditions(patch).keys()];if(!paths.length||paths.length>patchSchema.definitions.Protocol.const.maximumFiles)throw refuseCachingV1("invalid","bootstrap.bounded-nx-patch-images-required");
 const base=join(context.root,"sdk",material.snapshot),indexBytes=await read(join(base,nxSdkSourceIndexPolicyV1.index),nxSdkSourceIndexPolicyV1.maximumIndexBytes);if(hash(indexBytes)!==material.sourceIndex)throw refuseCachingV1("invalid","bootstrap.exact-shared-sdk-source-index-required");const index=readNxSdkSourceIndexV1(JSON.parse(indexBytes.toString()));if(index.snapshot!==material.snapshot)throw refuseCachingV1("invalid","bootstrap.exact-pristine-sdk-source-index-required");const entries=new Map(index.entries.map(row=>[row.path,row])),source=new Map<string,Uint8Array>(),actual=new Map<string,Uint8Array>();let sourceBytes=0,actualBytes=0;
 for(const path of paths){const row=entries.get("node_modules/nx/"+path);if(!row||row.kind!=="file")throw refuseCachingV1("invalid","bootstrap.indexed-pristine-nx-patch-image-required");const before=await read(join(base,"node_modules/nx",...path.split("/")),limit-sourceBytes),after=await read(tool("node_modules/nx/"+path),limit-actualBytes);sourceBytes+=before.length;actualBytes+=after.length;requireNxIndexedBytesV1(row,before);source.set(path,before);actual.set(path,after);await control.yieldContinuation();}
 const patched=new Set(paths.map(path=>"node_modules/nx/"+path));let ownedBytes=actualBytes,verified=0;for(const row of index.entries){if(row.kind!=="file"||!row.path.startsWith("node_modules/nx/")||patched.has(row.path))continue;const bytes=await read(tool(row.path),nxSdkSourceIndexPolicyV1.maximumOwnedBytes-ownedBytes);ownedBytes+=bytes.length;requireNxIndexedBytesV1(row,bytes);if(++verified%nxSdkSourceIndexPolicyV1.continuationEntries===0){await control.publish({resource:"nx:owned-source-verification:"+verified,mode:"shared",elapsedMs:0});await control.yieldContinuation();await scope.store.recheck();}} 
 verifyToolingPatchImagesV1(source,patch,actual);for(const path of paths)if(!(await read(tool("node_modules/nx/"+path),limit)).equals(actual.get(path)!))throw refuseCachingV1("failed","bootstrap.nx-patched-image-changed-during-verification");if(!(await read(tool("package.json"),limit)).equals(manifestBytes)||!(await read(tool(".semio-sdk-material.json"),limit)).equals(materialBytes)||!(await read(tool(patchPath),limit)).equals(patchBytes)||!(await read(join(base,nxSdkSourceIndexPolicyV1.index),nxSdkSourceIndexPolicyV1.maximumIndexBytes)).equals(indexBytes))throw refuseCachingV1("failed","bootstrap.nx-patch-authority-changed-during-verification");await scope.store.recheck();checkResourceLeaseControl(control);checkScriptInvocation(scope.invocation);if(toolingUseScopesV1.get(witness)!==scope)throw refuseCachingV1("invalid","bootstrap.original-live-nx-toolkit-witness-required");
}
/** 🔒️ Keeps the selected observed Nx graph files and live custody across an operation. */
export async function withBoundNxToolingGraphV1<T>(witness:NxToolingUseWitnessV1,expected:NxToolingGraphBindingV1,control:ResourceLeaseControl,body:(binding:NxToolingGraphBindingV1)=>Promise<T>):Promise<T>{
 if(validateJsonSchemaSubset(graphBindingSchema,expected).length)throw refuseCachingV1("invalid","bootstrap.closed-nx-graph-toolkit-binding-required");const key=(row:NxToolingGraphBindingV1)=>JSON.stringify([row.version,row.tooling,row.snapshot,row.sourceIndex,row.entry,row.graphCache]),wanted=key(expected),first=await captureNxToolingGraphBindingV1(witness,control);if(key(first)!==wanted)throw refuseCachingV1("failed","bootstrap.nx-graph-toolkit-binding-changed");const result=await body(first),last=await captureNxToolingGraphBindingV1(witness,control);if(key(last)!==wanted)throw refuseCachingV1("failed","bootstrap.nx-graph-toolkit-binding-changed-during-read");return result;
}

/** 🗂️ Names the shared physical toolkit lifetime namespace for one workspace. */
export function nxToolingUseStorageV1(root:string):NxToolingUseStorageV1{return {directory:machinePathV1(root,".cache/b/l/m/data"),witnessDirectory:join(repositoryCachePartitionRootV1(root,"tools"),"use")};}

/** 🎟️ Keeps one exact immutable toolkit, and the authorizer bundle that runs beside it, in use through its original owned operation. */
export async function withNxToolingUseV1<T>(storage:NxToolingUseStorageV1,authority:NxToolingUseAuthorityV1,phaseControl:ResourceLeaseControl,run:(witness:NxToolingUseWitnessV1,actualPhase:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const {identity,invocation}=authority,toolkitRoot=resolve(authority.toolkitRoot),control=phaseControl;requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);
 if(!/^[a-f0-9]{64}$/u.test(identity)||authority.authorizer!==undefined&&!/^[a-f0-9]{64}$/u.test(authority.authorizer)||!isAbsolute(authority.toolkitRoot)||basename(toolkitRoot)!==identity||realpathSync(toolkitRoot)!==toolkitRoot||JSON.parse(readFileSync(join(toolkitRoot,".semio-nx-tooling.json"),"utf8")).digest!==identity)throw refuseCachingV1("invalid","bootstrap.exact-loaded-immutable-toolkit-receipt-required");
 const directory=requireMaterializedPathV1(storage.witnessDirectory),nonce=randomUUID(),path=requireMaterializedPathV1(join(directory,nonce+".json")),staged=requireMaterializedPathV1(join(directory,"."+nonce+".tmp"));
 return withResourceLeases({directory:storage.directory,signal:control.signal,control,resources:[{resource:"nx-tooling:"+identity,mode:"shared"},...(authority.authorizer===undefined?[]:[{resource:nxAuthorizerBundlePolicyV1.lease+authority.authorizer,mode:"shared" as const}])]},async()=>{const root=callerMachineRootV1(invocation.capabilities);return withRepositoryToolingStoreV1(root,invocation,control,(store,actualPhase)=>withNxSdkDerivativeReaderV1(root,store,toolkitRoot,identity,actualPhase,async()=>{
  const sockets=new Set<Socket>();let witness:NxToolingUseWitnessV1|undefined,useScope:ToolingUseScopeV1|undefined,active=false;
  const server=createServer({allowHalfOpen:true},socket=>{
   sockets.add(socket);socket.once("close",()=>sockets.delete(socket));socket.on("error",()=>{});socket.setTimeout(10000,()=>socket.destroy());let input="";
   let answered=false;socket.on("data",async bytes=>{input+=bytes.toString("utf8");if(input.length>128){socket.destroy();return;}if(answered||!input.includes("\n"))return;answered=true;try{checkResourceLeaseControl(control);checkResourceLeaseControl(actualPhase);let response:object|undefined;if(active&&input===nonce+"\n")response=witness;else if(active&&input.startsWith(nonce+" ")&&/^[a-f0-9]{32}\n$/u.test(input.slice(nonce.length+1)))response=await authority.reader?.(input.slice(nonce.length+1,-1));checkResourceLeaseControl(control);checkResourceLeaseControl(actualPhase);socket.end(active&&response?JSON.stringify(response):"");}catch{socket.destroy();}});
  });
  try{
   await new Promise<void>((accept,reject)=>{server.once("error",reject);server.listen({host:"127.0.0.1",port:0},()=>accept());});
   checkResourceLeaseControl(control);checkResourceLeaseControl(actualPhase);const endpoint=server.address();if(!endpoint||typeof endpoint==="string")throw refuseCachingV1("invalid","bootstrap.original-finite-toolkit-endpoint-required");
   witness={version:1,identity,toolkitRoot,processId:process.pid,nonce,startedAt:Date.now(),original:JSON.parse(scriptInvocationEnvironment(invocation,{})[SCRIPT_PROCESS_INVOCATION_ENV]!),endpoint:{host:"127.0.0.1",port:endpoint.port}};
   if(validateJsonSchemaSubset(witnessSchema,witness).length)throw refuseCachingV1("failed","bootstrap.original-finite-toolkit-witness-refused");
   mkdirSync(directory,{recursive:true});if(lstatSync(directory).isSymbolicLink())throw refuseCachingV1("invalid","bootstrap.finite-toolkit-witness-directory-must-be-physical");
   writeFileSync(staged,JSON.stringify(witness),{flag:"wx",mode:0o600});renameSync(staged,path);active=true;useScope={store,control:actualPhase,invocation,accepting:true,pending:new Set(),failed:false,failure:undefined};toolingUseScopesV1.set(witness,useScope);
   checkResourceLeaseControl(actualPhase);const result=await run(witness,actualPhase);useScope.accepting=false;await Promise.allSettled([...useScope.pending]);if(useScope.failed)throw useScope.failure;checkResourceLeaseControl(actualPhase);return result;
  }finally{
   if(useScope){useScope.accepting=false;await Promise.allSettled([...useScope.pending]);}active=false;if(witness)toolingUseScopesV1.delete(witness);try{rmSync(path,{force:true});rmSync(staged,{force:true});}finally{for(const socket of sockets)socket.destroy();if(server.listening)await new Promise<void>((accept,reject)=>server.close(error=>error?reject(error):accept()));}
  }
 }));});
}

/** 🧷️ The actual immutable module owns its independent process use, of its own bundle directory and of the dependency generation beside it, until the original task body closes. */
export async function withNxLoadedToolingUseV1<T>(environment:Readonly<Record<string,string|undefined>>,run:()=>Promise<T>):Promise<T>{
 const{identity,toolkitRoot,authorizer}=nxAuthorizerBundleToolkitV1(dirname(fileURLToPath(import.meta.url)));
 return receiveScriptProcessInvocation(environment,original=>{const root=callerMachineRootV1(original.capabilities);return withRepositoryToolingStoreV1(root,original,createIssuedResourceControlV1(original,"cache:entry",0),(_store,actualPhase)=>withNxToolingUseV1(nxToolingUseStorageV1(root),{identity,toolkitRoot,authorizer,invocation:original},actualPhase,async()=>{
  const key="SEMIO_NX_TASK_USE_OWNER_PID",previous=process.env[key];process.env[key]=String(process.pid);
  try{return await run()}finally{if(previous===undefined)delete process.env[key];else process.env[key]=previous;}
 }));});
}
