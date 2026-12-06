import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {chmod,copyFile,mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {basename,dirname,join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [prototypeInput,releaseInput,proofParent]=process.argv.slice(2);
assert(prototypeInput&&releaseInput&&proofParent);
const root=process.cwd(),load=(path:string)=>import(pathToFileURL(join(root,path)).href);
const framework="🧰️framework/🔨️modules/",modules="🧰️framework/🛍️products/🦑️repo/🔨️modules/";
const routing=await load(framework+"🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const native=await load(modules+"💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs");
const {resolveMcpBin}=await load(modules+"📚️library/🚨️policy/🖥️cli/🟦️.ts");
const proofPath=pathToFileURL(join(root,modules,"📚️library/🧪️testing/📦️installed-frontend/🟦️.ts")).href;
const hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
const scratch=await mkdtemp(join(proofParent,"ri-")),home=join(scratch,"h"),app=join(scratch,"a"),workspace=join(scratch,"w");
const {hostCapacityDirectoryV1}=await load(framework+"🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts");
const entries={SEMIO_HOST_CAPACITY_DIRECTORY:hostCapacityDirectoryV1(),HOME:home,USERPROFILE:home,LOCALAPPDATA:app,REPO_MCP_BIN:undefined,REPO_CLI_BIN:undefined};
const prior=Object.fromEntries(Object.keys(entries).map(name=>[name,process.env[name]]));
function setEnv(values:Record<string,string|undefined>){for(const [name,value] of Object.entries(values)){if(value===undefined)delete process.env[name];else process.env[name]=value;}}
try{
 await Promise.all([home,app,workspace].map(path=>mkdir(path)));
 setEnv(entries);
 const planned=native.nativeRepoLayoutV1(process.platform,home,app),output=resolveMcpBin(workspace,"release"),prototype=resolveMcpBin(workspace,"prototype");
 for(const [input,target] of [[prototypeInput,prototype],[releaseInput,output]]){
  await mkdir(dirname(target),{recursive:true});await copyFile(resolve(input),target);
  if(process.platform!=="win32")await chmod(target,0o755);
 }
 const receipts=join(dirname(output),"release-source.json"),payload=await readFile(output),binaryDigest=hash(payload);
 assert.notEqual(hash(await readFile(prototype)),binaryDigest);
 function receipt(label:string){return JSON.stringify({version:1,source:hash(label),lock:hash(label+" lock"),configuration:hash(label+" config"),toolchain:hash(label+" toolchain"),
  toolchainIdentity:hash(label+" identity"),recipe:hash(label+" recipe"),plan:hash(label+" plan"),observation:hash(label+" observation"),
  binary:{name:basename(output),sha256:binaryDigest,bytes:payload.length}})+"\n";}
 const a=receipt("snapshot A"),b=receipt("snapshot B"),pointer=join(planned.root,"current.json"),marker=join(planned.root,"dispatch-native.json");
 const active=async()=>JSON.parse(await readFile(pointer,"utf8"));
 const envelope=routing.createScriptProcessEnvelope({version:1,owner:"test:installed-release-custody",maximumElapsedMilliseconds:45000},{},Date.now());
 await routing.withScriptProcessEnvelope(envelope,async original=>{
  const control=routing.createIssuedResourceControlV1(original,"test:installed-release-native",0);
  const run=async(program:string,args:string[])=>{
   const child=Bun.spawn([program,...args],{cwd:workspace,env:routing.scriptResourceProcessEnvironmentV1(control,routing.scriptInvocationEnvironment(original,process.env)),signal:control.signal,stdout:"pipe",stderr:"pipe"});
   const [status,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);return {status,stdout,stderr};
  };
  const proof=(override=false)=>run(process.execPath,["-e",`const r=await import(${JSON.stringify(pathToFileURL(join(root,framework,"🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")).href)}); const m=await import(${JSON.stringify(proofPath)}); if(${override})process.env.REPO_MCP_BIN="unused-consumer-override"; await r.receiveScriptProcessInvocation(process.env,async original=>{const proof=await m.captureInstalledFrontendProofV1(process.cwd(),r.createIssuedResourceControlV1(original,"test:installed-source-proof",0),{...process.env,SEMIO_BUILD_MODE:"release"});console.log(JSON.stringify({receiptDigest:proof.releaseReceipt?.digest,dispatcher:proof.dispatcher.path}));});`]);
  const publish=async(source:string,mode:string,receiptDigest?:string)=>run(source,["--semio-publish-installation",hash(await readFile(source)),mode,...receiptDigest?[receiptDigest]:[]]);
  const old=await publish(prototype,"prototype");assert.equal(old.status,0,old.stderr);
  const oldGeneration=await active();
  assert.equal(native.verifiedNativeRepoV1({platform:process.platform,home,localAppData:app}),planned.executable);
  assert.equal(hash(await readFile(planned.executable)),hash(await readFile(prototype)));
  await writeFile(pointer,JSON.stringify({...oldGeneration,mode:"release"}));
  const mislabeled=await run(planned.executable,[]);assert.notEqual(mislabeled.status,0);
  assert.match(mislabeled.stderr,/release activation mode/i);
  const unboundProof=await proof();assert.notEqual(unboundProof.status,0);assert.match(unboundProof.stderr,/release activation mode/i);
  assert.equal(native.verifiedNativeRepoV1({platform:process.platform,home,localAppData:app}),"");
  await writeFile(receipts,a);
  const first=await publish(output,"release",hash(a));assert.equal(first.status,0,first.stderr);
  const firstGeneration=await active();assert.notEqual(firstGeneration.generation,oldGeneration.generation);
  assert.equal(hash(await readFile(planned.executable)),binaryDigest);
  assert.equal(JSON.parse(await readFile(marker,"utf8")).generation,firstGeneration.generation);
  await assert.rejects(readFile(join(planned.root,"dispatch-pending.json")),{code:"ENOENT"});
  const firstPath=join(planned.root,"g",firstGeneration.generation,"release-source.json");
  assert.equal(await readFile(firstPath,"utf8"),a);
  await writeFile(receipts,b);
  const overridden=await proof(true);assert.notEqual(overridden.status,0);assert.match(overridden.stderr,/without binary overrides/);
  const firstProof=await proof();assert.equal(firstProof.status,0,firstProof.stderr);
  assert.equal(JSON.parse(firstProof.stdout).receiptDigest,hash(a));assert.equal(JSON.parse(firstProof.stdout).dispatcher,planned.executable);
  assert.equal(native.verifiedNativeRepoV1({platform:process.platform,home,localAppData:app}),planned.executable);
  const refused=await publish(output,"release",hash(a));assert.notEqual(refused.status,0);assert.deepEqual(await active(),firstGeneration);
  const second=await publish(output,"release",hash(b));assert.equal(second.status,0,second.stderr);
  const secondGeneration=await active();assert.notEqual(secondGeneration.generation,firstGeneration.generation);
  const secondPath=join(planned.root,"g",secondGeneration.generation,"release-source.json");
  assert.equal(await readFile(secondPath,"utf8"),b);assert.equal(await readFile(firstPath,"utf8"),a);
  await rm(receipts);
  const retained=await proof();assert.equal(retained.status,0,retained.stderr);
  assert.equal(JSON.parse(retained.stdout).receiptDigest,hash(b));
  assert.equal(native.verifiedNativeRepoV1({platform:process.platform,home,localAppData:app}),planned.executable);
  const selected=join(planned.root,"g",secondGeneration.generation,basename(output));
  const args=["--lang=en","--version"];
  const expected=await run(selected,args),launched=await run(planned.executable,args);
  assert.equal(expected.status,0,expected.stderr);assert.ok(expected.stdout.trim());assert.deepEqual(launched,expected);
  assert.deepEqual(await active(),secondGeneration);
  await writeFile(secondPath,a);
  assert.throws(()=>native.verifiedNativeRepoV1({platform:process.platform,home,localAppData:app}),/release source digest/);
  assert.notEqual((await proof()).status,0);
 });
 console.log("PASS native dispatcher promotion, two same-binary release generations, mutable staging independence and archived-byte refusal");
}finally{
 setEnv(prior);
 await rm(scratch,{recursive:true,force:true});
}
