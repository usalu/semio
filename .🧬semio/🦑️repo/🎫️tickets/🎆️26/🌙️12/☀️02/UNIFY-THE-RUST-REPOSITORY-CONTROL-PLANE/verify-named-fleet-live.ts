import {pathToFileURL} from "node:url";
import {join} from "node:path";

const [root,reader,worker]=process.argv.slice(2);
const module=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts");
const {fleetCheckoutReplicaV1}=await import(pathToFileURL(module).href);
const replica=fleetCheckoutReplicaV1(root,Date.now,reader);
if(!replica)throw Error("Enrolled checkout required");
const signal=AbortSignal.timeout(8000);
const own=await replica.cut(signal),peers=await replica.peers(undefined,signal,worker);
if(!own||peers.length!==1||peers[0]!==worker||replica.origin===worker)throw Error(JSON.stringify({cut:!!own,peers}));
console.log(JSON.stringify({reader,origin:replica.origin,selected:peers[0],cutOrigins:Object.keys(own).length}));
