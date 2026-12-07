/** 🪟 Exercise the enrolled Windows installation or a supplied PE through one ordinary checkout test. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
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
if(!(await replica.peers?.(platform,AbortSignal.timeout(15_000),worker)??[]).includes(worker)){
 console.log(JSON.stringify({kind:"not-ready",worker,platform}));
 process.exit(2);
}

const fixture="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧪️tests/🚪️public-process";
const sealPath=process.env.SEMIO_WINDOWS_RELEASE_SEAL;
const seal=sealPath===undefined?undefined:JSON.parse(readFileSync(sealPath));
const fixtureSource=process.env.SEMIO_WINDOWS_RELEASE_FIXTURE_SOURCE;
assert.ok(fixtureSource===undefined||seal!==undefined,"A substitute fixture location requires exact sealed material hashes");
const hash=data=>createHash("sha256").update(data).digest("hex");
const fixtureBytes=name=>{
 const path=fixture+"/"+name,bytes=readFileSync(join(fixtureSource??seal?.cut??root,path));
 if(seal!==undefined)assert.equal(hash(bytes),seal.materials[path],path+" is not part of the selected release");
 return bytes;
};
let nativeTest=fixtureBytes("🟦️.ts");
const inputs=["mcp-port.json","mcp-dry-run.json"].map(name=>[name,fixtureBytes(name)]);
if(artifact){
 const executable=readFileSync(artifact);
 assert.equal(executable.subarray(0,2).toString(),"MZ");
 const expected=hash(executable);
 if(seal!==undefined){
  const receiptPath=process.env.SEMIO_WINDOWS_RELEASE_SUBJECT;
  assert.ok(receiptPath,"The sealed release requires its matching Windows executable receipt");
  const subject=JSON.parse(readFileSync(receiptPath));
  assert.equal(subject.cut,seal.receipt.digest);
  assert.equal(subject.lock,seal.materials["Cargo.lock"]);
  assert.equal(subject.source.sealSha256,hash(readFileSync(sealPath)));
  assert.equal(subject.target,"x86_64-pc-windows-gnullvm");
  assert.equal(subject.profile,"release");
  assert.equal(subject.binary,resolve(artifact));
  assert.equal(subject.sha256,expected);
  assert.equal(subject.bytes,executable.length);
 }
 console.error(JSON.stringify({kind:"windows-release-subject",source:seal?.receipt.digest,sha256:expected,bytes:executable.length,worker}));
 inputs.push(["native-repo-probe.exe",executable]);
 nativeTest=Buffer.concat([nativeTest,Buffer.from(`
test("the enrolled worker executes the supplied release bytes",async()=>{
 const fs=await import("node:fs"),hash=await import("node:crypto");
 expect(process.platform).toBe("win32");
 expect(process.arch).toBe("x64");
 expect(program).toBe(delivered);
 expect(hash.createHash("sha256").update(fs.readFileSync(delivered)).digest("hex")).toBe(${JSON.stringify(expected)});
});
`)]);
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
 const after=hash(data);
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
