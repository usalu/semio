import {fleetCheckoutReplicaV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts";
const reader=process.env.SEMIO_FLEET_NATIVE_READER;
const replica=fleetCheckoutReplicaV1(process.cwd(),undefined,reader)!,signal=new AbortController().signal;
const out:Record<string,string>={};
for(const n of process.argv.slice(2)){const r=await replica.namedSetup!({origin:n,capability:"run",platform:"darwin-arm64" as never},signal);out[n]=r.ready?"ready":"no: "+String(r.detail).slice(0,160);}
console.log(JSON.stringify(out,null,1));
