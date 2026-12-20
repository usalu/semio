import bindingDiagnosticSchema from "./📋️binding-diagnostic.json" with { type: "json" };
import {repositoryCacheStorePartitionRootV1} from "../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import { javascriptInstallSchemaV1 as installSchema } from "../🧱️schemas/🟦️.ts";
import { requireNativeStoragePathV1 } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import { lstat, open } from "node:fs/promises";
import { withArtifactDescriptorV1, artifactReadFlagsV1 } from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import { createHash } from "node:crypto";
import { requireIssuedResourceControlInvocationV1, requireIssuedResourceControlRefinementV1, type ScriptInvocation } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { checkResourceLeaseControl, requireMaterializedPathV1, type ResourceLeaseControl } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { relative, join, resolve } from "node:path";
import { lstatSync, readdirSync, readFileSync, readlinkSync, realpathSync, statSync } from "node:fs";
import { danglingDependencyEntryV1 } from "../../♻️collection/🟦️.ts";
import { type RepositoryCacheStoreV1, requireRepositoryCacheStoreReadCustodyV1 } from "../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import { requireNativeStorageReservationV1 } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import { repositoryCachePartitionRootV1 } from "../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {sameCallerCheckoutV1} from "../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { refuseCachingV1 } from "../../../../📖️texts/🟦️.ts";

/** 🗑️ Selects every store generation no current plan and no live Source binding references, so retired generations never outlive their last binding. */
export function selectObsoleteJavascriptDependencyGenerationsV1(names:readonly string[],currentPrefixes:readonly string[],bindingTargets:readonly string[]):readonly string[]{const policy=installSchema.$defs.ObsoleteGenerationProtocol.const,prefix=new RegExp(policy.prefixPattern,"u"),target=new RegExp(policy.targetPattern,"u"),keep=new Set(currentPrefixes);for(const value of bindingTargets){const match=target.exec(value);if(match)keep.add(match[1]!);}return Object.freeze(names.filter(name=>prefix.test(name)&&!keep.has(name)).sort());}
/** 📁️ Names the store directory every generation of the selected JavaScript manager lives in. */
export const javascriptDependencyGenerationDirectoryV1:string=installSchema.$defs.ManagerProtocol.const.generationDirectory;
/** 📜️ Shares the bounded retained-descriptor reader under explicit verification-only custody. */
export async function readJavascriptDependencyBindingReceiptReadV1(context:JavascriptDependencyReadContextV1,path:string,control:ResourceLeaseControl):Promise<Readonly<{value:unknown;fingerprint:string}>>{
 checkJavascriptDependencyReadContextV1(context,control);await context.recheck(control);checkJavascriptDependencyReadContextV1(context,control);checkJavascriptDependencyReadContextV1(context,control);requireNativeStoragePathV1(context.root,path);const before=await lstat(path,{bigint:true});checkJavascriptDependencyReadContextV1(context,control);if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size>BigInt(projectionPolicy.maximumReceiptBytes))throw Error("Original bounded dependency binding receipt required");const keys=["dev","ino","size","mode","mtimeNs","ctimeNs"]as const,same=(facts:typeof before)=>keys.every(key=>before[key]===facts[key]);return withArtifactDescriptorV1(()=>open(path,artifactReadFlagsV1()),async file=>{checkJavascriptDependencyReadContextV1(context,control);const opened=await file.stat({bigint:true});checkJavascriptDependencyReadContextV1(context,control);if(!same(opened))throw Error("Original dependency receipt descriptor changed");const bytes=Buffer.alloc(Number(before.size));let offset=0;while(offset<bytes.length){checkJavascriptDependencyReadContextV1(context,control);const row=await file.read(bytes,offset,Math.min(projectionPolicy.chunkBytes,bytes.length-offset),offset);checkJavascriptDependencyReadContextV1(context,control);if(!row.bytesRead)throw Error("Original dependency receipt extent changed");offset+=row.bytesRead;}await context.recheck(control);checkJavascriptDependencyReadContextV1(context,control);const extra=await file.read(Buffer.alloc(1),0,1,offset);checkJavascriptDependencyReadContextV1(context,control);const final=await file.stat({bigint:true});checkJavascriptDependencyReadContextV1(context,control);const named=await lstat(path,{bigint:true});checkJavascriptDependencyReadContextV1(context,control);if(extra.bytesRead||!same(final)||!same(named))throw Error("Original dependency receipt changed while reading");checkJavascriptDependencyReadContextV1(context,control);return Object.freeze({value:JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)),fingerprint:keys.map(key=>String(before[key])).join(":")+":"+createHash("sha256").update(bytes).digest("hex")});});
}
/** 🪢️ Checks actual caller lineage independently of a read-only verification provider. */
export function checkJavascriptDependencyReadContextV1(context:JavascriptDependencyReadContextV1,control:ResourceLeaseControl):void{requireIssuedResourceControlInvocationV1(control,context.invocation);requireIssuedResourceControlRefinementV1(context.control,control);checkResourceLeaseControl(control);requireMaterializedPathV1(context.root);context.check(control);}
/** 📖️ Projects verification operations only, without an image, reservation or mutation capability. */
export interface JavascriptDependencyReadContextV1{readonly root:string;readonly invocation:ScriptInvocation;readonly control:ResourceLeaseControl;check(control:ResourceLeaseControl):void;recheck(control:ResourceLeaseControl):Promise<void>}
/** 📏️ The closed projection limits of the JavaScript install schema, shared by the read context and the storage that projects it. */
export const projectionPolicy=Object.freeze({...installSchema.$defs.ProjectionPolicy.const});
/** 🧾️ Bounds path-only mismatch DATA without changing binding or generation custody. */
export function javascriptDependencyBindingDiagnosticV1(input:Readonly<{sourceDirectory:string;expectedTarget:string;observedTarget:string|null;kind:"symlink"|"directory"|"file"|"other"}>):string{const policy=bindingDiagnosticSchema.$defs.Policy.const,paths=[input.sourceDirectory,input.expectedTarget,input.observedTarget],bounded=paths.map(path=>path===null?null:Array.from(path).slice(0,policy.maximumPathCodePoints).join("")),text=policy.prefix+JSON.stringify({version:1,purpose:"javascript-dependency-binding-mismatch",sourceDirectory:bounded[0],expectedTarget:bounded[1],observedTarget:bounded[2],kind:input.kind,truncated:paths.some((path,index)=>path!==bounded[index])});if(Buffer.byteLength(text)>policy.maximumMessageBytes)throw Error("Bounded JavaScript dependency binding diagnostic required");return text;}
/** 🪪️ Tells whether a fault is the path-only binding mismatch diagnostic of an observed generation: a link that does not name its generation, or a generation holding an entry whose target is gone. Such a binding is stale, never an internal fault: the producer rebinds it. */
export function javascriptDependencyBindingMismatchV1(error:unknown):boolean{return error instanceof Error&&error.message.startsWith(bindingDiagnosticSchema.$defs.Policy.const.prefix);}
/** 🔗️ Reuses exact physical ancestry and link observations without projecting any storage authority. */
export function observeJavascriptDependencyBindingsReadV1(context:JavascriptDependencyReadContextV1,bindings:readonly Readonly<{sourceDirectory:string;targetDirectory:string}>[],control:ResourceLeaseControl):string{
 checkJavascriptDependencyReadContextV1(context,control);const rows:string[]=[];for(const binding of bindings){checkJavascriptDependencyReadContextV1(context,control);const target=requireNativeStoragePathV1(context.root,binding.targetDirectory),relativePath=relative(context.root,target);let directory=context.root;for(const part of relativePath.split(/[\\/]/u)){directory=join(directory,part);const facts=lstatSync(directory);if(!facts.isDirectory()||facts.isSymbolicLink())throw Error("Original physical dependency generation required");rows.push(JSON.stringify([directory,String(facts.dev),String(facts.ino),facts.mode]));}const link=lstatSync(binding.sourceDirectory),observedTarget=link.isSymbolicLink()?realpathSync(binding.sourceDirectory):null;if(observedTarget!==target)throw Error(javascriptDependencyBindingDiagnosticV1({sourceDirectory:binding.sourceDirectory,expectedTarget:target,observedTarget,kind:link.isSymbolicLink()?"symlink":link.isDirectory()?"directory":link.isFile()?"file":"other"}));const dangling=danglingDependencyEntryV1(target);if(dangling!==undefined)throw Error(javascriptDependencyBindingDiagnosticV1({sourceDirectory:join(binding.sourceDirectory,dangling),expectedTarget:join(target,dangling),observedTarget:null,kind:"symlink"}));rows.push(JSON.stringify([binding.sourceDirectory,String(link.dev),String(link.ino),link.mode,target]));}checkJavascriptDependencyReadContextV1(context,control);return JSON.stringify(rows);
}
/** 🧭️ Names the exact required owner while retaining the original physical refusal. */
export function observeJavascriptDependencyOwnerBindingsReadV1(context:JavascriptDependencyReadContextV1,scope:string,generation:string,bindings:readonly Readonly<{sourceDirectory:string;targetDirectory:string}>[],control:ResourceLeaseControl):string{
 try{return observeJavascriptDependencyBindingsReadV1(context,bindings,control);}catch(cause){throw Error("Required dependency owner "+JSON.stringify(scope)+" generation "+generation+" failed physical binding observation: "+String((cause as Error)?.message??cause),{cause});}
}
/** 🧭️ Requires the resolution contract this implementation enforces: hoisted scope-root owner bindings with no ancestor or ambient fallback. */
export function requireJavascriptDependencySourceOwnerHoistedProtocolV1(protocol:Readonly<Record<"sourceResolution"|"unownedFallback"|"ambientFallback",string>>):void{if(protocol.sourceResolution!=="hoisted-scope-root-owner-bindings"||protocol.unownedFallback!=="not-consulted"||protocol.ambientFallback!=="not-consulted")throw Error("Hoisted scope-root owner resolution protocol required");}
/** 🧬 Binds generation-independent runtime resolution semantics without physical provider identity or unrelated memberships. */
export function javascriptDependencySourceOwnerRuntimeV1():string{const protocol=installSchema.$defs.SourceOwnerExecutionProtocol.const;return createHash("sha256").update(JSON.stringify([protocol.profile,protocol.sourceResolution,protocol.unownedFallback,protocol.ambientFallback,installSchema.$defs.ManagerProtocol.const.runtime,process.versions.node,process.platform,process.arch,installSchema.$defs.SourceOwnerExportsProtocol.const,installSchema.$defs.ProducerRecipeProtocol.const])).digest("hex");}
/** 🧷️ Keeps actual ordinary store admission around every shared verification continuation. */
export async function javascriptDependencyReadContextV1(workspace:string,store:RepositoryCacheStoreV1):Promise<JavascriptDependencyReadContextV1>{await requireJavascriptDependencyStorageV1(workspace,store);return javascriptDependencyCheckedReadContextV1(workspace,store);}
/** ☑️ Retains the genuine registered read owner for synchronous physical observations. */
export function javascriptDependencyCheckedReadContextV1(workspace:string,store:RepositoryCacheStoreV1):JavascriptDependencyReadContextV1{const root=resolve(workspace),check=(control:ResourceLeaseControl)=>{requireRepositoryCacheStoreReadCustodyV1(store,root,"dependencies");requireIssuedResourceControlInvocationV1(control,store.invocation);requireIssuedResourceControlRefinementV1(store.control,control);checkResourceLeaseControl(control);};check(store.control);return Object.freeze({root:store.root,invocation:store.invocation,control:store.control,check,recheck:async(control:ResourceLeaseControl)=>{check(control);await store.recheck();check(control);}});}
/** 🎟️ Refuses invented dependency stores before any path binding or installer child. */
export async function requireJavascriptDependencyStorageV1(workspace:string,store:RepositoryCacheStoreV1):Promise<void>{if(store?.invocation===undefined||!sameCallerCheckoutV1(store.invocation.capabilities,workspace))throw refuseCachingV1("invalid","bootstrap.original-javascript-repository-required");requireNativeStorageReservationV1(store.storage,store.control);await store.recheck();if(store.root!==repositoryCacheStorePartitionRootV1(store,workspace,"dependencies"))throw refuseCachingV1("invalid","bootstrap.original-dependencies-partition-required");}

/** 🔗️ The packages of the workspace members a generation was planned for whose provider link (`node_modules/<name>` of the generation root, followed to its target) is absent or dangling: the installer links every member by name, so a generation lacking one never got its cross-tree workspace provider and must be produced again instead of resumed.
 * @see ../🧪️tests/🔗️member-providers */
export function javascriptDependencyMissingMemberProvidersV1(directory:string,files:readonly Readonly<{path:string;bytes:Uint8Array}>[]):readonly string[]{
 const missing:string[]=[];
 for(const file of files){
  const parts=relative(directory,file.path).split(/[\\/]/u);
  if(parts.length!==3||parts[0]!=="w"||!/^[0-9]+$/u.test(parts[1]!)||parts[2]!=="package.json")continue;
  let name:unknown;try{name=JSON.parse(Buffer.from(file.bytes).toString()).name;}catch{continue;}
  if(typeof name!=="string"||!name)continue;
  if(statSync(join(directory,"node_modules",...name.split("/")),{throwIfNoEntry:false})===undefined)missing.push(name);
 }
 return Object.freeze(missing.sort((left,right)=>Buffer.compare(Buffer.from(left),Buffer.from(right))));
}

/** 🔬️ What a generation root holds for a provider name, in words that tell a missing link from a link whose target is gone (a source directory absent on this machine): `absent`, `directory`, `link` or `dangling link to <target>`; bounded, never throws.
 * @see ../🧪️tests/🔗️member-providers */
export function javascriptDependencyProviderStateV1(directory:string,name:string):string{
 const path=join(directory,"node_modules",...name.split("/"));
 try{const facts=lstatSync(path,{throwIfNoEntry:false});if(facts===undefined)return"absent";if(!facts.isSymbolicLink())return facts.isDirectory()?"directory":"file";const target=readlinkSync(path);return statSync(path,{throwIfNoEntry:false})===undefined?"dangling link to "+target.slice(0,200):"link";}catch(error){return"unreadable: "+String((error as NodeJS.ErrnoException)?.code??error).slice(0,40);}
}

/** 🔗️ The members of a generation directory on disk (`w/<n>/package.json`) without a usable provider link in its root `node_modules`: the same judgement as for a plan, read from the produced files so a gate that trusts receipts can also refuse an incomplete generation.
 * @see ../🧪️tests/🔗️member-providers */
export function javascriptDependencyMissingMemberProvidersOfDirectoryV1(directory:string):readonly string[]{
 const files:{path:string;bytes:Buffer}[]=[];
 let slots:string[];try{slots=readdirSync(join(directory,"w"));}catch{return Object.freeze([]);}
 for(const slot of slots){const path=join(directory,"w",slot,"package.json");try{files.push({path,bytes:readFileSync(path)});}catch{}}
 return javascriptDependencyMissingMemberProvidersV1(directory,files);
}
