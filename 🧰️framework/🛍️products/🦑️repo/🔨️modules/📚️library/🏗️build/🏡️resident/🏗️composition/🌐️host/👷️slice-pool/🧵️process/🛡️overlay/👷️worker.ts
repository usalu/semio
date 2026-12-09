import{resolve,isAbsolute}from"node:path";
import{workerData,parentPort,errorMessageV1}from"../🟨️.mjs";
import{receiveScriptProcessInvocation,checkScriptInvocation,createIssuedResourceControlV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{readHostCapacityPolicyV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{acceptCapacityOfferV1}from"../../🤝️capacity/🟦️.ts";
import{bindSliceWorkerModeV1}from"../../🛡️dispatch/🟦️.ts";
import{hostImplementationV1}from"../../../../../../🧭️invocation/🛰️plan/🟦️.ts";
import{buildInvocationGraphSelectionV1}from"../../../../../../🕸️graph/🚪️admission/🟦️.ts";
import{readNativeCallerAuthorityV1,sameCallerCheckoutV1,callerOriginalRootV1}from"../../../../../../../📦️packages/🟦️typescript/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import{withRepositoryCompilerRuntimeEntriesV1}from"../../../../../../📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts";
import{withResidentSliceNativeRecheckV1}from"../../🪟️recheck/🟦️.ts";
import{withNxToolingUseV1,nxToolingUseStorageV1,withBoundNxToolingGraphV1}from"../../../../../../../⚡️caching/🚀️bootstrap/🛠️tools/📥️use/🟦️.ts";
import schema from"./🧬️schema/🔣️.json" with{type:"json"};
import policy from"../../../../../../🔣️policy.json" with{type:"json"};
import {sameCheckoutRootsV1} from "../../../../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🟦️.ts";
import { refuseBuildV1 } from "../../../../../../📖️texts/🟦️.ts";
try{await receiveScriptProcessInvocation(process.env,async original=>{
 checkScriptInvocation(original);if(validateJsonSchemaSubset(schema,workerData).length||!isAbsolute(workerData.root))throw refuseBuildV1("invalid","resident.closed-overlay-worker-request-required");const selection=buildInvocationGraphSelectionV1(workerData.arguments);if(bindSliceWorkerModeV1(workerData.readMode,{backend:workerData.tool,implementation:hostImplementationV1(workerData.root,process.env)})!=="overlay-only"||selection.kind!=="tasks"||!selection.tasks.length)throw refuseBuildV1("invalid","resident.original-selected-overlay-tasks-required");
 await new Promise<void>((resolve,reject)=>{const closed=()=>{process.off("message",message);reject(refuseBuildV1("failed","resident.overlay-capacity-channel-closed"));},message=(value:unknown)=>{const ack=acceptCapacityOfferV1(value,process.pid,workerData.nonce,process.env,readHostCapacityPolicyV1(policy.hostCapacity));if(!ack)return;process.off("message",message);process.off("disconnect",closed);parentPort.postMessage(ack);resolve();};process.on("message",message);process.once("disconnect",closed);});
 checkScriptInvocation(original);if(!sameCallerCheckoutV1(original.capabilities,workerData.root))throw refuseBuildV1("invalid","resident.original-selected-overlay-root-required");const native=readNativeCallerAuthorityV1(original.capabilities);if(!sameCheckoutRootsV1({root:native.codeRoot,original:callerOriginalRootV1(original.capabilities)},workerData.root))throw refuseBuildV1("invalid","resident.original-selected-overlay-code-root-required");const control=createIssuedResourceControlV1(original,"graph:overlay-worker",0);await withRepositoryCompilerRuntimeEntriesV1(workerData.root,original,control,()=>withResidentSliceNativeRecheckV1(original,control,async()=>{parentPort.postMessage({type:"progress",phase:"native-runtime-ready"});const toolkit=workerData.toolkit;if(toolkit===undefined)throw refuseBuildV1("invalid","resident.selected-overlay-native-toolchain-custody-required");if(workerData.tool!=="nx"||!isAbsolute(toolkit.root))throw refuseBuildV1("invalid","resident.original-selected-nx-toolkit-required");return withNxToolingUseV1(nxToolingUseStorageV1(workerData.root),{identity:toolkit.binding.tooling,toolkitRoot:toolkit.root,invocation:original},control,(witness,phase)=>withBoundNxToolingGraphV1(witness,toolkit.binding,phase,async()=>{parentPort.postMessage({type:"progress",phase:"nx-toolkit-ready"});throw refuseBuildV1("invalid","resident.selected-overlay-native-toolchain-custody-required");}));}));
});}catch(error){parentPort.postMessage({type:"error",...errorMessageV1(error)});}
