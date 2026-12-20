import {fleetCheckoutReplicaV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts";
const r=fleetCheckoutReplicaV1(process.cwd());
console.log("origin",r?.origin);
const t=Date.now();
try{const c=await r!.cut(new AbortController().signal);console.log("cut",c===undefined?"UNDEFINED":Object.keys(c).length,Date.now()-t,"ms");}catch(e){console.log("threw",String(e).slice(0,500));}
