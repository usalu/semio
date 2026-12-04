import{workerData,parentPort}from"../../🟨️.mjs";
import{receiveScriptProcessInvocation,checkScriptInvocation}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{readHostCapacityPolicyV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import{acceptCapacityOfferV1}from"../../../🤝️capacity/🟦️.ts";
import{bindSliceWorkerModeV1}from"../../../🛡️dispatch/🟦️.ts";
import{hostImplementationV1}from"../../../../../../../🧭️invocation/🛰️plan/🟦️.ts";
import policy from"../../../../../../../🔣️policy.json" with{type:"json"};
await receiveScriptProcessInvocation(process.env,async original=>{
 checkScriptInvocation(original);bindSliceWorkerModeV1(workerData.readMode,{backend:workerData.tool,implementation:hostImplementationV1(workerData.root,process.env)});
 await new Promise<void>(resolve=>{process.on("message",message=>{const ack=acceptCapacityOfferV1(message,process.pid,workerData.nonce,process.env,readHostCapacityPolicyV1(policy.hostCapacity));if(ack){parentPort.postMessage(ack);parentPort.postMessage({type:"done",graph:{owner:original.policy.owner,capabilities:original.capabilities,arguments:workerData.arguments},...process.env.TEST_OVERLAY_BAD_RESULT==="pin"?{generationPin:"forbidden"}:process.env.TEST_OVERLAY_BAD_RESULT==="fleet"?{stats:{served:"fleet"}}:{}});resolve();}});});
});
