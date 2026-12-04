/** 🪪 Read the enrolled fleet capability with this checkout's own signer. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.env.SEMIO_WORKSPACE_ROOT;
const sources=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const source=path=>pathToFileURL(join(sources,path)).href;
const {loadFleetSignerV1,fleetHeadersV1,readFleetMachineV1}=await import(source("🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const {resolveRemoteExecutionEndpointV1}=await import(source("🌐️remote-execution/🧭️endpoint/🟦️.ts"));
const {connectGrpcV1}=await import(source("🌐️remote-execution/📡️wire/🚪️grpc/🟦️.ts"));

const {collectReadyWorkersV1}=await import(source("🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🟦️.ts"));
const {fleetCheckoutReplicaV1}=await import(source("🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts"));
const {readyRepoBinaryV1}=await import(source("🌐️remote-execution/🛰️sidecar/🚦️ready/🔎️repo/🟦️.ts"));
const {homedir}=await import("node:os");
const replica=fleetCheckoutReplicaV1(root);
try{
 const ready=await replica?.peers?.("win32-x64");
 console.log(JSON.stringify({readyWindowsWorkers:ready??[]}));
}catch(error){console.log(JSON.stringify({readyWindowsWorkers:null,detail:error.message}));}
const store=readFleetMachineV1(root)?.storeRoot,executable=readyRepoBinaryV1(homedir());
const {storeGateV1}=await import(pathToFileURL(join(root,"🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts")).href);
if(store)await storeGateV1.settle(store);
const rows=store&&executable&&storeGateV1.open(store)?await collectReadyWorkersV1({store,executable,origin:"g1-m05",nowMs:Date.now(),signal:AbortSignal.timeout(5000),publish:()=>{}}):undefined;
const windows=rows?.filter(row=>row.origin==="g1-m05"||row.platform?.startsWith("win32-")).map(({origin,platform,liveness,stage,stageIndex,stageCount,attempts,recordAgeSeconds,recent})=>({origin,platform,liveness,stage,stageIndex,stageCount,attempts,recordAgeSeconds,recent}))??null;
console.log(JSON.stringify({windows}));

const signed=loadFleetSignerV1(root,"submit")!==undefined;
const published=resolveRemoteExecutionEndpointV1({root,environment:{}});
if(!signed||published?.endpoint===undefined||published.endpointFrom!=="fleet-facts"){
 console.log(JSON.stringify({localSubmitSigner:signed,publishedEndpoint:published?.endpointFrom??null}));
 process.exit();
}
const {execFile}=await import("node:child_process");
const {promisify}=await import("node:util");
if(executable){
 try{
  const {stdout}=await promisify(execFile)(executable,["remote-execution","status","--lang=en"],{cwd:root,timeout:15000,maxBuffer:2**20});
  const report=JSON.parse(stdout);
  if(report.resolution?.endpointFrom!=="fleet-facts")throw Error("fleet endpoint required");
  const registered=report.server?.workers?.filter(row=>row.properties.some(p=>p.name==="OSFamily"&&p.value==="windows"));
  console.log(JSON.stringify({schedulerWindowsWorkers:registered?.map(row=>({origin:row.origin,slots:row.concurrency,running:row.running,
   draining:row.draining===true,checkoutTest:row.properties.some(p=>p.name==="semio-checkout-test"&&p.value==="1")}))??null}));
 }catch{console.log(JSON.stringify({schedulerWindowsWorkers:null}));}
}
const client=connectGrpcV1(published.endpoint,{sign:(method,content)=>fleetHeadersV1(root,"submit","execution","POST",`http://x/${method}`,content)});
try{
 const caps=await client.unary("build.bazel.remote.execution.v2.Capabilities/GetCapabilities",{},{timeoutMilliseconds:5000});
 console.log(JSON.stringify({localSubmitSigner:true,publishedEndpoint:published.endpointFrom,signedCapabilities:true,executionAdvertised:caps.execution_capabilities?.exec_enabled===true}));
}catch(error){
 console.log(JSON.stringify({localSubmitSigner:true,publishedEndpoint:published.endpointFrom,signedCapabilities:false,status:error.code??null,detail:error.message}));
}finally{client.close();}
