import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const ticket=fileURLToPath(new URL(".",import.meta.url));
const root=resolve(ticket,"../../../../../../..");
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const source=path=>pathToFileURL(join(build,path)).href;
const {loadFleetSignerV1}=await import(source("🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const {resolveRemoteExecutionEndpointV1}=await import(source("🌐️remote-execution/🧭️endpoint/🟦️.ts"));
const {fleetCheckoutReplicaV1}=await import(source("🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts"));
const {offloadCheckoutTestV1}=await import(source("🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts"));
const worker=process.argv[2],platform=process.argv[3];
assert.match(worker,/^[a-zA-Z0-9._-]{1,64}$/u);
assert.ok(["darwin-arm64","linux-arm64","win32-x64"].includes(platform));
const environment={...process.env,SEMIO_WORKSPACE_ROOT:root};
for (const name of ["SEMIO_REMOTE_EXECUTION_ENDPOINT","SEMIO_REMOTE_EXECUTION_SCHEDULER","SEMIO_REMOTE_CACHE_ENDPOINT","SEMIO_REMOTE_CACHE_TOKEN",
  "SEMIO_FLEET_NATIVE_READER","SEMIO_TOOL_REPO"])delete environment[name];
assert.ok(loadFleetSignerV1(root,"submit"));
assert.equal(resolveRemoteExecutionEndpointV1({root,environment})?.endpointFrom,"fleet-facts");
const replica=fleetCheckoutReplicaV1(root);
const eligible=(await replica?.peers?.(platform,AbortSignal.timeout(15_000),worker)??[]).includes(worker);
if(!eligible){
  console.log(JSON.stringify({version:1,worker,platform,eligible}));
  process.exit(2);
}
const file="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⏱️profile/🧪️tests/🟦️.ts";
const hash=()=>createHash("sha256").update(readFileSync(join(root,file))).digest("hex");
const fileSha256=hash(),memoRoot=mkdtempSync(join(ticket,"🗑️generated","af-"));
const stop=new AbortController(),cancel=()=>stop.abort();
process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
const stages=[],start=performance.now();
try{
 const result=await offloadCheckoutTestV1({root,memoRoot,environment,file,target:{platform,worker},budgetSeconds:120,
  retryMilliseconds:0,language:"en",signal:AbortSignal.any([stop.signal,AbortSignal.timeout(180_000)]),
  onOutput:piece=>process.stderr.write(piece),
  onStage:stage=>{stages.push({stage,ms:Math.round(performance.now()-start)});console.error("checkout test",worker,stage);}});
 assert.equal(hash(),fileSha256);
 console.log(JSON.stringify({version:1,worker,platform,eligible,file,fileSha256,stages,result}));
 process.exitCode=result.kind==="done"&&result.origin===worker&&result.exitCode===0?0:2;
}finally{process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel);rmSync(memoRoot,{force:true,recursive:true});}
