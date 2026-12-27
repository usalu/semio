import {parseComponentSourcesV1,readComponentSourceVerdictV1} from "../../../../../../🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import {staleComponentPolicyV1} from "../../../../../../🧑‍💻dev/♻️activation/🟦️.ts";
import {withPlaygroundSessionV1} from "../../../../../../🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts";
import {withArtifactDescriptorSlotV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/📥️sources/🟦️.ts";
import nativeSchema from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️json/🟦️.ts";
import { withRepositoryCacheStoreV1, repositoryCachePartitionRootDataV1, type RepositoryCacheStoreV1 } from "../../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { withRepositoryArtifactGroupV1, withRepositoryArtifactGroupTaskV1, withRepositoryArtifactV1, withRepositoryArtifactTaskV1, withArtifactScratchV1, withArtifactDestinationTaskV1, withRepositoryArtifactDestinationV1, stageRepositoryArtifacts, readNativeCallerAuthorityV1,sameCallerCheckoutV1 } from "../../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {createRequestedIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {componentModelGenerationPathV1,readComponentModelIntentV1,type ComponentModelLayoutV1} from "../../../../../../🔌️plugin/📦️packages/🦀️rust/📦️model/📋️contract/🟦️.ts";
import {readRetainedComponentModelV1,type ComponentModelV1} from "../../../../../../🔌️plugin/📦️model/👓️reading/🟦️.ts";
import {assertComponentCheckoutProvenanceV1} from "../../../../../../🔌️plugin/📦️model/📸️provenance/🟦️.ts";
import {HOST_GUEST_CONTRACT_RECORD_FILE,HOST_GUEST_CONTRACT_RECORD_MAX_BYTES,parseHostGuestContractIdentityV1} from "../../../../../../🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts";
import {resolveComponentModelRequestV1,promoteComponentModelGenerationV1,withResolvedModelGenerationV1} from "../../../../../../🔌️plugin/📦️model/🧭️head/🟦️.ts";
import {fileDigest,readArtifactBytesV1,readArtifactPrefixV1,artifactFiles} from "../../../../../../🔌️plugin/📦️packages/🦀️rust/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {COMPONENT_RECEIPT_MAX_BYTES,parseComponentReceiptV1,componentReceiptBindsV1} from "../../../../../../🔌️plugin/📦️packages/🦀️rust/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { CATALOG_DESCRIPTOR_MAX_BYTES } from "../../../../../../🔌️plugin/📇️registry/✅️catalog-verification/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../../../../../../🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { artifactsStorageSchema as publicationSchema } from "../../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import modelSchema from "../../../../../../🔌️plugin/📦️packages/🦀️rust/📦️model/🧬️schema/🔣️json/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {readNativeRuntimeManifestV1,type NativeRuntimeManifestV1} from "./📋️contract/🟦️.ts";
import {join,resolve} from "node:path";
import {createHash} from "node:crypto";
import {machinePathV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {copyFile,mkdir,writeFile,lstat} from "node:fs/promises";
const policy=publicationSchema.definitions.Protocol.const,names=modelSchema.definitions.Protocol.const,protocol=schema.definitions.Protocol.const,roster=Object.freeze(Object.values(names).sort());
export type NativeModuleSource=Readonly<{pluginId:string;cratePath:string;consumes:readonly string[]}>;
export type NativeRuntimeModelV1=Readonly<{intent:ReturnType<typeof readComponentModelIntentV1>;consumes:readonly string[];model:ComponentModelV1}>;
export type NativeRuntimeModelsV1=Readonly<{mode:"prototype"|"release";models:readonly NativeRuntimeModelV1[];store:RepositoryCacheStoreV1;control:ResourceLeaseControl;recheck:()=>Promise<void>}>;
/** 📂️ Computes selected-mode Native product DATA only. */
export function nativeRuntimeDirectory(workspace:string,variant:string,mode:string):string{
 if(!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(variant)||variant.length>64||!(mode==="prototype"||mode==="release"))throw Error("Exact Native variant and mode required");const path=join(repositoryCachePartitionRootDataV1(workspace,"products"),"browser",mode,protocol.namespace,variant);if(join(path,"0".repeat(modelSchema.definitions.Layout.const.generationLength)).length>modelSchema.definitions.Layout.const.maximumPathUnits)throw Error("Finite Native product root required");return path;
}
function nativeRuntimeLayout(workspace:string,variant:string,mode:string):ComponentModelLayoutV1{
 const directory=nativeRuntimeDirectory(workspace,variant,mode);
 return {directory,head:join(directory,protocol.head),owner:"native-runtime:"+variant+":"+mode};
}

function nativeRuntimeGeneration(manifest:NativeRuntimeManifestV1,receipts:readonly ReturnType<typeof parseComponentReceiptV1>[]):string{
 return createHash("sha256").update(JSON.stringify([manifest,receipts])).digest("hex").slice(0,modelSchema.definitions.Layout.const.generationLength);
}
function actual(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl){requireIssuedResourceControlInvocationV1(control,invocation);const authority=readNativeCallerAuthorityV1(invocation.capabilities);if(!sameCallerCheckoutV1(authority.original,workspace))throw Error("Actual Native product workspace required");return authority.original.buildMode;}
async function verifyModel(root:string,pluginId:string,mode:"prototype"|"release",control:ResourceLeaseControl,sourceRoot:string){
 const verdict=readComponentSourceVerdictV1(root,sourceRoot);if(verdict.kind==="stale"&&staleComponentPolicyV1(process.env)==="serve")console.warn("Native model "+pluginId+" serves stale source evidence by SEMIO_DEV_STALE_COMPONENT_POLICY=serve");else if(verdict.kind!=="current")throw Error("Native model source evidence is "+verdict.kind);
 const expectedHeader=Buffer.from(nativeSchema.definitions.Policy.const.componentHeader),header=await readArtifactPrefixV1(join(root,names.component),expectedHeader.length,policy.maximumOutputBytes,control.signal);if(!Buffer.from(header).equals(expectedHeader))throw Error("Actual component-model Wasm required");const json=await readArtifactBytesV1(join(root,names.descriptor),CATALOG_DESCRIPTOR_MAX_BYTES,control.signal),pack=await readArtifactBytesV1(join(root,names.descriptorPack),CATALOG_DESCRIPTOR_MAX_BYTES,control.signal),receipt=parseComponentReceiptV1(new TextDecoder("utf-8",{fatal:true}).decode(await readArtifactBytesV1(join(root,names.receipt),COMPONENT_RECEIPT_MAX_BYTES,control.signal))),pair=verifySemanticDescriptorPairBytesV1(json,pack),wasm=join(root,names.component),digest=await fileDigest(wasm,control.signal),size=(await lstat(wasm)).size;
 if(pair.pluginId!==pluginId||pair.packageId!==receipt.packageId||receipt.profile!==mode||!componentReceiptBindsV1(receipt,{profile:mode,pluginId,packageId:pair.packageId,wasmSha256:digest,semanticDescriptorSha256:pair.semanticSha256})||receipt.wasmBytes!==size)throw Error("Actual model bytes, descriptor and receipt must agree");return {digest,receipt};
}
/// 🔭️ Reads bounded model heads as change hints, without granting model custody.
export async function nativeRuntimeModelHeadsV1(workspace:string,invocation:ScriptInvocation,modules:readonly NativeModuleSource[],control:ResourceLeaseControl):Promise<readonly string[]>{
 const mode=actual(workspace,invocation,control),products=repositoryCachePartitionRootDataV1(workspace,"products");
 if(!modules.length||modules.length>schema.properties.modules.maxItems||new Set(modules.map(row=>row.pluginId)).size!==modules.length)throw Error("Finite distinct Native model set required");
 return Promise.all(modules.map(({pluginId,cratePath})=>resolveComponentModelRequestV1(products,readComponentModelIntentV1({version:1,mode,pluginId,cratePath}),control.signal).then(request=>request.path)));
}

/// 📌️ Retains the exact verified model generation group for a native consumer.
export function withNativeRuntimeModelsV1<T>(workspace:string,invocation:ScriptInvocation,modules:readonly NativeModuleSource[],control:ResourceLeaseControl,body:(scope:NativeRuntimeModelsV1)=>Promise<T>):Promise<T>{
 const sourceRoot=readNativeCallerAuthorityV1(invocation.capabilities).sourceRoot;
 return withNativeModelsV1(workspace,invocation,modules,control,async model=>{
  const verdict=readComponentSourceVerdictV1(model.root,sourceRoot);
  if(verdict.kind==="stale"&&staleComponentPolicyV1(process.env)==="serve")console.warn("Native model "+model.intent.pluginId+" serves stale source evidence by SEMIO_DEV_STALE_COMPONENT_POLICY=serve");
  else if(verdict.kind!=="current")throw Error("Native model source evidence is "+verdict.kind);
 },body);
}

/** 🧬️ Verifies replacement models against the live checkout and the retained running host ABI. */
export function withNativeRuntimeReplacementModelsV1<T>(workspace:string,invocation:ScriptInvocation,modules:readonly NativeModuleSource[],control:ResourceLeaseControl,abiDigest:string,body:(scope:NativeRuntimeModelsV1)=>Promise<T>):Promise<T>{
 if(!/^[a-f0-9]{64}$/u.test(abiDigest))throw Error("Exact running Native host contract required");
 return withNativeModelsV1(workspace,invocation,modules,control,async model=>{
  const contract=await readArtifactBytesV1(join(model.root,HOST_GUEST_CONTRACT_RECORD_FILE),HOST_GUEST_CONTRACT_RECORD_MAX_BYTES,model.control.signal);
  if(parseHostGuestContractIdentityV1(new TextDecoder("utf-8",{fatal:true}).decode(contract))?.digest!==abiDigest)throw Error("Native replacement model requires a different host contract");
  const sourceBytes=await readArtifactBytesV1(join(model.root,names.sources),policy.maximumOutputBytes,model.control.signal);
  const sources=parseComponentSourcesV1(new TextDecoder("utf-8",{fatal:true}).decode(sourceBytes));
  if(sources.sourceTreeDigest!==model.receipt.sourceTreeDigest)throw Error("Native replacement sources must bind the held receipt");
  await assertComponentCheckoutProvenanceV1(workspace,{sources:sources.rows,sourceTreeDigest:sources.sourceTreeDigest},model.control.signal,"live");
 },body);
}

async function withNativeModelsV1<T>(workspace:string,invocation:ScriptInvocation,modules:readonly NativeModuleSource[],control:ResourceLeaseControl,verify:(model:ComponentModelV1)=>Promise<void>,body:(scope:NativeRuntimeModelsV1)=>Promise<T>):Promise<T>{
 const mode=actual(workspace,invocation,control);
 if(!modules.length||modules.length>schema.properties.modules.maxItems||new Set(modules.map(row=>row.pluginId)).size!==modules.length||typeof body!=="function")throw Error("Finite distinct Native model set required");
 const declarations=Object.freeze(modules.map(({pluginId,cratePath,consumes})=>Object.freeze({intent:readComponentModelIntentV1({version:1,mode,pluginId,cratePath}),consumes:Object.freeze([...consumes])})));
 return withRepositoryCacheStoreV1(workspace,"products",invocation,control,async store=>{
  const requests=await Promise.all(declarations.map(({intent})=>resolveComponentModelRequestV1(store.root,intent,control.signal)));
  return withRepositoryArtifactGroupV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:control,requests},group=>withRepositoryArtifactGroupTaskV1(group,invocation,async input=>{
   const models:NativeRuntimeModelV1[]=[];
   for(const [index,{intent,consumes}] of declarations.entries()){
    checkResourceLeaseControl(input.control);const member=input.artifacts.find(row=>row.path===requests[index]!.path);if(!member)throw Error("Exact retained model product required");
    const model=await readRetainedComponentModelV1(intent,member);
    await verify(model);
    models.push(Object.freeze({intent,consumes,model}));
   }
   await input.recheck();
   const value=await body(Object.freeze({mode,models:Object.freeze(models),store,control:input.control,recheck:input.recheck}));
   await input.recheck();return value;
  }));
 });
}

/** 📦️ Copies genuine retained model products into one bounded self-contained Native publication. */
export function publishNativeRuntime(workspace:string,invocation:ScriptInvocation,variant:string,modules:readonly NativeModuleSource[],control:ResourceLeaseControl):Promise<void>{
 const mode=actual(workspace,invocation,control),sourceRoot=readNativeCallerAuthorityV1(invocation.capabilities).sourceRoot,layout=nativeRuntimeLayout(workspace,variant,mode);
 return withNativeRuntimeModelsV1(workspace,invocation,modules,control,scope=>withArtifactScratchV1({workspace,invocation,storage:scope.store.storage,control:scope.store.control,phaseControl:scope.control,request:{version:1,mode,owner:"browser/native/"+variant}},scratch=>withArtifactDestinationTaskV1(scratch,invocation,async sink=>{
  let bytes=0;const entries:NativeRuntimeManifestV1["modules"][number][]=[];
  for(const {intent,consumes,model} of scope.models){checkResourceLeaseControl(sink.control);const directory=join(sink.directory,intent.pluginId);await mkdir(directory);for(const name of roster){const source=join(model.root,name),destination=join(directory,name),extent=(await lstat(source)).size;if(destination.length>policy.maximumPathUnits||extent>policy.maximumOutputBytes-bytes)throw Error("Native runtime exceeds unchanged publisher extent");bytes+=extent;await withArtifactDescriptorSlotV1(()=>withArtifactDescriptorSlotV1(()=>copyFile(source,destination)));}const {digest}=await verifyModel(directory,intent.pluginId,mode,sink.control,sourceRoot);if(digest!==model.receipt.wasmSha256)throw Error("Native runtime copied model differs from its retained generation");entries.push({pluginId:intent.pluginId,wasmSha256:digest,wasmPath:intent.pluginId+"/"+names.component,descriptorPath:intent.pluginId+"/"+names.descriptor,consumes});}
  const manifest=readNativeRuntimeManifestV1({version:1,variant,profile:mode,modules:entries},variant,mode),encoded=JSON.stringify(manifest)+"\n";if(Buffer.byteLength(encoded)>policy.maximumManifestBytes||Buffer.byteLength(encoded)>policy.maximumOutputBytes-bytes)throw Error("Finite Native runtime manifest required");await writeFile(join(sink.directory,protocol.manifest),encoded,{flag:"wx",signal:sink.control.signal});await scope.recheck();
  const generation=nativeRuntimeGeneration(manifest,scope.models.map(({model})=>model.receipt));
  const directory=componentModelGenerationPathV1(layout,generation);
  const modelPolicy=modelSchema.definitions.Layout.const;
  await withRepositoryArtifactDestinationV1({workspace,invocation,storage:scope.store.storage,control:scope.store.control,phaseControl:sink.control,directory},destination=>stageRepositoryArtifacts(destination,layout.owner,artifactFiles(sink.directory),{immutable:true,timeoutMs:modelPolicy.writerTimeoutMilliseconds}));
  await scope.recheck();
  await promoteComponentModelGenerationV1(layout,generation,{leaseDirectory:machinePathV1(workspace,".cache/b/l/m/data"),signal:sink.control.signal,control:sink.control});
 })));
}

/** 🚀️ Publishes the native runtime from the retained playground session and its completed model products. */
export function publishNativePlaygroundRuntimeV1(workspace:string,invocation:ScriptInvocation,variant:string,signal:AbortSignal):Promise<void>{
 return withPlaygroundSessionV1(workspace,invocation,variant,async(session,projection,control)=>{
  const modules=session.plugins.map(plugin=>{
   const entry=projection.entries.find(row=>row.pluginId===plugin.pluginId);
   if(!entry)throw Error("Missing Native component declaration: "+plugin.pluginId);
   return {pluginId:entry.pluginId,cratePath:entry.cratePath,consumes:plugin.consumes};
  });
  await publishNativeRuntime(workspace,invocation,variant,modules,createRequestedIssuedResourceControlV1(control,0,signal));
  console.log(`Published native ${variant} ${readNativeCallerAuthorityV1(invocation.capabilities).original.buildMode}: ${modules.length} completed components`);
 });
}

/** 👓️ Retains the exact Native product, verified manifest and every copied model through actual consumer settlement. */
export function withNativeRuntimeV1<T>(workspace:string,invocation:ScriptInvocation,variant:string,control:ResourceLeaseControl,body:(root:string,manifest:NativeRuntimeManifestV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const mode=actual(workspace,invocation,control),sourceRoot=readNativeCallerAuthorityV1(invocation.capabilities).sourceRoot;
 const layout=nativeRuntimeLayout(workspace,variant,mode);
 return withRepositoryCacheStoreV1(workspace,"products",invocation,control,store=>withResolvedModelGenerationV1(layout,control.signal,(generation,started)=>{
  const path=componentModelGenerationPathV1(layout,generation);
  return withRepositoryArtifactV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:control,request:{version:1,path,owner:layout.owner,maximumBytes:policy.maximumOutputBytes,maximumFiles:policy.maximumFiles}},reader=>withRepositoryArtifactTaskV1(reader,invocation,async artifact=>{
   const manifest=readNativeRuntimeManifestV1(JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(await readArtifactBytesV1(join(path,protocol.manifest),policy.maximumManifestBytes,artifact.control.signal))),variant,mode);
   const expected=[protocol.manifest,...manifest.modules.flatMap(row=>roster.map(name=>row.pluginId+"/"+name))].sort();
   if(JSON.stringify([...artifact.files].sort())!==JSON.stringify(expected))throw Error("Exact self-contained Native runtime roster required");
   const receipts:ReturnType<typeof parseComponentReceiptV1>[]=[];
   for(const row of manifest.modules){
    const {digest,receipt}=await verifyModel(join(path,row.pluginId),row.pluginId,mode,artifact.control,sourceRoot);
    if(digest!==row.wasmSha256)throw Error("Native runtime digest changed");
    receipts.push(receipt);
   }
   if(nativeRuntimeGeneration(manifest,receipts)!==generation)throw Error("Exact Native runtime generation required");
   await artifact.recheck();
   started();
   return body(path,manifest,artifact.control);
  }));
 }));
}
