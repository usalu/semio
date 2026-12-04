/** 🪪 Read the enrolled fleet capability with this checkout's own signer. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.env.SEMIO_WORKSPACE_ROOT;
const sources=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const source=path=>pathToFileURL(join(sources,path)).href;
const {loadFleetSignerV1,fleetHeadersV1,readFleetMachineV1}=await import(source("🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const {resolveRemoteExecutionEndpointV1}=await import(source("🌐️remote-execution/🧭️endpoint/🟦️.ts"));
const {connectGrpcV1}=await import(source("🌐️remote-execution/📡️wire/🚪️grpc/🟦️.ts"));

const {readReadyWorkersV1}=await import(source("🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🟦️.ts"));
const {fleetCheckoutReplicaV1}=await import(source("🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts"));
const replica=fleetCheckoutReplicaV1(root);
const ready=await replica?.peers?.("win32-x64");
console.log(JSON.stringify({readyWindowsWorkers:ready??[]}));
const store=readFleetMachineV1(root)?.storeRoot;
const windows=store===undefined?[]:readReadyWorkersV1({store,nowMs:Date.now()}).filter(row=>row.origin==="g1-m05"||row.platform?.startsWith("win32-")).map(({origin,platform,liveness,stage,stageIndex,stageCount,attempts,recordAgeSeconds,recent})=>({origin,platform,liveness,stage,stageIndex,stageCount,attempts,recordAgeSeconds,recent}));
console.log(JSON.stringify({windows}));

const signed=loadFleetSignerV1(root,"submit")!==undefined;
const published=resolveRemoteExecutionEndpointV1({root,environment:{}});
if(!signed||published?.endpoint===undefined||published.endpointFrom!=="fleet-facts"){
 console.log(JSON.stringify({localSubmitSigner:signed,publishedEndpoint:published?.endpointFrom??null}));
 process.exit();
}
const client=connectGrpcV1(published.endpoint,{sign:(method,content)=>fleetHeadersV1(root,"submit","execution","POST",`http://x/${method}`,content)});
try{
 const caps=await client.unary("build.bazel.remote.execution.v2.Capabilities/GetCapabilities",{},{timeoutMilliseconds:5000});
 console.log(JSON.stringify({localSubmitSigner:true,publishedEndpoint:published.endpointFrom,signedCapabilities:true,executionAdvertised:caps.execution_capabilities?.exec_enabled===true}));
}catch(error){
 console.log(JSON.stringify({localSubmitSigner:true,publishedEndpoint:published.endpointFrom,signedCapabilities:false,status:error.code??null,detail:error.message}));
}finally{client.close();}
