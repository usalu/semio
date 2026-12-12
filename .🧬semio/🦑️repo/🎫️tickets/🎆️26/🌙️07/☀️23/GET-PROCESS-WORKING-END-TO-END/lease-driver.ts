import {scriptCompilerAdmissionControlV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
const out=process.argv[2]!;
const mod=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🔒️leases/🧪️tests/🔒️resource-leases/🟦️.ts");
await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"lease-driver",maximumElapsedMilliseconds:0},{},Date.now()),async invocation=>{
 await mod.testResourceLeases(out,scriptCompilerAdmissionControlV1(invocation,"test:resource-leases",0),invocation);
});
console.log("DRIVER-OK");
