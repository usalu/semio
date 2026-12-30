import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "@semio-tech/repo-lib/artifacts";
import {existsSync} from "node:fs";
import {join} from "node:path";
import type {ScriptInvocation} from "@semio-tech/process/routing";
import type {ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {FONT_ASSET} from "../../../../../../🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔤️fonts/🟦️.ts";
import {requireOwnedPlaygroundSourceCutRequestV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import {withPreparedInfiniteFontArtifactV1} from "../../../♾️infinite/🔤️fonts/📸️prepared/🟦️.ts";
import {requirePreparedComponentCutV1,requirePreparedComponentFactoryRostersV1,requirePreparedVariantPluginsV1,type PreparedComponentCutV1} from "../../../🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts";
import {stagePreparedCutPlaygroundSessionV1} from "../../../🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts";
import {artifactFiles} from "../../../🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {MODULE_SHARD_DIRECTORY} from "../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import {PREVIEW2_VENDOR_RELATIVE} from "../../../🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import {activationFilesDigest,collectActivationArtifactsV1} from "../🔖️identity/🟦️.ts";
import {stagedComponentFacts} from "../🔍️freshness/🟦️.ts";
import {preparedActivationCompleteV1,preparedSourceOwnerRootV1} from "./📋️held-policy.ts";
import {publishActivatedExtension,publishPreparedActivatedExtensionV1} from "../📥️installation/🟦️.ts";
import {withPreparedBrowserCompletionsV1,type PreparedBrowserCompletionGroupV1} from "../../../🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/👓️reading/🟦️.ts";
import {ACTIVATION_RECEIPT_FILE,activationSourceFreshnessDirectory,builtPluginModulesRootIn,developmentRuntimeRoot,healthyPreparedComponents,nextActivationReceipt,preparedComponentVerdict,publishActivationReceipt,readActivationReceipt} from "../🟦️.ts";

/** 🏭️ Uses held group evidence only for factory source freshness. */
export function preparedFactoryVerdictsV1(facts:readonly Parameters<typeof preparedComponentVerdict>[0][],factories:ReadonlySet<string>,group?:PreparedBrowserCompletionGroupV1){
 if(factories.size&&!group)throw Error("Verified factory completion group required");
 return facts.map(row=>{const verdict=preparedComponentVerdict(row);return factories.has(row.pluginId)&&["unattested","stale"].includes(verdict.kind)?{pluginId:row.pluginId,kind:"prepared" as const}:verdict;});
}

/** 📸️ Publishes the selected session and activation receipt from one prepared source cut. */
export async function publishPreparedPlaygroundActivationV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,proof:PreparedComponentCutV1,variant:string,profile:"prototype"|"release",catalogDirectory:string,selected:ReadonlySet<string>):Promise<void>{
 const authority=readNativeCallerAuthorityV1(invocation.capabilities);if(!sameCallerCheckoutV1(authority.original,workspace)||authority.original.buildMode!==profile)throw Error("Exact prepared activation workspace and mode required");
 const check=()=>requirePreparedComponentCutV1(proof,invocation,control);
 const cut=check(),request=requireOwnedPlaygroundSourceCutRequestV1(invocation,cut);
 if(request.renderer==="native"||request.variant!==variant||request.profile!==profile)throw Error("Exact prepared browser activation request required");
 const identity={version:1 as const,sourceDigest:cut.sourceDigest},runtime=developmentRuntimeRoot(workspace,variant,profile,request.renderer,identity),moduleRoot=builtPluginModulesRootIn(workspace,profile,identity),receiptRoot=join(runtime,"activation");
 const {session,projection,sourceProjection}=await stagePreparedCutPlaygroundSessionV1(workspace,invocation,control,proof,variant,catalogDirectory,selected);check();const catalog=new Map(projection.entries.map(row=>[row.pluginId,row])),sources=new Map(sourceProjection.entries.map(row=>[row.pluginId,row])),replaced=requirePreparedVariantPluginsV1(proof,invocation,control);
 const sourcing=variant==="sourcing";
 if(sourcing){const required=["sourcing","sourcing-module-beams","sourcing-module-slabs","sourcing-module-windows"],ids=session.plugins.map(row=>row.pluginId);if(profile!=="prototype"||request.renderer!=="react"||session.registryPluginId!=="sourcing"||selected.size!==required.length||ids.length!==required.length||new Set(ids).size!==ids.length||required.some(id=>!selected.has(id)||!ids.includes(id))||projection.entries.filter(row=>selected.has(row.pluginId)).length!==selected.size)throw Error("Exact captured Sourcing selection required");}
 const factories=profile==="prototype"?await requirePreparedComponentFactoryRostersV1(proof,invocation,control,selected):[],factoryIds=new Set(factories.map(row=>row.plugin));
 const publish=async(group?:PreparedBrowserCompletionGroupV1,recheck?:()=>Promise<void>)=>{
 const facts=session.plugins.map(row=>stagedComponentFacts(moduleRoot,row.pluginId,cut.sourceRoot)),verdicts=preparedFactoryVerdictsV1(facts,factoryIds,group),healthy=healthyPreparedComponents(verdicts,session.registryPluginId);if(healthy.refusal)throw Error(healthy.refusal);
 if((sourcing||factories.length>0)&&(healthy.prepared.length!==selected.size||healthy.prepared.some(id=>!selected.has(id))||facts.some(row=>!(group&&factoryIds.has(row.pluginId))&&row.sourceVerdict?.kind!=="current")))throw Error("Complete current Sourcing boot required");
 if(!preparedActivationCompleteV1(variant,[...selected],session.plugins.map(row=>row.pluginId),healthy.prepared,facts.map(row=>group&&factoryIds.has(row.pluginId)?"current":row.sourceVerdict?.kind??"unattested"),request.sourceCutComponent))throw Error("Complete current held boot required");
 const support=new Map<string,string>();for(const directory of [PREVIEW2_VENDOR_RELATIVE,MODULE_SHARD_DIRECTORY])for(const[name,path]of artifactFiles(join(moduleRoot,directory)))support.set(join(directory,name),path);
 const supportDigest=await withPreparedInfiniteFontArtifactV1(workspace,invocation,control,proof,async artifact=>{support.set(FONT_ASSET,join(artifact.path,FONT_ASSET));return activationFilesDigest(support,control.signal);});check();
 const completed=await collectActivationArtifactsV1(healthy.prepared.map(pluginId=>{const target=catalog.get(pluginId);const source=sources.get(pluginId);if(!target||!source)throw Error("Prepared activation catalog entry required");return {pluginId,files:artifactFiles(join(moduleRoot,target.directoryName)),sourceRoot:join(cut.sourceRoot,preparedSourceOwnerRootV1(target,source,replaced.find(plugin=>plugin.pluginId===pluginId))),freshnessDirectory:activationSourceFreshnessDirectory(runtime,pluginId)};}),supportDigest,control.signal);
 const previous=existsSync(join(receiptRoot,ACTIVATION_RECEIPT_FILE))?readActivationReceipt(receiptRoot):undefined,receipt=nextActivationReceipt(variant,profile,completed,previous);
 if(request.sourceCutComponent==="xlsx"&&([...selected].some(id=>!receipt.plugins.some(row=>row.pluginId===id))||!receipt.plugins.some(row=>row.pluginId==="stdio-office")))throw Error("Complete XLSX activation receipt required");
 for(const row of receipt.plugins){check();const target=catalog.get(row.pluginId);if(!target)throw Error("Prepared activation catalog entry required");if(target.role==="extension"){if(group)await publishPreparedActivatedExtensionV1(workspace,invocation,target,join(runtime,"extensions"),row.artifactSha256,row.rebuiltAt,group);else await publishActivatedExtension(workspace,invocation,target,join(moduleRoot,target.directoryName),join(runtime,"extensions"),row.artifactSha256,row.rebuiltAt,control.signal);}}
 if(recheck)await recheck();check();return receipt;
 };
 if(variant==="stdio-gltf"&&profile==="release") {
  const ids=replaced.map(plugin=>plugin.pluginId);
  if(!ids.length||new Set(ids).size!==ids.length||ids.some(id=>!selected.has(id)))throw Error("Exact prepared glTF variant selection required");
  const rows=ids.map(pluginId=>{const target=catalog.get(pluginId);if(!target)throw Error("Prepared variant catalog entry required");return {pluginId,cratePath:target.cratePath,directoryName:target.directoryName};});
  await withPreparedBrowserCompletionsV1(workspace,invocation,control,proof,rows,async(_group,recheck)=>{
   const receipt=await publish(undefined,recheck);
   await recheck();check();publishActivationReceipt(receiptRoot,receipt);
  },"release");
  return;
 }
 let receipt;
 if(!sourcing&&!factories.length)receipt=await publish();
 else{const rows=[...selected].map(pluginId=>{const target=catalog.get(pluginId);if(!target)throw Error("Prepared activation catalog entry required");return {pluginId,cratePath:target.cratePath,directoryName:target.directoryName};});receipt=await withPreparedBrowserCompletionsV1(workspace,invocation,control,proof,rows,(group,recheck)=>publish(group,recheck));}
 check();publishActivationReceipt(receiptRoot,receipt);
}
