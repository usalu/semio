/** 🪟 Exercise the enrolled Windows installation or a supplied PE through one ordinary checkout test. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const root=process.env.SEMIO_WORKSPACE_ROOT;
const modules=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules");
const build=join(modules,"📚️library/🏗️build");
const source=path=>pathToFileURL(join(build,path)).href;
const {loadFleetSignerV1}=await import(source("🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const {resolveRemoteExecutionEndpointV1}=await import(source("🌐️remote-execution/🧭️endpoint/🟦️.ts"));
const {fleetCheckoutReplicaV1}=await import(source("🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts"));
const {offloadCheckoutTestV1}=await import(source("🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts"));

const worker=process.argv[2],artifact=process.argv[3],platform="win32-x64";
assert.ok(worker);
const environment={...process.env,SEMIO_WORKSPACE_ROOT:root};
for(const name of ["SEMIO_REMOTE_EXECUTION_ENDPOINT","SEMIO_REMOTE_EXECUTION_SCHEDULER","SEMIO_REMOTE_CACHE_ENDPOINT","SEMIO_REMOTE_CACHE_TOKEN"])delete environment[name];
assert.ok(loadFleetSignerV1(root,"submit"),"this checkout must hold its enrolled submit key");
assert.equal(resolveRemoteExecutionEndpointV1({root,environment})?.endpointFrom,"fleet-facts");
const replica=fleetCheckoutReplicaV1(root);
assert.ok(replica,"this checkout must hold a replica");
if(!(await replica.peers?.(platform)??[]).includes(worker)){
 console.log(JSON.stringify({kind:"not-ready",worker,platform}));
 process.exit(2);
}

let nativeTest=readFileSync(join(modules,"⌨️cli/🧪️tests/🚪️public-process/🟦️.ts"));
const inputs=[];
if(artifact){
 const executable=readFileSync(artifact);
 assert.equal(executable.subarray(0,2).toString(),"MZ");
 inputs.push(["native-repo-probe.exe",executable]);
}else{
 nativeTest=Buffer.concat([nativeTest,Buffer.from(`
test("the enrolled worker uses its verified native-only installation",async()=>{
 const fs=await import("node:fs"),os=await import("node:os"),url=await import("node:url");
 const entry=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs");
 const {nativeRepoLayoutV1,verifiedNativeRepoV1}=await import(url.pathToFileURL(entry).href);
 const install=nativeRepoLayoutV1("win32",os.homedir(),process.env.LOCALAPPDATA??"");
 const selected=verifiedNativeRepoV1({});
 expect(selected.toLowerCase()).toBe(program!.toLowerCase());
 const activation=JSON.parse(fs.readFileSync(join(install.root,"current.json"),"utf8"));
 const active=join(install.root,"g",activation.generation);
 expect(JSON.parse(fs.readFileSync(join(active,"pair.json"),"utf8")).backend).toBe(null);
 expect(fs.existsSync(join(active,"repo-build.exe"))).toBe(false);
});
`)]);
}
const file="native-repo-probe.test.ts";
const bytes=new Map(),entries=[];
for(const [path,data] of [...inputs,[file,nativeTest]]){
 const after=createHash("sha256").update(data).digest("hex");
 entries.push({path,op:"write",after});
 bytes.set(after,data);
}
const ticket=fileURLToPath(new URL(".",import.meta.url));
const memoRoot=mkdtempSync(join(ticket,"🗑️generated","win-probe-"));
const stop=new AbortController(),cancel=()=>stop.abort();
process.once("SIGINT",cancel);
process.once("SIGTERM",cancel);
try{
 const result=await offloadCheckoutTestV1({root,memoRoot,environment,file,target:{platform,worker},budgetSeconds:60,retryMilliseconds:0,
  language:"en",signal:AbortSignal.any([stop.signal,AbortSignal.timeout(180_000)]),overlay:{value:{entries,gate:{kind:"tests",paths:[file]}},bytes},
  onOutput:piece=>process.stderr.write(piece),onStage:stage=>console.error("checkout test",platform,worker,stage)});
 console.log(JSON.stringify(result));
 process.exitCode=result.kind==="done"&&result.origin===worker&&result.exitCode===0?0:2;
}finally{process.removeListener("SIGINT",cancel);process.removeListener("SIGTERM",cancel);rmSync(memoRoot,{force:true,recursive:true});}
