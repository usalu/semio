import {isDeepStrictEqual} from "node:util";
import {join,posix} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireComponentSourceV1,requireComponentSourceDeclarationV1} from "../../🏗️build/🧩️driver-stages/📸️plan/🧭️authority/🟦️.ts";
import type {RetainedComponentClaimV1} from "../../🏗️build/🧩️driver-stages/📸️plan/🔏️retained/🟦️.ts";
import {requirePreparedComponentFactoryRostersV1,type PreparedComponentCutV1} from "../../🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts";
import {withComponentModelV1,readRetainedComponentModelV1} from "../../📦️model/👓️reading/🟦️.ts";
import {withResolvedComponentModelV1} from "../../📦️model/🧭️head/🟦️.ts";
import {withRepositoryCacheStoreV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {withRepositoryArtifactV1,withRepositoryArtifactTaskV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/🟦️.ts";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {sourceCutProductsRootV1} from "../../../🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
import {componentStageTargetV1} from "../🧩️component-stage/🟦️.ts";
import {CATALOG_DESCRIPTOR_MAX_BYTES} from "../../📇️registry/✅️catalog-verification/🟦️.ts";
import {readArtifactBytesV1} from "../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

import {combineComponentDescriptorPairsV1,type DescriptorMergeRosterV1} from "./🧩️core/🟦️.ts";
export {combineComponentDescriptorPairsV1,type DescriptorMergeRosterV1} from "./🧩️core/🟦️.ts";

/** 🧩️ Combines exact live component model emissions under the same retained source claim. */
export async function combineRetainedDescriptorV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,claim:RetainedComponentClaimV1,value:unknown):Promise<Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>>{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed exact descriptor roster required");const roster=value as DescriptorMergeRosterV1,source={retainedClaim:claim},cut=requireComponentSourceV1(source,invocation,control);if(!cut)throw Error("Retained component source required");
 const pairs:{jsonBytes:Uint8Array;packBytes:Uint8Array}[]=[];
 const visit=async(index:number):Promise<Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>>=>{
  if(index===roster.shards.length)return combineComponentDescriptorPairsV1(roster,pairs);
  const row=roster.shards[index]!,manifest=row.manifest;if(!manifest.endsWith("/Cargo.toml")||manifest.startsWith("/")||manifest.split("/").some(part=>!part||part==="."||part==="..")||/[\\:\u0000-\u001f\u007f]/u.test(manifest))throw Error("Canonical shard manifest required");
  const target=componentStageTargetV1(cut.sourceRoot,join(cut.sourceRoot,manifest));if(target.packageName!==row.package||target.pluginId!==roster.pluginId||target.packageId!==roster.packageId)throw Error("Exact held shard source identity required");requireComponentSourceDeclarationV1(source,invocation,control,join(workspace,manifest),row.package);
  const intent={version:1,mode:roster.mode,pluginId:roster.pluginId,cratePath:posix.dirname(manifest)};
  return withComponentModelV1(workspace,invocation,intent,control,async model=>{const json=await readArtifactBytesV1(model.descriptor,CATALOG_DESCRIPTOR_MAX_BYTES,model.control.signal),pack=await readArtifactBytesV1(model.descriptorPack,CATALOG_DESCRIPTOR_MAX_BYTES,model.control.signal);pairs.push({jsonBytes:json,packBytes:pack});await model.recheck();const result=await visit(index+1);await model.recheck();return result;},claim);
 };
 return visit(0);
}

/** 📸️ Combines models while retaining their exact prepared-cut source and artifact readers. */
export async function combinePreparedDescriptorV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,preparedCut:PreparedComponentCutV1,value:unknown):Promise<Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>>{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed exact descriptor roster required");requireIssuedResourceControlInvocationV1(control,invocation);const roster=value as DescriptorMergeRosterV1,authority=readNativeCallerAuthorityV1(invocation.capabilities);if(!sameCallerCheckoutV1(authority.original,workspace)||authority.original.buildMode!==roster.mode)throw Error("Exact prepared descriptor caller required");const source={preparedCut},cut=requireComponentSourceV1(source,invocation,control);if(!cut)throw Error("Prepared component source required");const groups=await requirePreparedComponentFactoryRostersV1(preparedCut,invocation,control,new Set([roster.pluginId])),group=groups.find(row=>row.plugin===roster.pluginId);if(!group||!isDeepStrictEqual(group.shards,roster.shards))throw Error("Exact prepared factory roster required");const pairs:{jsonBytes:Uint8Array;packBytes:Uint8Array}[]=[];
 return withRepositoryCacheStoreV1(workspace,"products",invocation,control,(store,phase)=>{
  const products=sourceCutProductsRootV1(store.root,{version:1,sourceDigest:cut.sourceDigest});
  const visit=async(index:number):Promise<Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>>=>{
   requireComponentSourceV1(source,invocation,phase);if(index===roster.shards.length)return combineComponentDescriptorPairsV1(roster,pairs);
   const row=roster.shards[index]!,manifest=row.manifest;if(!manifest.endsWith("/Cargo.toml")||manifest.startsWith("/")||manifest.split("/").some(part=>!part||part==="."||part==="..")||/[\\:\u0000-\u001f\u007f]/u.test(manifest))throw Error("Canonical shard manifest required");
   const target=componentStageTargetV1(cut.sourceRoot,join(cut.sourceRoot,manifest));if(target.packageName!==row.package||target.pluginId!==roster.pluginId||target.packageId!==roster.packageId)throw Error("Exact prepared shard source identity required");requireComponentSourceDeclarationV1(source,invocation,phase,join(workspace,manifest),row.package);
   const intent={version:1 as const,mode:roster.mode,pluginId:roster.pluginId,cratePath:posix.dirname(manifest)};
   return withResolvedComponentModelV1(products,intent,phase.signal,(request,started)=>withRepositoryArtifactV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:phase,request},reader=>withRepositoryArtifactTaskV1(reader,invocation,async artifact=>{requireComponentSourceV1(source,invocation,artifact.control);const model=await readRetainedComponentModelV1(intent,artifact);if(model.receipt.packageId!==target.packageId)throw Error("Exact prepared model package required");started();pairs.push({jsonBytes:await readArtifactBytesV1(model.descriptor,CATALOG_DESCRIPTOR_MAX_BYTES,artifact.control.signal),packBytes:await readArtifactBytesV1(model.descriptorPack,CATALOG_DESCRIPTOR_MAX_BYTES,artifact.control.signal)});await model.recheck();const result=await visit(index+1);await model.recheck();requireComponentSourceV1(source,invocation,artifact.control);return result;})));
  };return visit(0);
 });
}
