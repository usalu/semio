/** 🧭️ Proves an enrolled checkout start, replacement subscription and exact-operation cancellation. */
import assert from "node:assert/strict";
import {mkdtempSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const ticket=fileURLToPath(new URL(".",import.meta.url)),root=resolve(ticket,"../../../../../../..");
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const source=path=>import(pathToFileURL(join(build,path)).href);
const execution=path=>source("🌐️remote-execution/"+path);
const {loadFleetSignerV1}=await source("🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts");
const {resolveRemoteExecutionEndpointV1}=await execution("🧭️endpoint/🟦️.ts");
const {offloadCheckoutTestV1}=await execution("🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts");
const {fleetCheckoutReplicaV1}=await execution("🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts");
const {remoteExecutionCancelV1}=await execution("⌨️command/🟦️.ts");
const {connectGrpcV1}=await execution("📡️wire/🚪️grpc/🟦️.ts");
const {decodeProtobufV1,REAPI_V1}=await execution("📡️wire/📦️protobuf/🟦️.ts");
const stages=["UNKNOWN","CACHE_CHECK","QUEUED","EXECUTING","COMPLETED"],service="build.bazel.remote.execution.v2.Execution";
const worker=process.argv[2]??"g1-m06",platform="darwin-arm64",queuedAllowance=Number(process.argv[3]??30000),binary=process.argv[4];
assert.ok(Number.isInteger(queuedAllowance)&&queuedAllowance>=0&&queuedAllowance<=50000);
const environment={...process.env,SEMIO_WORKSPACE_ROOT:root,SEMIO_LANGUAGE:"en"};
for(const name of ["SEMIO_REMOTE_EXECUTION_ENDPOINT","SEMIO_REMOTE_EXECUTION_SCHEDULER","SEMIO_REMOTE_EXECUTION_WORKER_TOKEN","SEMIO_REMOTE_CACHE_ENDPOINT","SEMIO_REMOTE_CACHE_TOKEN"])delete environment[name];
assert.ok(loadFleetSignerV1(root,"submit"));
assert.equal(resolveRemoteExecutionEndpointV1({root,environment})?.endpointFrom,"fleet-facts");
assert.ok((await fleetCheckoutReplicaV1(root).peers(platform,AbortSignal.timeout(15_000),worker)).includes(worker));
const memoRoot=mkdtempSync(join(ticket,"🗑️generated","ar-")),observations=[],started=performance.now();
const file="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⏱️profile/🧪️tests/🟦️.ts";
const record=(event,facts={})=>{
 const row={event,ms:Math.round(performance.now()-started),...facts};
 observations.push(row);console.error(JSON.stringify(row));
};
const operationName=/^operations\/([0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12})$/u;
async function publicCancel(binary,id,signal){
 const childEnvironment={...environment,SEMIO_REPO_PROFILE:"1"};
 for(const name of ["SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_BUILD_MODE","SEMIO_REPO_SEAL","SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID"])delete childEnvironment[name];
 const child=Bun.spawn([binary,"--repo",root,"--lang=en","remote-execution","cancel",id],{cwd:root,env:childEnvironment,stdin:"ignore",stdout:"pipe",stderr:"pipe",signal});
 const [exitCode,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
 assert.equal(exitCode,0,stderr);
 assert.match(stderr,/remote-execution\.cancel\.signed/u);
 assert.doesNotMatch(stderr,/source\.capture|door\.runtime|door\.script/u);
 const offset=stdout.indexOf("{\n");assert.ok(offset>=0,stdout);
 return {exitCode,result:JSON.parse(stdout.slice(offset)),profile:stderr};
}

async function bridgeCancel(id,signal){
 const helper=join(build,"🌐️remote-execution/📊️status/🛑️cancellation/🟦️.ts");
 const child=Bun.spawn([process.execPath,helper,id],{cwd:root,env:{...environment,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"},stdin:"ignore",stdout:"pipe",stderr:"pipe",signal});
 const [exitCode,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
 assert.equal(exitCode,0,stderr);
 const wire=JSON.parse(stdout);assert.equal(wire.kind,"reply");assert.equal(wire.status,200);
 return {exitCode,result:{version:1,target:id,cancelled:wire.body.cancelled}};
}

try{
 const result=await offloadCheckoutTestV1({root,memoRoot,environment,file,target:{platform,worker},budgetSeconds:120,retryMilliseconds:0,language:"en",signal:AbortSignal.timeout(180_000),ports:{async execute(request){
  assert.equal(request.token,undefined);
  assert.equal(typeof request.sign,"function");
  const sign=(method,content)=>request.sign(method,content);
  const clients=[0,1,2].map(()=>connectGrpcV1(request.endpoint,{sign}));
  const open=new AbortController(),signal=AbortSignal.any([request.signal,AbortSignal.timeout(60_000)]);
  let name,id,queuedAt;
  const check=(row,stream)=>{
   assert.equal(row.name,name);
   const meta=decodeProtobufV1(REAPI_V1.executeMetadata,row.metadata.value);
   assert.equal(meta.action_digest.hash,request.action.hash);
   assert.equal(Number(meta.action_digest.size_bytes),Number(request.action.size_bytes));
   const stage=stages[meta.stage],status=row.done?decodeProtobufV1(REAPI_V1.executeResponse,row.response.value).status:null;
   record(stream,{name,stage,status});
   return {stage,status};
  };
  try{
   const first=clients[0].stream(service+"/Execute",{instance_name:request.instance,action_digest:request.action,skip_cache_lookup:false},{signal:AbortSignal.any([signal,open.signal])});
   while(true){
    const row=(await first.next()).value;
    assert.ok(row);
    if(!name){name=row.name;id=operationName.exec(name)?.[1];assert.ok(id);}
    const {stage}=check(row,"execute");
    request.onStage?.(stage);
    assert.ok(!row.done,"Expected the signed checkout to reach the worker");
    if(stage==="QUEUED")queuedAt??=performance.now();
    if(stage==="EXECUTING"||stage==="QUEUED"&&performance.now()-queuedAt>=queuedAllowance)break;
   }
   const second=clients[1].stream(service+"/WaitExecution",{name},{signal});
   const observed=(await second.next()).value;
   assert.ok(observed);
   assert.ok(["QUEUED","EXECUTING"].includes(check(observed,"attached").stage));
   open.abort();
   await first.return().catch(()=>{});
   const cancel=binary==="--bridge"?await bridgeCancel(id,signal):binary?await publicCancel(binary,id,signal):await remoteExecutionCancelV1([id],{root,environment,signal,
    progress:async stage=>record("cancel-progress",{stage}),write:line=>console.error(line),spawnWorker:()=>{throw Error("Cancellation cannot start a worker");}});
   record("cancel",{id,exit:cancel.exitCode,receipt:cancel.result,...cancel.profile?{profile:cancel.profile}:{}});
   assert.equal(cancel.exitCode,0);
   assert.equal(cancel.result.cancelled.length,1);
   const item=cancel.result.cancelled[0];
   assert.equal(item.id,id);
   assert.ok(request.action.hash.startsWith(item.action));
   assert.ok(item.stage==="QUEUED"&&item.worker===null||item.stage==="EXECUTING"&&item.worker===worker);
   let terminal;
   for await(const row of second){
    const candidate=check(row,"attached");
    if(row.done){terminal=candidate;break;}
   }
   assert.equal(terminal?.stage,"COMPLETED");
   assert.equal(terminal?.status?.code,1);
   const later=clients[2].stream(service+"/WaitExecution",{name},{signal});
   const again=(await later.next()).value;
   assert.ok(again?.done);
   assert.deepEqual(check(again,"reattached-terminal"),terminal);
   await later.return();
   return {kind:"declined",reason:"cancelled",detail:terminal.status.message};
  }finally{open.abort();for(const client of clients)client.close();}
 }}});
 console.log(JSON.stringify({version:1,worker,platform,result,observations}));
 assert.equal(result.kind,"local");
 assert.equal(result.reason,"cancelled");
 assert.ok(observations.some(row=>row.event==="reattached-terminal"));
}finally{rmSync(memoRoot,{recursive:true,force:true});}
