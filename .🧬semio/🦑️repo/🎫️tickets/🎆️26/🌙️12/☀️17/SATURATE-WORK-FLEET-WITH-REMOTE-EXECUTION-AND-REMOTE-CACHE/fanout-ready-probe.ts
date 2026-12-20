import {fleetCheckoutReplicaV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts";
const [worker="g1-m14",capability="run"]=process.argv.slice(2);
const replica=fleetCheckoutReplicaV1(process.cwd())!;
const signal=new AbortController().signal;
console.log(JSON.stringify({run:await replica.namedSetup!({origin:worker,capability,platform:"darwin-arm64" as never},signal),cargo:await replica.namedSetup!({origin:worker,capability:"cargo",platform:"darwin-arm64" as never},signal),refused:await replica.refused?.("darwin-arm64" as never,signal,undefined,capability)},null,1));
