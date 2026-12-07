/** 🪟 Submit the retained all-native PE subjects to a signed ready Windows checkout worker. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const root=process.env.SEMIO_WORKSPACE_ROOT;
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const source=path=>pathToFileURL(join(build,path)).href;
const {loadFleetSignerV1}=await import(source("🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const {resolveRemoteExecutionEndpointV1}=await import(source("🌐️remote-execution/🧭️endpoint/🟦️.ts"));
const {fleetCheckoutReplicaV1}=await import(source("🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts"));
const {offloadCheckoutTestV1}=await import(source("🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts"));
const worker=process.argv[2],platform="win32-x64";
assert.ok(worker);
const environment={...process.env,SEMIO_WORKSPACE_ROOT:root};
for(const name of ["SEMIO_REMOTE_EXECUTION_ENDPOINT","SEMIO_REMOTE_EXECUTION_SCHEDULER","SEMIO_REMOTE_CACHE_ENDPOINT","SEMIO_REMOTE_CACHE_TOKEN"])delete environment[name];
assert.ok(loadFleetSignerV1(root,"submit"));
assert.equal(resolveRemoteExecutionEndpointV1({root,environment})?.endpointFrom,"fleet-facts");
const replica=fleetCheckoutReplicaV1(root);
if(!(await replica?.peers?.(platform,AbortSignal.timeout(15_000),worker)??[]).includes(worker)){
 console.log(JSON.stringify({kind:"not-ready",worker,platform}));
 process.exit(2);
}
const ticket=fileURLToPath(new URL(".",import.meta.url));
const file="native-conpty-probe.test.ts",hash=data=>createHash("sha256").update(data).digest("hex");
const hashes={
 "semio.exe":"e8f508ef9b7c98e2c3ee64c29fa2701631a78272248c4935934e237829263372",
 "repo.exe":"9195a0f55753ac7876275ede65c2989d220cb3b2a3764c73e655abd14324ef4a",
 "journeys.exe":"8fa824c60c37b6f42c75b3179afe72f0eb51f8b77bbd3382d53a0e1a1dd3c269"
};
const payloads=[[file,readFileSync(join(ticket,file))],["win-pty/hashes.json",Buffer.from(JSON.stringify(hashes))]];
for(const [name,digest] of Object.entries(hashes)){
 const bytes=readFileSync(join(ticket,"🗑️generated/dashboard-win-verified",name));
 assert.equal(hash(bytes),digest,name);
 payloads.push(["win-pty/"+name,bytes]);
}
const bytes=new Map(),entries=[];
for(const [path,data] of payloads){const after=hash(data); entries.push({path,op:"write",after}); bytes.set(after,data);}
const memoRoot=mkdtempSync(join(ticket,"🗑️generated","win-pty-"));
const stop=new AbortController(),cancel=()=>stop.abort();
process.once("SIGINT",cancel); process.once("SIGTERM",cancel);
try{
 const result=await offloadCheckoutTestV1({root,memoRoot,environment,file,target:{platform,worker},budgetSeconds:145,retryMilliseconds:0,
  language:"en",signal:AbortSignal.any([stop.signal,AbortSignal.timeout(300_000)]),overlay:{value:{entries,gate:{kind:"tests",paths:[file]}},bytes},
  onOutput:piece=>process.stderr.write(piece),onStage:stage=>console.error("checkout test",platform,worker,stage)});
 console.log(JSON.stringify(result));
 process.exitCode=result.kind==="done"&&result.origin===worker&&result.exitCode===0?0:2;
}finally{process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel);rmSync(memoRoot,{force:true,recursive:true});}
