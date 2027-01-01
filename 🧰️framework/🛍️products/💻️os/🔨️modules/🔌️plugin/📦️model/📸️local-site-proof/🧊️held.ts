import {nativeBrowserSiteSelectionV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🧭️selection/🟦️.ts";
import {dirname,isAbsolute,join,relative,sep} from "node:path";
import {realpath} from "node:fs/promises";
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireFrozenReleaseSourceLaneV1,type FrozenReleaseSourceLaneV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts";
import {readComponentModelIntentV1} from "../📋️contract/🟦️.ts";
import {withComponentModelV1,type ComponentModelV1} from "../👓️reading/🟦️.ts";
import {assertComponentCheckoutProvenanceV1} from "../📸️provenance/🟦️.ts";
import {readArtifactBytesV1} from "../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {DESCRIPTOR_JSON_REL_PATH} from "../../📇️registry/🔎️discovery/🟦️.ts";
import {CATALOG_DESCRIPTOR_MAX_BYTES,CATALOG_DESCRIPTOR_PACK_FILENAME} from "../../📇️registry/✅️catalog-verification/🟦️.ts";
import {requireExactLocalSiteDescriptorV1} from "./📄️descriptor.ts";
import {withBuildSiteTaskSourceV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️site-task/🟦️.ts";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧊️ Holds selected release models against one issued frozen source lane through its consumer. */
export async function withFrozenLocalSiteModelsV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,lane:FrozenReleaseSourceLaneV1,value:unknown,body:(models:readonly ComponentModelV1[],recheck:()=>Promise<void>,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const cut=requireFrozenReleaseSourceLaneV1(invocation,lane,control);
 return withLocalSiteModelsAtSourceV1(workspace,invocation,control,cut,async phase=>requireFrozenReleaseSourceLaneV1(invocation,lane,phase),value,body);
}

/** 🕸️ Holds release models against the authenticated direct graph-task source without adopting a compiler lane. */
export async function withGraphLocalSiteModelsV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,value:unknown,body:(models:readonly ComponentModelV1[],recheck:()=>Promise<void>,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 return withBuildSiteTaskSourceV1(invocation,control,async(sourceRoot,sourceDigest,recheck,actual)=>{if(!sameCallerCheckoutV1(readNativeCallerAuthorityV1(invocation.capabilities).original,workspace))throw Error("Exact site model workspace required");return withLocalSiteModelsAtSourceV1(sourceRoot,invocation,actual,{sourceRoot,sourceDigest},async()=>{await recheck();return {sourceRoot,sourceDigest}},value,body)});
}

async function withLocalSiteModelsAtSourceV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,cut:Readonly<{sourceRoot:string;sourceDigest:string}>,source:(control:ResourceLeaseControl)=>Promise<Readonly<{sourceRoot:string;sourceDigest:string}>>,value:unknown,body:(models:readonly ComponentModelV1[],recheck:()=>Promise<void>,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 if(validateJsonSchemaSubset(schema,value).length||typeof body!=="function")throw Error("Finite frozen local-site model selection required");
 const selected=(value as {models:unknown[]}).models.map(readComponentModelIntentV1);
 if(!selected.length||selected.length>256||selected.some(row=>row.mode!=="release")||new Set(selected.map(row=>row.pluginId)).size!==selected.length||new Set(selected.map(row=>row.cratePath)).size!==selected.length)throw Error("Distinct release local-site models required");
 const models:ComponentModelV1[]=[];
 const retain=async(index:number,phase:ResourceLeaseControl):Promise<T>=>{
  if(index<selected.length)return withComponentModelV1(workspace,invocation,selected[index],phase,async model=>{models.push(model);try{return await retain(index+1,model.control)}finally{models.pop()}});
  return withLocalSiteHeldModelsAtSourceV1(phase,cut,source,models,async(recheck)=>body(Object.freeze([...models]),recheck,phase));
 };
 return retain(0,control);
}

/** 🧊️ A selected lane and the issued parent phase that encloses its consumer. */
export type PinnedLocalSiteSourceV1=Readonly<{lane:FrozenReleaseSourceLaneV1;control:ResourceLeaseControl}>;
/** 🎯️ Requires the coordinator's selected source and lane to agree before any pinned consumer effect. */
export function requirePinnedLocalSiteSelectionV1(invocation:ScriptInvocation,pinned?:PinnedLocalSiteSourceV1):Readonly<{sourceRoot:string;sourceDigest:string}>|undefined{
 const authority=readNativeCallerAuthorityV1(invocation.capabilities),selection=nativeBrowserSiteSelectionV1((authority.original as {arguments?:readonly string[]}).arguments ?? []),selected=selection?.componentSource;
 if(Boolean(selected)!==Boolean(pinned))throw Error("Exact selected native component source required");
 if(pinned){const cut=requireFrozenReleaseSourceLaneV1(invocation,pinned.lane,pinned.control);if(authority.repositoryRoot!==authority.originalRoot||authority.sourceRoot!==authority.repositoryRoot||authority.codeRoot!==authority.repositoryRoot||authority.original.buildMode!=="release"||cut.sourceDigest!==selected)throw Error("Exact selected native component source required");return cut;}
}
/** 🧾️ Verifies retained release models against frozen compiler inputs and the checkout's emitted descriptor pair. */
export async function withFrozenLocalSiteHeldModelsV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,lane:FrozenReleaseSourceLaneV1,models:readonly ComponentModelV1[],body:(recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{
 const cut=requirePinnedLocalSiteSelectionV1(invocation,{lane,control})!;
 if(!Array.isArray(models)||!models.length||models.length>256||models.some(model=>model.intent.mode!=="release")||new Set(models.map(model=>model.intent.pluginId)).size!==models.length||new Set(models.map(model=>model.intent.cratePath)).size!==models.length||typeof body!=="function")throw Error("Distinct held release models required");
 const publishedDescriptorsRoot=readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot;
 return withLocalSiteHeldModelsAtSourceV1(control,{...cut,publishedDescriptorsRoot},async phase=>requireFrozenReleaseSourceLaneV1(invocation,lane,phase),models,body);
}
async function withLocalSiteHeldModelsAtSourceV1<T>(phase:ResourceLeaseControl,cut:Readonly<{sourceRoot:string;sourceDigest:string;publishedDescriptorsRoot?:string}>,source:(control:ResourceLeaseControl)=>Promise<Readonly<{sourceRoot:string;sourceDigest:string}>>,models:readonly ComponentModelV1[],body:(recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{
  const recheck=async()=>{
   const current=await source(phase);
   if(current.sourceRoot!==cut.sourceRoot||current.sourceDigest!==cut.sourceDigest)throw Error("Exact frozen local-site source required");
   const descriptorRoot=cut.publishedDescriptorsRoot??cut.sourceRoot;
   const root=await realpath(descriptorRoot);
   const authored=async(path:string)=>{const physical=await realpath(path),distance=relative(root,physical);if(!distance||distance===".."||distance.startsWith(".."+sep)||isAbsolute(distance))throw Error("Authored descriptor escapes source");return readArtifactBytesV1(path,CATALOG_DESCRIPTOR_MAX_BYTES,phase.signal)};
   for(const model of models){
    await assertComponentCheckoutProvenanceV1(cut.sourceRoot,{sources:model.sources.rows,sourceTreeDigest:model.sources.sourceTreeDigest},phase.signal,"live");
    const json=join(descriptorRoot,model.intent.cratePath,...DESCRIPTOR_JSON_REL_PATH),pack=join(dirname(json),CATALOG_DESCRIPTOR_PACK_FILENAME);
    if(cut.publishedDescriptorsRoot!==undefined){
     const paths=new Set([json,pack].map(path=>relative(descriptorRoot,path).split(sep).join("/").normalize("NFC")));
     if(model.sources.rows.some(([path])=>paths.has(path)))throw Error("A published local-site descriptor is a compiler input");
    }
    requireExactLocalSiteDescriptorV1({json:await authored(json),pack:await authored(pack)},{json:await readArtifactBytesV1(model.descriptor,CATALOG_DESCRIPTOR_MAX_BYTES,phase.signal),pack:await readArtifactBytesV1(model.descriptorPack,CATALOG_DESCRIPTOR_MAX_BYTES,phase.signal)});
    await model.recheck();
   }
   await source(phase);
  };
  await recheck();const result=await body(recheck);await recheck();return result;
}
