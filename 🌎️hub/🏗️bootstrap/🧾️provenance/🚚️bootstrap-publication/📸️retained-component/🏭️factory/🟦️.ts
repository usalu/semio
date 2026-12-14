import {join} from "node:path";
import {readNativeCallerAuthorityV1} from "@semio-tech/repo-lib/artifacts";
import {repositoryCargoNetworkV1} from "@semio-tech/repo-lib/cargo";
import {scriptInvocationEnvironment} from "@semio-tech/process/routing";
import type {CompilerAdmissionControl} from "@semio-tech/process/compiler-capacity";
import type {CompletedCargoPublicationReferenceV1} from "@semio-tech/process/artifacts/native-build/receipt/retention/reference";
import compilerRetentionPolicy from "@semio-tech/process/artifacts/publication/sources/schema.json";
import {withRetainedHubFactoryClaimV1} from "../🟦️.ts";
import {withRetainedHubDescriptorEmitterV1} from "../../📸️retained-emitter/🟦️.ts";
import type {LocalHubHostV1,LocalHubHostContextV1} from "../../../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import {withRetainedRepositoryCompilerStoreV1} from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import {buildComponentClosureV1} from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts";
import {withRetainedFactoryModelsV1,type RetainedFactoryModelsViewV1} from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🏭️factory/🟦️.ts";
import {SupportScript} from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts";
import {publishRetainedFactoryCompilerEvidenceV1} from "./📦️evidence/🟦️.ts";

type RetainedHubFactoryClaimV1=Parameters<Parameters<typeof withRetainedHubFactoryClaimV1<unknown>>[3]>[0];
type RetainedHubFactoryEmitterToolV1=Parameters<Parameters<typeof withRetainedHubDescriptorEmitterV1<unknown>>[2]>[0];
export type RetainedHubFactoryProductionV1=Readonly<{claim:RetainedHubFactoryClaimV1;emitter:RetainedHubFactoryEmitterToolV1;facet:"model"|"browser"}>;

/** 🏭️ Produces and lends a complete retained release factory group with its real compiler packets. */
export function withRetainedHubProducedFactoryModelsV1<T>(host:LocalHubHostV1,control:CompilerAdmissionControl,pluginId:string,consume:(view:RetainedFactoryModelsViewV1,compilerReferences:ReadonlyMap<string,CompletedCargoPublicationReferenceV1>,context:LocalHubHostContextV1,production:RetainedHubFactoryProductionV1)=>Promise<T>,options:Readonly<{facet?:"model"|"browser"}>={}):Promise<T>{
 const facet=options.facet??"model";
 if(!pluginId||typeof consume!=="function"||(facet!=="model"&&facet!=="browser"))throw Error("Exact retained Hub factory consumer required");
 return withRetainedHubFactoryClaimV1(host,control,new Set([pluginId]),async(claim,context)=>{
  if(facet==="browser"){
   const owner=join(context.workspace,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript");
   await new SupportScript(owner,context.workspace,context.invocation).runWithRetainedFactoryClaimV1([],claim,context.control);
  }
  return withRetainedRepositoryCompilerStoreV1(context.workspace,"release",context.control,scriptInvocationEnvironment(context.invocation,process.env),actual=>withRetainedHubDescriptorEmitterV1(host,actual,async(tool,emitter)=>{
  const invocation=context.invocation,authority=readNativeCallerAuthorityV1(invocation.capabilities);let completed=false,value:T|undefined;
  await buildComponentClosureV1(context.workspace,new Set([pluginId]),{invocation,facet,network:repositoryCargoNetworkV1(invocation,context.workspace),control:tool.control,retainedFactoryClaim:claim,retainedEmitter:emitter,generation:"fresh",retainCompilationBytes:compilerRetentionPolicy.properties.maximumRetainedCompilationBytes.const,maximumObservationBytes:authority.transport.maximumBytes,consume:async(outcome,phase)=>withRetainedFactoryModelsV1(context.workspace,invocation,phase,claim,pluginId,async view=>{
   const references=await publishRetainedFactoryCompilerEvidenceV1(context.workspace,invocation,view.control,outcome,view,authority.transport.maximumBytes);await tool.recheck();value=await consume(view,references,Object.freeze({...context,control:view.control}),Object.freeze({claim,emitter:tool,facet}));await view.recheck();await tool.recheck();completed=true;
  })});
  if(!completed)throw Error("Complete retained Hub factory consumer required");return value as T;
  }));
 });
}
