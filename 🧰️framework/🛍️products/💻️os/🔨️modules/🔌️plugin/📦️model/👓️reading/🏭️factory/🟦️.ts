import {join,resolve} from "node:path";
import {artifactsStorageSchema,readNativeCallerAuthorityV1,sameCallerCheckoutV1,withRepositoryArtifactGroupV1,withRepositoryArtifactGroupTaskV1} from "@semio-tech/repo-lib/artifacts";
import {withRepositoryCacheStoreV1} from "@semio-tech/repo-lib/storage";
import {requireIssuedResourceControlRefinementV1,type ScriptInvocation} from "@semio-tech/process/routing";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {requireRetainedComponentFactoryClaimV1,requireRetainedComponentFactoryClaimRostersV1,requireRetainedComponentFactoryClaimDeclarationV1,type RetainedComponentFactoryClaimV1} from "../../../🏗️build/🧩️driver-stages/📸️plan/🔏️retained/🟦️.ts";
import {verifyRetainedFactoryGroupV1} from "../../../🏗️build/🧩️driver-stages/🟦️.ts";
import {componentStageTargetV1} from "../../../🖨️describe/🧩️component-stage/🟦️.ts";
import {COMPONENT_SOURCES_FILE,parseComponentSourcesV1} from "../../../🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import {CATALOG_DESCRIPTOR_MAX_BYTES} from "../../../📇️registry/✅️catalog-verification/🟦️.ts";
import {readArtifactBytesV1} from "../../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {sourceCutProductsRootV1} from "../../../../🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import {assertComponentCheckoutProvenanceV1} from "../../📸️provenance/🟦️.ts";
import type {componentModelRequestV1} from "../../📋️contract/🟦️.ts";
import {withResolvedComponentModelV1} from "../../🧭️head/🟦️.ts";
import {readRetainedComponentModelV1,type ComponentModelV1} from "../🟦️.ts";
import type {FactoryShardV1} from "../../../📇️registry/🔎️discovery/🧩️factory-shards/🟦️.ts";
import type {ComponentFactoryRosterV1} from "../../../🏗️build/🧩️driver-stages/📸️plan/🟦️.ts";

export type RetainedFactoryModelsViewV1=Readonly<{source:Readonly<{sourceRoot:string;sourceDigest:string}>;roster:ComponentFactoryRosterV1;members:readonly Readonly<{shard:FactoryShardV1;model:ComponentModelV1}>[];control:ResourceLeaseControl;recheck:()=>Promise<void>}>;

const factoryViews=new WeakMap<object,Readonly<{invocation:ScriptInvocation;control:ResourceLeaseControl}>>();
/** 🪪️ Requires the exact live verified factory-model group. */
export function requireRetainedFactoryModelsViewV1(value:unknown,invocation:ScriptInvocation,control:ResourceLeaseControl):RetainedFactoryModelsViewV1{
 if(!value||typeof value!=="object")throw Error("Live retained factory models required");const scope=factoryViews.get(value);if(!scope||scope.invocation!==invocation)throw Error("Live retained factory models required");requireIssuedResourceControlRefinementV1(scope.control,control);return value as RetainedFactoryModelsViewV1;
}

/** 🏭️ Lends all retained release factory models only after same-cut and canonical-group verification. */
export async function withRetainedFactoryModelsV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,claim:RetainedComponentFactoryClaimV1,pluginId:string,body:(view:RetainedFactoryModelsViewV1)=>Promise<T>):Promise<T>{
 const source=requireRetainedComponentFactoryClaimV1(claim,invocation,control),authority=readNativeCallerAuthorityV1(invocation.capabilities);if(!sameCallerCheckoutV1(authority.original,workspace)||!pluginId||typeof body!=="function")throw Error("Exact retained factory model consumer required");
 const groups=requireRetainedComponentFactoryClaimRostersV1(claim,invocation,control,new Set([pluginId]));if(groups.length!==1)throw Error("Exact retained factory roster required");const roster=groups[0]!,root=componentStageTargetV1(source.sourceRoot,join(source.sourceRoot,...roster.owner.manifest.split("/")));if(root.pluginId!==pluginId||root.packageName!==roster.owner.name)throw Error("Exact retained factory catalog root required");
 return withRepositoryCacheStoreV1(workspace,"products",invocation,control,(store,phase)=>{
  const products=sourceCutProductsRootV1(store.root,{version:1,sourceDigest:source.sourceDigest}),requests:ReturnType<typeof componentModelRequestV1>[]=[],starts:(()=>void)[]=[];
  const visit=async(index:number):Promise<T>=>{
   requireRetainedComponentFactoryClaimV1(claim,invocation,phase);
   if(index<roster.shards.length){const shard=roster.shards[index]!,manifest=join(workspace,...shard.manifest.split("/")),target=componentStageTargetV1(source.sourceRoot,join(source.sourceRoot,...shard.manifest.split("/")));if(target.pluginId!==pluginId||target.packageName!==shard.package||target.packageId!==root.packageId)throw Error("Exact retained factory source identity required");requireRetainedComponentFactoryClaimDeclarationV1(claim,invocation,phase,manifest,shard.package);const intent={version:1 as const,mode:"release" as const,pluginId,cratePath:shard.manifest.slice(0,-"/Cargo.toml".length)};return withResolvedComponentModelV1(products,intent,phase.signal,async(request,started)=>{requests.push(request);starts.push(started);try{return await visit(index+1);}finally{requests.pop();starts.pop();}});}
   return withRepositoryArtifactGroupV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:phase,requests,retainFileDigests:true},group=>withRepositoryArtifactGroupTaskV1(group,invocation,async held=>{
    for(const started of starts)started();const members:{shard:FactoryShardV1;model:ComponentModelV1}[]=[],emissions=new Map<string,Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>>();
    for(const [memberIndex,shard] of roster.shards.entries()){const request=requests[memberIndex]!,artifact=held.artifacts.find(row=>row.path===request.path);if(!artifact)throw Error("Complete retained factory model group required");const intent={version:1 as const,mode:"release" as const,pluginId,cratePath:shard.manifest.slice(0,-"/Cargo.toml".length)},model=await readRetainedComponentModelV1(intent,artifact);if(model.receipt.packageId!==root.packageId)throw Error("Exact retained factory model package required");
     const sources=parseComponentSourcesV1(new TextDecoder("utf-8",{fatal:true}).decode(await readArtifactBytesV1(join(model.root,COMPONENT_SOURCES_FILE),artifactsStorageSchema.definitions.Protocol.const.maximumOutputBytes,held.control.signal)));await assertComponentCheckoutProvenanceV1(source.sourceRoot,{sources:sources.rows,sourceTreeDigest:sources.sourceTreeDigest},held.control.signal);
     emissions.set(resolve(workspace,shard.manifest),{jsonBytes:await readArtifactBytesV1(model.descriptor,CATALOG_DESCRIPTOR_MAX_BYTES,held.control.signal),packBytes:await readArtifactBytesV1(model.descriptorPack,CATALOG_DESCRIPTOR_MAX_BYTES,held.control.signal)});members.push(Object.freeze({shard,model}));
    }
    const check=async()=>{requireRetainedComponentFactoryClaimV1(claim,invocation,held.control);await held.recheck();await verifyRetainedFactoryGroupV1(workspace,source.sourceRoot,invocation,held.control,claim,roster,emissions);requireRetainedComponentFactoryClaimV1(claim,invocation,held.control);};await check();const view:RetainedFactoryModelsViewV1=Object.freeze({source,roster,members:Object.freeze(members),control:held.control,recheck:async()=>{requireRetainedFactoryModelsViewV1(view,invocation,held.control);await check();}});factoryViews.set(view,{invocation,control:held.control});try{const result=await body(view);await view.recheck();return result;}finally{factoryViews.delete(view);}
   }));
  };return visit(0);
 });
}
