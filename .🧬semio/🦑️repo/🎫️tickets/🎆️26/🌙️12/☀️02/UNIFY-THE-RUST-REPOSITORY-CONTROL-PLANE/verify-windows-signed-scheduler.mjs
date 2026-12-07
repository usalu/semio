/** 🪟 Observes the same signed scheduler admission tables and readiness gate used by checkout tests. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),moduleRoot=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const source=path=>import(pathToFileURL(join(moduleRoot,path)).href);
const {loadFleetSignerV1}=await source("🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts");
const {readRemoteExecutionFleetLoadV1}=await source("🌐️remote-execution/🚢️status/🟦️.ts");
const {resolveRemoteExecutionEndpointV1}=await source("🌐️remote-execution/🧭️endpoint/🟦️.ts");
const {fleetCheckoutReplicaV1}=await source("🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts");
const context={root,environment:{},signal:AbortSignal.timeout(15_000)};
assert.ok(loadFleetSignerV1(root,"submit"));
assert.equal(resolveRemoteExecutionEndpointV1(context)?.endpointFrom,"fleet-facts");
const replica=fleetCheckoutReplicaV1(root);
const [load,windows,mac]=await Promise.all([
 readRemoteExecutionFleetLoadV1(context),
 replica.peers("win32-x64",context.signal,"g1-m05"),
 replica.peers("darwin-arm64",context.signal,"g1-m06"),
]);
assert.ok(load);
const machine=origin=>load.table.machines.filter(row=>row.origin===origin).map(row=>({origin,platform:row.platform.key,running:row.running,queued:row.queued,headroom:row.headroom,ageSeconds:row.ageSeconds,worker:row.worker}));
const eligible=await replica.peers("darwin-arm64",context.signal);
const ranked=load.table.machines.filter(row=>eligible.includes(row.origin)).map(row=>({origin:row.origin,headroom:row.headroom,worker:row.worker.state,running:row.running,queued:row.queued}));
console.log(JSON.stringify({version:1,signedScheduler:true,ranked,windows:{peers:windows,machines:machine("g1-m05")},mac:{peers:mac,machines:machine("g1-m06")},observedAt:new Date().toISOString()}));
