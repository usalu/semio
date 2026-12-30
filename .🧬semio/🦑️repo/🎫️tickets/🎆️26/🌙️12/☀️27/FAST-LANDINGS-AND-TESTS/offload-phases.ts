/** ⏱️ Times the steps of a checkout test offload before it is submitted: the cut, the ready machines, the tool sources, the session. Sends nothing. Usage: bun offload-phases.ts */
import {join} from "node:path";
const R="/Users/ueli/Documents/semio",C=join(R,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test"),begin=Date.now(),say=(line:string)=>console.log(((Date.now()-begin)/1000).toFixed(1).padStart(6),line.slice(0,600));
const {fleetCheckoutReplicaV1}=await import(join(C,"🧭️replica/🟦️.ts")),{openOffloadSessionV1}=await import(join(C,"../🟦️.ts")),client=await import(join(C,"🔌️client/🟦️.ts"));say("modules loaded");
const signal=AbortSignal.timeout(Number(process.env.PHASE_SECONDS??90)*1000),step=async(name:string,run:()=>unknown)=>{const at=Date.now();try{const value=await run();say(`${name}: ${((Date.now()-at)/1000).toFixed(1)} s ${JSON.stringify(value,(key,item)=>typeof item==="function"||key==="content"?undefined:/token/iu.test(key)?"(hidden)":item)?.slice(0,420)}`);return value;}catch(error){say(`${name}: ${((Date.now()-at)/1000).toFixed(1)} s ERROR ${String((error as Error)?.message??error)}`);}};
const replica=fleetCheckoutReplicaV1(R);
await step("cut",async()=>Object.keys(await replica.cut(signal)??{}).length+" origins");
await step("peers",()=>replica.peers?.(undefined,signal,undefined));
await step("session",async()=>Object.keys(await openOffloadSessionV1({root:client.checkoutTestMemoRootV1?.(R)??R,workspace:R,environment:process.env,signal}) as object));
process.exit(0);
