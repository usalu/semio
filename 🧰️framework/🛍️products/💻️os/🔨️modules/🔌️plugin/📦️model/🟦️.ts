import type {CompilerRoomBuildV1} from "../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/⏳️room/🟦️.ts";
import type {ArtifactPublicationOptions} from "../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import type {DescriptorEmitterPinV1} from "../🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import {HOST_GUEST_CONTRACT_RECORD_FILE,encodeHostGuestContractIdentityV1,hostGuestContractIdentityV1} from "../🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts";
import {COMPONENT_SOURCES_FILE,componentSourcesV1,encodeComponentSourcesV1} from "../🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import {requireComponentSourceV1,requireComponentSourceDeclarationV1,type ComponentSourceAuthorityV1} from "../🏗️build/🧩️driver-stages/📸️plan/🧭️authority/🟦️.ts";
import {requirePreparedVariantPluginsV1} from "../🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts";
import {sourceCutProductsRootV1} from "../../🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import {assertComponentCheckoutProvenanceV1} from "./📸️provenance/🟦️.ts";
import {requireRepositoryRustToolchainV1,type RepositoryRustToolchainV1} from "../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/📥️installation/🟦️.ts";
import {captureOwnedCommandV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {readScriptProcessJsonV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/📥️invocation/🏃️process/📥️json/🟦️.ts";
import { readingGroupSchema as groupSchema } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {withArtifactDescriptorSlotV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/📥️sources/🟦️.ts";
import {withArtifactDescriptorV1,artifactReadFlagsV1} from "../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import { withRepositoryCacheStoreV1, requireCompilerWriterCustodyV1, withCompilerWorkspaceSharedWriteV1, withCompilerWorkspaceStageWriteV1 } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { withArtifactScratchV1, withArtifactDestinationTaskV1, withRepositoryArtifactDestinationV1, stageRepositoryArtifacts, readNativeCallerAuthorityV1,sameCallerCheckoutV1 } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {readNativeStorageReservationPolicyV1,requireNativeStorageReservationV1,type NativeStorageReservationV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {withIssuedResourceOperationV1,requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,type ScriptInvocation} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {buildModePolicy} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import type {LinkedComponentV1} from "@semio-tech/process/native-release";
import type {DescriptorEmitterV1} from "../🖨️describe/🛠️emitter/🟦️.ts";
import {descriptorEmitterBindingPolicyV1,readDescriptorEmitterBindingV1} from "../🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import type {SemanticDescriptorEmissionV1} from "../🖨️describe/🛂️descriptor-emission/🟦️.ts";
import { CATALOG_DESCRIPTOR_MAX_BYTES } from "../📇️registry/✅️catalog-verification/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { actorPreparationPolicyV1, actorPreparationReceiptV1, assertActorPreparationBindingV1 } from "./🌱️actor-preparation/🟦️.ts";
import { encodeComponentReceiptV1, componentReceiptBindsV1, COMPONENT_PROFILE_POLICIES } from "../🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { type ComponentReceiptV1 } from "@semio-tech/framework/component-receipt";
import { artifactsStorageSchema as publicationSchema } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { artifactsReadingSchema as inspectionSchema } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {readComponentModelIntentV1,componentModelLayoutV1,componentModelGenerationV1,componentModelGenerationPathV1,componentModelRequestV1,type ComponentModelIntentV1} from "./📋️contract/🟦️.ts";
import {promoteComponentModelGenerationV1} from "./🧭️head/🟦️.ts";
import {recordStoreContentV1} from "../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs";
import {artifactReceiptLocationV1} from "../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧾️receipt-path/🟦️.ts";
import type {captureComponentProductLeaseTaskV1} from "./🔒️lease-task/🟦️.ts";
import {dirname,join,resolve} from "node:path";
import {lstat,open,writeFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {componentStageTargetV1,describeComponentStageV1} from "../🖨️describe/🧩️component-stage/🟦️.ts";
import {COMPONENT_RECEIPT_SCHEMA_ID,COMPONENT_TARGET,rustToolchainIdentityFromVersionV1,componentProfileV1} from "../🖨️describe/🏷️component-receipt/🟦️.ts";
import type {NativeBuildStageContextV1,ComponentProvenanceV1} from "@semio-tech/process/native-release";
import nativeSchema from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️json/🟦️.ts";
export interface ComponentModelDeclarationV1{readonly manifest:string;readonly intent:ComponentModelIntentV1;readonly packageId:string;readonly packageName:string}
export interface ComponentModelPublicationOptionsV1 extends ComponentSourceAuthorityV1{readonly room?:CompilerRoomBuildV1;readonly workspace:string;readonly sourceRoot?:string;readonly invocation:ScriptInvocation;readonly storage:NativeStorageReservationV1;readonly storageControl:ResourceLeaseControl;readonly control:ResourceLeaseControl;readonly toolchain:RepositoryRustToolchainV1;readonly declarations:readonly ComponentModelDeclarationV1[];readonly withProductLeaseTask:ReturnType<typeof captureComponentProductLeaseTaskV1>;readonly onModelPublished?:ArtifactPublicationOptions["onPublished"]}
declare const modelBrand:unique symbol;
export type ComponentModelPublicationV1=Readonly<{readonly[modelBrand]:true}>;
type Scope={options:ComponentModelPublicationOptionsV1;leaseDirectory:string;allowed:ReadonlyMap<string,ComponentModelDeclarationV1>;live:boolean;accepting:boolean;pending:Set<Promise<unknown>>;failures:unknown[];seen:Set<string>;describing:Set<string>;records:Map<string,{component:LinkedComponentV1;emission:SemanticDescriptorEmissionV1}>;retainedBytes:number;toolchainIdentity?:Promise<string>};
const scopes=new WeakMap<ComponentModelPublicationV1,Scope>(),policy=publicationSchema.definitions.Protocol.const,protocol=schema.definitions.Protocol.const,layoutPolicy=schema.definitions.Layout.const;
function live(token:ComponentModelPublicationV1,operation?:ResourceLeaseControl):Scope{const scope=scopes.get(token);if(!scope?.live||!scope.accepting)throw Error("Live original component model publication required");requireIssuedResourceControlInvocationV1(scope.options.control,scope.options.invocation);requireNativeStorageReservationV1(scope.options.storage,scope.options.control);const writer=operation??scope.options.control;requireComponentSourceV1(scope.options,scope.options.invocation,writer);requireIssuedResourceControlRefinementV1(scope.options.control,writer);requireCompilerWriterCustodyV1(scope.options.storage.backing.root,writer);return scope;}

/** 🧷️ Captures genuine compiler writer custody, closes births and drains every accepted model before its roots leave. */
export function withComponentModelPublicationV1<T>(options:ComponentModelPublicationOptionsV1,body:(publisher:ComponentModelPublicationV1)=>Promise<T>):Promise<T>{
 const authority=readNativeCallerAuthorityV1(options.invocation.capabilities);requireIssuedResourceControlInvocationV1(options.control,options.invocation);requireNativeStorageReservationV1(options.storage,options.control);requireComponentSourceV1(options,options.invocation,options.control);
 if(!sameCallerCheckoutV1(authority.original,options.workspace)||options.storage.allocation.kind!=="compiler-workspace"||typeof options.withProductLeaseTask!=="function"||typeof body!=="function"||!options.declarations.length||options.declarations.length>groupSchema.definitions.Protocol.const.maximumArtifacts)throw Error("Finite actual compiler model declarations required");
 const captured=readScriptProcessJsonV1({declarations:options.declarations}),declarations=captured.declarations as unknown as readonly ComponentModelDeclarationV1[];if(Buffer.byteLength(JSON.stringify(captured))>authority.transport.maximumBytes)throw Error("Actual Original declaration transport exceeded");const allowed=new Map<string,ComponentModelDeclarationV1>();for(const row of declarations){const intent=readComponentModelIntentV1(row.intent);if(intent.mode!==authority.original.buildMode||row.manifest!==join(options.workspace,intent.cratePath,"Cargo.toml")||allowed.has(row.manifest)||!row.packageId||row.packageId.length>4096||!row.packageName||row.packageName.length>256)throw Error("Exact declared compiler component required");requireComponentSourceDeclarationV1(options,options.invocation,options.control,row.manifest,row.packageName);allowed.set(row.manifest,Object.freeze({...row,intent}));}options=Object.freeze({...options,declarations:Object.freeze([...allowed.values()])});
 const {leaseDirectory}=readNativeStorageReservationPolicyV1(options.storage,options.storageControl);
 return withCompilerWorkspaceSharedWriteV1(options.storage,leaseDirectory,options.control,async()=>{
  await requireRepositoryRustToolchainV1(options.toolchain);requireCompilerWriterCustodyV1(options.storage.backing.root,options.control);const token=Object.freeze({})as ComponentModelPublicationV1,scope:Scope={options,leaseDirectory,allowed,live:true,accepting:true,pending:new Set(),failures:[],seen:new Set(),describing:new Set(),records:new Map(),retainedBytes:0};scopes.set(token,scope);let value:T|undefined,failed=false,primary:unknown;
  try{try{value=await body(token);}catch(error){failed=true;primary=error;}scope.accepting=false;while(scope.pending.size)await Promise.allSettled([...scope.pending]);if(failed)throw primary;if(scope.failures.length)throw scope.failures[0];await options.storage.recheck();checkResourceLeaseControl(options.control);return value as T;}finally{scope.accepting=false;scope.live=false;}
 },"compiler",options.room?{repeats:options.room}:{});
}

async function copyModelBody(source:string,destination:string,maximum:number,expected:ComponentReceiptV1,control:ResourceLeaseControl):Promise<void>{
 const before=await lstat(source,{bigint:true});if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size!==BigInt(expected.wasmBytes)||before.size>BigInt(maximum))throw Error("Finite actual linked component extent required");const keys=["dev","ino","size","mode","mtimeNs","ctimeNs"]as const,same=(facts:typeof before)=>keys.every(key=>facts[key]===before[key]);
 return withArtifactDescriptorV1(()=>open(source,artifactReadFlagsV1()),input=>withArtifactDescriptorSlotV1(async()=>{if(!same(await input.stat({bigint:true})))throw Error("Linked component descriptor changed");return withArtifactDescriptorV1(()=>open(destination,"wx",0o644),async output=>{const buffer=Buffer.alloc(inspectionSchema.definitions.Protocol.const.chunkBytes),hash=createHash("sha256");const header=Buffer.alloc(nativeSchema.definitions.Policy.const.componentHeader.length);let offset=0;
  while(offset<expected.wasmBytes){checkResourceLeaseControl(control);const row=await input.read(buffer,0,Math.min(buffer.length,expected.wasmBytes-offset),offset);if(!row.bytesRead)throw Error("Linked component shrank");if(offset<header.length)buffer.copy(header,offset,0,Math.min(row.bytesRead,header.length-offset));hash.update(buffer.subarray(0,row.bytesRead));let written=0;while(written<row.bytesRead){const next=await output.write(buffer,written,row.bytesRead-written,offset+written);if(!next.bytesWritten)throw Error("Model scratch write made no progress");written+=next.bytesWritten;}offset+=row.bytesRead;
  }
  if(!header.equals(Buffer.from(nativeSchema.definitions.Policy.const.componentHeader))||(await input.read(Buffer.alloc(1),0,1,offset)).bytesRead||!same(await input.stat({bigint:true}))||!same(await lstat(source,{bigint:true}))||hash.digest("hex")!==expected.wasmSha256)throw Error("Exact linked component content binding required");
 });}));
}

function copyModel(source:string,destination:string,maximum:number,expected:ComponentReceiptV1,control:ResourceLeaseControl):Promise<void>{return withArtifactDescriptorSlotV1(()=>copyModelBody(source,destination,maximum,expected,control));}

/** 🛂️ Emits from the actual Rust image and retains its bounded immutable pair privately through model publication. */
export function describeComponentModelV1(token:ComponentModelPublicationV1,component:LinkedComponentV1,context:NativeBuildStageContextV1,emitter:DescriptorEmitterV1):Promise<SemanticDescriptorEmissionV1>{
 const scope=live(token,context.control),{options}=scope;if(scope.describing.has(component.package.manifest)||scope.describing.size>=scope.allowed.size)throw Error("Exact once-only model describe required");scope.describing.add(component.package.manifest);
 const task=withIssuedResourceOperationV1(context.control,async()=>{
  const declared=scope.allowed.get(component.package.manifest);if(!declared||component.package.name!==declared.packageName||component.pass.profile!==buildModePolicy(declared.intent.mode).cargoProfile)throw Error("Exact declared linked model required");await options.storage.recheck();const cut=requireComponentSourceV1(options,options.invocation,context.control),source=requireNativeStoragePathV1(options.storage.backing.root,component.wasm),replaced=options.preparedCut?requirePreparedVariantPluginsV1(options.preparedCut,options.invocation,context.control):[],target=componentStageTargetV1(cut?.sourceRoot??options.workspace,cut?join(cut.sourceRoot,declared.intent.cratePath,"Cargo.toml"):declared.manifest,replaced.find(plugin=>plugin.alternatePackage===component.package.name)),directory=dirname(source),deliverable=Object.freeze({profile:componentProfileV1(component.pass.profile),directory,wasm:source,receipt:join(directory,protocol.receipt)});
  if(cut&&(target.pluginId!==declared.intent.pluginId||target.packageName!==declared.packageName||target.packageId!==declared.packageId))throw Error("Prepared component descriptor target mismatch");
  const actual = await describeComponentStageV1(options.workspace, options.storage.backing.root, target, deliverable, context.cache, {invocation: options.invocation, compiler: context.control, environment: context.environment, emitter, cancelled: () => context.signal.aborted, prepareActor: true});
  if (actual.jsonBytes.byteLength > CATALOG_DESCRIPTOR_MAX_BYTES || actual.packBytes.byteLength > CATALOG_DESCRIPTOR_MAX_BYTES) throw Error("Finite actual descriptor pair required");
  const {actorImage, ...semantic} = actual;
  const retained = actual.jsonBytes.byteLength + actual.packBytes.byteLength + (actorImage?.byteLength ?? 0);
  if (retained > policy.maximumOutputBytes - scope.retainedBytes) throw Error("Finite aggregate model retention exceeded");
  scope.retainedBytes += retained;
  const emission = Object.freeze({...semantic, jsonBytes: new Uint8Array(actual.jsonBytes), packBytes: new Uint8Array(actual.packBytes)});
  verifySemanticDescriptorPairBytesV1(emission.jsonBytes, emission.packBytes);
  scope.records.set(declared.manifest, {component, emission: Object.freeze({...emission, ...(actorImage ? {actorImage} : {})})});
  await options.storage.recheck();
  return Object.freeze({...emission, jsonBytes: new Uint8Array(emission.jsonBytes), packBytes: new Uint8Array(emission.packBytes)});
 });scope.pending.add(task);void task.then(()=>scope.pending.delete(task),error=>{scope.failures.push(error);scope.pending.delete(task);});return task;
}

/** 📦️ Creates and publishes a receipt from privately retained actual emission, provenance and the still-held Rust image. */
export type PublishedComponentModelV1=Readonly<{receipt:ComponentReceiptV1;generation:string;emitterPin:DescriptorEmitterPinV1|undefined;request:ReturnType<typeof componentModelRequestV1>}>;
const publishedModels=new WeakMap<PublishedComponentModelV1,ComponentModelPublicationV1>();
/** 🛂️ Requires the actual model result while its Original publication scope remains live. */
export function requirePublishedComponentModelV1(value:PublishedComponentModelV1,control:ResourceLeaseControl):PublishedComponentModelV1{
 const token=publishedModels.get(value);if(!token)throw Error("Actual published component model required");live(token,control);return value;
}
/** 🪪️ Publishes the model and returns the generation and emitter identity actually produced. */
export function publishComponentModelEvidenceV1(token:ComponentModelPublicationV1,component:LinkedComponentV1,provenance:ComponentProvenanceV1):Promise<PublishedComponentModelV1>{
 const scope=live(token);if(scope.seen.has(component.package.manifest)||scope.seen.size>=scope.allowed.size)throw Error("Declared model publication capacity exhausted");scope.seen.add(component.package.manifest);const {options}=scope;
 const task=withIssuedResourceOperationV1(options.control,async()=>{
  const declared=scope.allowed.get(component.package.manifest),record=scope.records.get(component.package.manifest);if(!declared||!record||record.component!==component)throw Error("Actual privately retained model emission required");const cut=requireComponentSourceV1(options,options.invocation,options.control);if(cut){requireComponentSourceDeclarationV1(options,options.invocation,options.control,declared.manifest,declared.packageName);await assertComponentCheckoutProvenanceV1(cut.sourceRoot,provenance,options.control.signal);}await options.storage.recheck();requireCompilerWriterCustodyV1(options.storage.backing.root,options.control);const source=requireNativeStoragePathV1(options.storage.backing.root,component.wasm),{emission}=record,json=emission.jsonBytes,pack=emission.packBytes,pair=verifySemanticDescriptorPairBytesV1(json,pack),facts=await lstat(source);
  const receipt:ComponentReceiptV1=Object.freeze({schema:COMPONENT_RECEIPT_SCHEMA_ID,pluginId:declared.intent.pluginId,packageId:declared.packageId,profile:componentProfileV1(component.pass.profile),target:COMPONENT_TARGET,wasmSha256:emission.componentSha256,wasmBytes:facts.size,semanticDescriptorSha256:pair.semanticSha256,toolchain:await(scope.toolchainIdentity??=(async()=>{await requireRepositoryRustToolchainV1(options.toolchain);const authority=readNativeCallerAuthorityV1(options.invocation.capabilities),version=await captureOwnedCommandV1(options.toolchain.rustc,["-vV"],options.workspace,{control:options.control,env:options.toolchain.environment,output:authority.transport});await options.toolchain.recheck();return rustToolchainIdentityFromVersionV1(version);})()),sourceTreeDigest:provenance.sourceTreeDigest,provenanceSha256:provenance.root}),receiptBytes=new TextEncoder().encode(encodeComponentReceiptV1(receipt));
  if(!componentReceiptBindsV1(receipt,{profile:declared.intent.mode,pluginId:declared.intent.pluginId,packageId:declared.packageId,wasmSha256:emission.componentSha256,semanticDescriptorSha256:pair.semanticSha256})||pair.pluginId!==receipt.pluginId||pair.packageId!==receipt.packageId)throw Error("Actual linked model receipt and descriptor tuple required");
  const sources=componentSourcesV1(provenance.sources);if(sources.sourceTreeDigest!==receipt.sourceTreeDigest)throw Error("Component model source evidence must bind its receipt");
  const sourceBytes=new TextEncoder().encode(encodeComponentSourcesV1(sources)),contractBytes=new TextEncoder().encode(encodeHostGuestContractIdentityV1(await hostGuestContractIdentityV1(options.sourceRoot??readNativeCallerAuthorityV1(options.invocation.capabilities).sourceRoot,options.control.signal)));
  const modelFiles: [string, Uint8Array][] = [[protocol.descriptor, json], [protocol.descriptorPack, pack], [protocol.receipt, receiptBytes], [COMPONENT_SOURCES_FILE,sourceBytes],[HOST_GUEST_CONTRACT_RECORD_FILE,contractBytes]];
  let bindingBytes:Uint8Array|undefined,actorImageSha256:string|undefined,actualEmitterPin:DescriptorEmitterPinV1|undefined;
  if(emission.emitterPin){
   const actual={mode:receipt.profile,componentSha256:receipt.wasmSha256,semanticSha256:receipt.semanticDescriptorSha256};
   const binding=readDescriptorEmitterBindingV1({version:1,componentSha256:actual.componentSha256,semanticSha256:actual.semanticSha256,emitter:emission.emitterPin},actual);
   const bytes=new TextEncoder().encode(JSON.stringify(binding)+"\n");
   if(bytes.length>descriptorEmitterBindingPolicyV1.maximumBytes)throw Error("Bounded descriptor emitter binding required");
   modelFiles.push([descriptorEmitterBindingPolicyV1.name,bytes]);bindingBytes=bytes;actualEmitterPin=binding.emitter;
  }
  if (emission.actorImage) {
    const image = emission.actorImage;
    assertActorPreparationBindingV1(image, receipt.wasmSha256);
    const imageSha256 = createHash("sha256").update(image).digest("hex");actorImageSha256=imageSha256;
    const actor = actorPreparationReceiptV1({version: 1, componentSha256: receipt.wasmSha256, imageSha256, imageBytes: image.length}, receipt.wasmSha256, imageSha256, image.length);
    modelFiles.push([actorPreparationPolicyV1.image, image], [actorPreparationPolicyV1.receipt, new TextEncoder().encode(JSON.stringify(actor) + "\n")]);
  }
  const sidecarBytes = modelFiles.reduce((bytes, [, file]) => bytes + file.length, 0);
  const maximum = Math.min(COMPONENT_PROFILE_POLICIES[receipt.profile].maximumBytes, policy.maximumOutputBytes - sidecarBytes);
  if (maximum < receipt.wasmBytes) throw Error("Model product exceeds publisher grant");
  let publishedGeneration:string|undefined,publishedRequest:ReturnType<typeof componentModelRequestV1>|undefined;
  await options.withProductLeaseTask(()=>withRepositoryCacheStoreV1(options.workspace,"products",options.invocation,options.control,(store,storePhase)=>withArtifactScratchV1({workspace:options.workspace,invocation:options.invocation,storage:store.storage,control:store.control,phaseControl:storePhase,request:{version:1,mode:declared.intent.mode,owner:"browser/model/"+declared.intent.pluginId}},scratch=>withArtifactDestinationTaskV1(scratch,options.invocation,async sink=>{
   const wasm=join(sink.directory,protocol.component);
   await withCompilerWorkspaceStageWriteV1(options.storage,scope.leaseDirectory,sink.control,writer=>copyModel(source,wasm,maximum,receipt,writer));
   const files=new Map([[protocol.component,wasm]]);
   for(const[name,bytes]of modelFiles){
    const path=join(sink.directory,name);
    await withArtifactDescriptorSlotV1(()=>writeFile(path,bytes,{flag:"wx",signal:sink.control.signal}));
    files.set(name,path);
   }
   const cut=requireComponentSourceV1(options,options.invocation,sink.control),products=cut?sourceCutProductsRootV1(store.root,{version:1,sourceDigest:cut.sourceDigest}):store.root;
   const layout=componentModelLayoutV1(products,declared.intent),generation=componentModelGenerationV1({receipt:receiptBytes,sources:sourceBytes,contract:contractBytes,...bindingBytes?{binding:bindingBytes}:{},...actorImageSha256?{actorImageSha256}:{}});
   await withRepositoryArtifactDestinationV1({workspace:options.workspace,invocation:options.invocation,storage:store.storage,control:store.control,phaseControl:sink.control,directory:componentModelGenerationPathV1(layout,generation)},destination=>stageRepositoryArtifacts(destination,layout.owner,files,{immutable:true,timeoutMs:layoutPolicy.writerTimeoutMilliseconds,...options.onModelPublished?{onPublished:options.onModelPublished}:{}}));
   requireComponentSourceV1(options,options.invocation,sink.control);
   await promoteComponentModelGenerationV1(layout,generation,{leaseDirectory:scope.leaseDirectory,signal:sink.control.signal,control:sink.control});
   publishedGeneration=generation;publishedRequest=componentModelRequestV1(products,declared.intent,generation);
   const publication=artifactReceiptLocationV1(options.invocation.capabilities,options.workspace,layout.head,"products");
   await recordStoreContentV1({workspaceRoot:publication.workspace,paths:[publication.path]});
   await options.storage.recheck();
  }))));
  scope.retainedBytes-=json.length+pack.length+(emission.actorImage?.length??0);
  scope.records.delete(declared.manifest);
  if(publishedGeneration===undefined||publishedRequest===undefined)throw Error("Published component model generation required");
  const result=Object.freeze({receipt,generation:publishedGeneration,emitterPin:actualEmitterPin,request:publishedRequest});publishedModels.set(result,token);return result;
 });scope.pending.add(task);void task.then(()=>scope.pending.delete(task),error=>{scope.failures.push(error);scope.pending.delete(task);});return task;
}

/** 📦️ Publishes the model and returns its component receipt. */
export function publishComponentModelV1(token:ComponentModelPublicationV1,component:LinkedComponentV1,provenance:ComponentProvenanceV1):Promise<ComponentReceiptV1>{
 return publishComponentModelEvidenceV1(token,component,provenance).then(result=>result.receipt);
}
