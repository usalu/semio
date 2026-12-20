import {isAbsolute,relative,resolve,sep} from "node:path";
import {realpathSync} from "node:fs";
import {withLocalHubHostTaskV1,withRetainedLocalHubSourceV1,type LocalHubHostV1,type LocalHubHostContextV1} from "../../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import {componentSnapshotPlanV1} from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🟦️.ts";
import {prepareRetainedComponentClaimV1,sealRetainedComponentClaimV1,withRetainedComponentClaimV1,withPreparedRetainedComponentFactoryClaimV1,type RetainedComponentClaimV1,type RetainedComponentFactoryClaimV1} from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained/🟦️.ts";
import {withRepositoryCargoPreparationV1,repositoryCargoPreparationStorageV1} from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import {withPreparedNativeCargoBatchV1} from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts";
import {withRetainedSourceCutPreparationOverlayV1} from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import {withRetainedRepositoryCompilerStoreV1} from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import {readNativeCallerAuthorityV1} from "@semio-tech/repo-lib/artifacts";
import {scriptInvocationEnvironment} from "@semio-tech/process/routing";
import type {CompilerAdmissionControl} from "@semio-tech/process/compiler-capacity";
import {withRetainedHubDescriptorEmitterV1} from "../📸️retained-emitter/🟦️.ts";
import {produceFreshComponentV1,type FreshComponentEvidenceV1} from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏭️fresh-component/🟦️.ts";
import type {FreshBuildControlV1,FreshComponentLeaseV1,FreshComponentProducedV1,FreshComponentRequestV1} from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧾️source-epoch/🟦️.ts";

/** 🧩️ Borrows the exact selected retained component claim inside its original Host. */
export function withRetainedHubComponentClaimV1<T>(host:LocalHubHostV1,control:CompilerAdmissionControl,pluginIds:ReadonlySet<string>,body:(claim:RetainedComponentClaimV1,context:LocalHubHostContextV1)=>Promise<T>):Promise<T>{
 return withRetainedLocalHubSourceV1(host,control,source=>withLocalHubHostTaskV1(host,control,async context=>{
  const {workspace,invocation}=context,authority=readNativeCallerAuthorityV1(invocation.capabilities);if(authority.original.buildMode!=="release"||!pluginIds.size||typeof body!=="function")throw Error("Actual selected release Hub components required");
  const selection=new Set(pluginIds),plan=componentSnapshotPlanV1(workspace,source.root,selection,"release"),rows=plan.passes.map(pass=>({manifest:relative(workspace,pass.manifest).split(sep).join("/"),packages:pass.packages.map(row=>row.name)}));
  return withRetainedSourceCutPreparationOverlayV1(workspace,invocation,[],source.digest,async(cut,overlay,cutControl)=>{
   const claim=await withRepositoryCargoPreparationV1(workspace,overlay.root,invocation,cutControl,scriptInvocationEnvironment(invocation,process.env),async(_environment,phase)=>{
    const storage=repositoryCargoPreparationStorageV1(workspace,authority.codeRoot),pending=await withPreparedNativeCargoBatchV1(workspace,rows,invocation,storage,phase,(held,batch)=>Promise.resolve(prepareRetainedComponentClaimV1(invocation,{sourceRoot:cut.sourceRoot,sourceDigest:cut.sourceDigest},phase.leaseControl,held,batch,selection,{cut,overlay})),{cut,overlay});
    return sealRetainedComponentClaimV1(pending,invocation,phase.leaseControl,cutControl);
   });
   return withRetainedComponentClaimV1(claim,invocation,cutControl,actual=>body(actual,Object.freeze({...context,control:cutControl})));
  });
 }));
}

/** 🏭️ Borrows the exact factory claim while its retained Hub source remains held. */
export function withRetainedHubFactoryClaimV1<T>(host:LocalHubHostV1,control:CompilerAdmissionControl,pluginIds:ReadonlySet<string>,body:(claim:RetainedComponentFactoryClaimV1,context:LocalHubHostContextV1)=>Promise<T>):Promise<T>{
 return withRetainedLocalHubSourceV1(host,control,source=>withLocalHubHostTaskV1(host,control,async context=>{
  const {workspace,invocation}=context,authority=readNativeCallerAuthorityV1(invocation.capabilities);
  if(authority.original.buildMode!=="release"||!pluginIds.size||typeof body!=="function")throw Error("Actual selected release Hub factories required");
  const selection=new Set(pluginIds);
  return withPreparedRetainedComponentFactoryClaimV1(workspace,invocation,{sourceRoot:source.root,sourceDigest:source.digest},selection,(claim,phase)=>body(claim,Object.freeze({...context,control:phase})));
 }));
}

/** 🧬️ Produces one component while its Host, prepared claim and exact release emitter remain borrowed. */
export function withRetainedHubFreshComponentV1<T,R>(host:LocalHubHostV1,control:CompilerAdmissionControl,request:FreshComponentRequestV1,stageRoot:string,freshControl:FreshBuildControlV1,derive:(lease:FreshComponentLeaseV1,evidence:FreshComponentEvidenceV1,emitter:Parameters<Parameters<typeof withRetainedHubDescriptorEmitterV1<R>>[2]>[0])=>Promise<T>,consume:(produced:FreshComponentProducedV1<T>,emitter:Parameters<Parameters<typeof withRetainedHubDescriptorEmitterV1<R>>[2]>[0],context:LocalHubHostContextV1)=>Promise<R>):Promise<R>{
 const selected=Object.freeze({...request});if(typeof derive!=="function"||typeof consume!=="function"||!isAbsolute(stageRoot))throw Error("Actual retained fresh component consumer and stage required");
 return withRetainedHubComponentClaimV1(host,control,new Set([selected.pluginId]),async(claim,context)=>{
  const stage=resolve(stageRoot),physical=realpathSync(stage),data=realpathSync(context.dataRoot),distance=relative(data,physical);if(!distance||isAbsolute(distance)||distance===".."||distance.startsWith(".."+sep))throw Error("Private Hub component stage required");
  return withRetainedRepositoryCompilerStoreV1(context.workspace,"release",context.control,scriptInvocationEnvironment(context.invocation,process.env),actual=>withRetainedHubDescriptorEmitterV1(host,actual,async(tool,emitter)=>{const produced=await produceFreshComponentV1(context.workspace,selected,stage,{...(freshControl.diagnosticsRoot===undefined?{}:{diagnosticsRoot:freshControl.diagnosticsRoot}),cancelled:()=>freshControl.cancelled(),remainingMs:()=>freshControl.remainingMs(),checkpoint:(name,completed,total)=>freshControl.checkpoint(name,completed,total),invocation:context.invocation,compiler:tool.control},(lease,evidence)=>derive(lease,evidence,tool),{claim,emitter});return consume(produced,tool,Object.freeze({...context,control:tool.control}));}));
 });
}
