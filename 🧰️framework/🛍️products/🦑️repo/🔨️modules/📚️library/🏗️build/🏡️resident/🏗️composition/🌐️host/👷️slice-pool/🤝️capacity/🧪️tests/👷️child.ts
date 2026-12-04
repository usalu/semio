import{acceptCapacityOfferV1}from"../🟦️.ts";
import{readHostCapacityPolicyV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from"../../../../../../🔣️policy.json" with{type:"json"};
process.send?.({type:"ready",pid:process.pid});
process.on("message",message=>{if((message as {type?:string})?.type==="probe"){process.send?.({type:"probed"});return;}const reply=acceptCapacityOfferV1(message,process.pid,process.env.TEST_HANDOFF_NONCE??"",process.env,readHostCapacityPolicyV1(buildPolicy.hostCapacity));if(reply){process.send?.(reply);process.send?.({type:"entered",pid:process.pid});}});
