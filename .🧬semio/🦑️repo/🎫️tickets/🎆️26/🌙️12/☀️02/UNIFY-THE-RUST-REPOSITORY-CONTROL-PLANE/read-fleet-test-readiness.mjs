/** 🩺️ Read fleet capabilities and replica cursor coverage without submitting work. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),moduleRoot="🧰️framework/🛍️products/🦑️repo/🔨️modules",build=join(root,moduleRoot,"📚️library/🏗️build");
const from=path=>import(pathToFileURL(path).href);
const {readFleetMachineV1,loadFleetSignerV1,fleetHeadersV1}=await from(join(build,"🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const {readAttestationV1}=await from(join(root,moduleRoot,"🤝️shared-worktree/🩺️attest/🟦️.ts"));
const {checkoutTestCoversV1}=await from(join(build,"🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts"));
const {resolveRemoteExecutionEndpointV1}=await from(join(build,"🌐️remote-execution/🧭️endpoint/🟦️.ts"));
const {connectGrpcV1}=await from(join(build,"🌐️remote-execution/📡️wire/🚪️grpc/🟦️.ts"));
const {storeGateV1}=await from(join(root,"🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts"));
const machine=readFleetMachineV1(root);
if(!machine?.storeRoot)throw Error("Enrolled fleet store required");
if(await storeGateV1.settle(machine.storeRoot)!=="ok")throw Error("Fleet store unavailable");
const own=await readAttestationV1(machine.storeRoot,machine.originId,AbortSignal.timeout(5000));
console.log(JSON.stringify({kind:"own-attestation",origin:machine.originId,present:!!own,ageSeconds:own?Math.floor((Date.now()-own.wallMs)/1000):null,cursors:own?Object.keys(own.cursors).length:0}));
for(const origin of process.argv.slice(2)){
 try{const row=await readAttestationV1(machine.storeRoot,origin,AbortSignal.timeout(5000));const cover=own&&row?checkoutTestCoversV1(own.cursors,row.cursors):undefined;console.log(JSON.stringify({kind:"peer-attestation",origin,present:!!row,platform:row?.platform??null,ageSeconds:row?Math.floor((Date.now()-row.wallMs)/1000):null,covered:cover?.covered??null,behind:cover?.behind??[]}));}
 catch(error){console.log(JSON.stringify({kind:"peer-attestation",origin,error:String(error.message??error)}));}
}
const signed=loadFleetSignerV1(root,"submit")!==undefined,endpoint=resolveRemoteExecutionEndpointV1({root,environment:{}});
if(!signed||!endpoint?.endpoint||endpoint.endpointFrom!=="fleet-facts"){console.log(JSON.stringify({kind:"signed-capabilities",signer:signed,endpointFrom:endpoint?.endpointFrom??null}));process.exit(0);}
const client=connectGrpcV1(endpoint.endpoint,{sign:(method,content)=>fleetHeadersV1(root,"submit","execution","POST",`http://x/${method}`,content)});
try{const caps=await client.unary("build.bazel.remote.execution.v2.Capabilities/GetCapabilities",{},{timeoutMilliseconds:5000});console.log(JSON.stringify({kind:"signed-capabilities",signer:true,endpointFrom:endpoint.endpointFrom,accepted:true,execution:caps.execution_capabilities?.exec_enabled===true}));}
catch(error){console.log(JSON.stringify({kind:"signed-capabilities",signer:true,accepted:false,status:error.code??null,detail:error.message}));}
finally{client.close();}
