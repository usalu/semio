import { refuseBuildV1 } from "../../../../../../../📖️texts/🟦️.ts";
import{resolve}from"node:path";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{runtimeIdentityV1}from"../../../../../../../../../../../../🔨️modules/⚙️runtime/🏷️identity/🟦️.ts";
import{checkScriptInvocation,requireIssuedResourceControlInvocationV1,type ScriptInvocation}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{checkResourceLeaseControl,type ResourceLeaseControl}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{loadBuildBackendV1}from"../../../../../../../🔌️backends/🚚️loading/🟦️.ts";
import{hostImplementationV1}from"../../../../../../../🧭️invocation/🛰️plan/🟦️.ts";
import{loadSelectedOverlayInvocationV1,type BuildInvocationGraphReaderV1}from"../../../../../../../🧭️invocation/🕸️graph/🟦️.ts";
import{canonicalJsonV1,readGenerationExternalInputsV1}from"../../../../../../../🕸️graph/🕰️generations/🟨️.mjs";
import{buildInvocationGraphSelectionV1}from"../../../../../../../🕸️graph/🚪️admission/🟦️.ts";
import{requireBuildGraphExternalInputsV1}from"../../../../../../../🕸️graph/📥️load/🟦️.ts";
import{withBoundNxToolingGraphV1,type NxToolingGraphBindingV1,type NxToolingUseWitnessV1}from"../../../../../../../../⚡️caching/🚀️bootstrap/🛠️tools/📥️use/🟦️.ts";
import{sameCallerCheckoutV1}from"../../../../../../../../📦️packages/🟦️typescript/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import schema from"./🧬️schema/🔣️.json" with{type:"json"};
/** 🪪️ The actual backend graph roots and runtime observed under one issued invocation. */
export type OverlayBackendBindingV1=Readonly<{version:1;root:string;backend:string;implementation:string;runtime:ReturnType<typeof runtimeIdentityV1>;externalInputs:readonly string[]}>;
/** 🔎️ Captures the same backend external-root declaration as the ordinary slice worker. */
export async function captureOverlayBackendBindingV1(root:string,tool:string,original:ScriptInvocation,control:ResourceLeaseControl):Promise<OverlayBackendBindingV1>{
 requireIssuedResourceControlInvocationV1(control,original);checkResourceLeaseControl(control);checkScriptInvocation(original);
 const workspace=resolve(root),implementation=hostImplementationV1(workspace,process.env),runtime=Object.freeze({...runtimeIdentityV1()}),backend=await loadBuildBackendV1(tool),externalInputs=readGenerationExternalInputsV1(await backend.graphExternalInputs?.()??[]);
 checkResourceLeaseControl(control);checkScriptInvocation(original);if(hostImplementationV1(workspace,process.env)!==implementation||canonicalJsonV1(runtimeIdentityV1())!==canonicalJsonV1(runtime))throw refuseBuildV1("failed","resident.overlay-backend-identity-changed");
 const binding={version:1 as const,root:workspace,backend:backend.id,implementation,runtime,externalInputs};if(validateJsonSchemaSubset(schema,binding).length)throw refuseBuildV1("invalid","resident.closed-overlay-backend-binding-required");return Object.freeze(binding);
}
/** 🔒️ Rechecks backend roots and runtime around the selected ephemeral graph read. */
export async function loadBoundOverlayInvocationV1(root:string,args:readonly string[],expected:OverlayBackendBindingV1,original:ScriptInvocation,control:ResourceLeaseControl,read?:BuildInvocationGraphReaderV1){
 requireIssuedResourceControlInvocationV1(control,original);if(validateJsonSchemaSubset(schema,expected).length)throw refuseBuildV1("invalid","resident.closed-overlay-backend-binding-required");
 const bound=JSON.parse(JSON.stringify(expected)) as OverlayBackendBindingV1,first=await captureOverlayBackendBindingV1(root,bound.backend,original,control);
 if(canonicalJsonV1(first)!==canonicalJsonV1(bound))throw refuseBuildV1("failed","resident.overlay-backend-binding-changed");
 const graph=await loadSelectedOverlayInvocationV1(root,args,original,control,first.externalInputs,read),selection=buildInvocationGraphSelectionV1(args);
 if(!graph.admission||canonicalJsonV1(graph.admission.selection)!==canonicalJsonV1(selection))throw refuseBuildV1("invalid","resident.original-selected-overlay-admission-required");requireBuildGraphExternalInputsV1(graph,first.externalInputs);
 const last=await captureOverlayBackendBindingV1(root,bound.backend,original,control);if(canonicalJsonV1(last)!==canonicalJsonV1(bound))throw refuseBuildV1("failed","resident.overlay-backend-binding-changed-during-read");return graph;
}


/** 🧷️ Retains live Nx toolkit custody around backend admission and the selected overlay read. */
export async function loadToolkitBoundOverlayInvocationV1(root:string,args:readonly string[],backend:OverlayBackendBindingV1,witness:NxToolingUseWitnessV1,toolkit:NxToolingGraphBindingV1,original:ScriptInvocation,control:ResourceLeaseControl,read?:BuildInvocationGraphReaderV1){
 requireIssuedResourceControlInvocationV1(control,original);checkScriptInvocation(original);const selection=buildInvocationGraphSelectionV1(args);if(!sameCallerCheckoutV1(original.capabilities,root)||backend.backend!=="nx"||selection.kind!=="tasks"||selection.tasks.length===0)throw refuseBuildV1("invalid","resident.original-selected-nx-overlay-root-and-tasks");
 return withBoundNxToolingGraphV1(witness,toolkit,control,()=>loadBoundOverlayInvocationV1(root,args,backend,original,control,read));
}
