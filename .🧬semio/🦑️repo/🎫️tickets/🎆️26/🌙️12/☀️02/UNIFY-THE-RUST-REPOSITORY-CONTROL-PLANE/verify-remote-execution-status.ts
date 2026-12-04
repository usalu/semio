import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {createServer} from "node:http2";
import protobuf from "protobufjs";
import {remoteExecutionStatusV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/⌨️command/🟦️.ts";
import {startRemoteExecutionServerV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🖥️server/🟦️.ts";
import {httpRemoteExecutionContentV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗄️content/🟦️.ts";
import {encodeProtobufV1,decodeProtobufV1,REAPI_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/📡️wire/📦️protobuf/🟦️.ts";
import {connectGrpcV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/📡️wire/🚪️grpc/🟦️.ts";
import {createFleetRegistryV1,createFleetVerifierV1,syncFleetIdentityV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {createFleetGateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🛂️gate/🟦️.ts";
import {startRemoteCacheServerV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🟦️.ts";
import {publishFleetCacheFactsV1,setFleetExecutionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📣️publication/🟦️.ts";
import {fleetCacheLocalPathV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/📊️status/🧪️tests/🧫️fixtures/status.json";

const [candidate,area]=process.argv.slice(2);
if(!candidate||!area)throw Error("Candidate and ticket-owned scratch root required");
const root=process.cwd(),scratch=mkdtempSync(join(area,"exec-status-")),state=join(scratch,"m"),store=join(scratch,"store"),cacheRoot=join(scratch,"cas");
process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
const environment:NodeJS.ProcessEnv={...process.env,SEMIO_RUNTIME_CACHE:dirname(dirname(dirname(process.execPath))),SEMIO_TOOL_BUN:process.execPath,SEMIO_REPO_PROFILE:"1"};
for(const name of Object.keys(environment))if(name.startsWith("SEMIO_REMOTE_EXECUTION_")||name.startsWith("SEMIO_REMOTE_CACHE_")||name.startsWith("SEMIO_FLEET_"))delete environment[name];
const method="build.bazel.remote.execution.v2.Capabilities/GetCapabilities",secret="private-status-fixture-token";
const neutral=Buffer.from(fixture.capabilitiesHex,"hex"),encoded=encodeProtobufV1(REAPI_V1.capabilities,fixture.capabilities);
assert.deepEqual(decodeProtobufV1(REAPI_V1.capabilities,neutral),decodeProtobufV1(REAPI_V1.capabilities,encoded));
const oracle=protobuf.parse(`syntax = "proto3";
 message Cache { repeated int32 digest_functions = 1; }
 message Execution { bool exec_enabled = 2; }
 message Version { int32 major = 1; int32 minor = 2; }
 message Capabilities {
  Cache cache_capabilities = 1;
  Execution execution_capabilities = 2;
  Version low_api_version = 4;
  Version high_api_version = 5;
 }`,{keepCase:true}).root.lookupType("Capabilities");
assert.deepEqual(oracle.toObject(oracle.decode(neutral)),fixture.capabilities);
assert.deepEqual(Buffer.from(oracle.encode(oracle.fromObject(fixture.capabilities)).finish()),neutral);
const tim = {retained:[] as number[],public:[] as number[]};
const reduce=(status:Record<string,any>)=>{
 if(status.grpc) status.grpc.probe.milliseconds=0;
 return status;
};
async function retained(args:readonly string[],env:NodeJS.ProcessEnv){
 const start=performance.now();
 const value=await remoteExecutionStatusV1(args,{root,environment:env,signal:AbortSignal.timeout(10000),progress:async()=>{},write:()=>{},spawnWorker:()=>{throw Error("Unexpected worker spawn");}});
 tim.retained.push(performance.now()-start);
 return reduce(value as Record<string,any>);
}
async function publicStatus(args:readonly string[],env:NodeJS.ProcessEnv,local:boolean){
 const start=performance.now();
 const child=Bun.spawn([candidate!,"remote-execution","status",...args],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
 const [stdout,stderr,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
 tim.public.push(performance.now()-start);
 assert.equal(exit,0,stderr);
 assert.ok(stderr.includes("\tcli.native.served\t")&&stderr.includes(local?"\tremote-execution.status.local\t":"\tremote-execution.status.observe\t"),stderr);
 assert.ok(!stdout.includes(secret)&&!stderr.includes(secret));
 return reduce(JSON.parse(stdout));
}
const host="127.0.0.1",options={unmatchedSeconds:30,lingerSeconds:0.05,leaseSeconds:10,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:600,refusalCooldownSeconds:2,sweepMilliseconds:0};
const server=(tokens:{read?:string;worker?:string},gate?:ReturnType<typeof createFleetGateV1>)=>startRemoteExecutionServerV1({host,grpcPort:0,workerPort:0,content:httpRemoteExecutionContentV1({endpoint:"http://127.0.0.1:9"}),cacheUrl:null,tokens,...gate?{gate}:{},maximumMessageBytes:1048576,maximumBatchBytes:1048576,scheduler:options});
try{
 const noEndpoint=await publicStatus([],environment,true);
 assert.deepEqual(noEndpoint,await retained([],environment));
 assert.equal(noEndpoint.configured,false);
 const direct=await server({read:secret,worker:secret});
 try{
  const credentials={...environment,SEMIO_REMOTE_EXECUTION_WORKER_TOKEN:secret,SEMIO_REMOTE_CACHE_SERVER_READ_TOKEN:secret};
  const configured={...credentials,SEMIO_REMOTE_EXECUTION_ENDPOINT:direct.grpcUrl,SEMIO_REMOTE_EXECUTION_SCHEDULER:direct.workerUrl,SEMIO_REMOTE_EXECUTION_PLATFORM:"oracle-arm64",SEMIO_REMOTE_EXECUTION_JOBS:"12",SEMIO_REMOTE_EXECUTION_PROPERTIES:"arch=arm64,colour=red"};
  const expected=await retained([],configured),actual=await publicStatus([],configured,false);
  assert.deepEqual(actual,expected);
  assert.equal(actual.grpc.probe.reachable,true);
  assert.equal(actual.server.version,1);
  const joinOnly=await publicStatus(["--join",direct.workerUrl],credentials,false);
  assert.deepEqual(joinOnly,await retained(["--join",direct.workerUrl],credentials));
  assert.equal(joinOnly.configured,false);
  assert.equal(joinOnly.server.version,1);
 }finally{await direct.stop();}

 mkdirSync(join(state,"f"),{recursive:true});
 mkdirSync(join(store,"v1","origins","g1-m01"),{recursive:true});
 writeFileSync(join(state,"f","machine.json"),JSON.stringify({version:1,originId:"g1-m01",groupId:"g1",storeRoot:store,key:"0".repeat(32)}));
 assert.equal((await syncFleetIdentityV1({root})).error,undefined);
 const cache=await startRemoteCacheServerV1({directory:cacheRoot,host,port:0,maximumBytes:2**25,maximumEntryBytes:2**20,maximumAgeDays:30,defaultInstance:"main",tokens:{},fleet:{storeRoot:store,group:"g1",networks:["127.0.0.0/8"],registryTtlMilliseconds:200}});
 try{
  const registry=createFleetRegistryV1({storeRoot:store,group:"g1"});
  await registry.refresh(true);
  const signed=await server({},createFleetGateV1({home:"g1",networks:["127.0.0.0/8"],verifier:createFleetVerifierV1({registry,audience:"execution",adminOrigin:"g1-server"})}));
  try{
   const anonymous=await fetch(signed.workerUrl+"/status");
   assert.equal(anonymous.status,401);
   await anonymous.body?.cancel();
   const unsigned=connectGrpcV1(signed.grpcUrl);
   try{await assert.rejects(unsigned.unaryBytes(method,{}, {signal:AbortSignal.timeout(1000)},65536));}
   finally{unsigned.close();}
   await publishFleetCacheFactsV1({admin:{role:"admin",originId:"g1-server"},storeRoot:store,directory:cacheRoot,group:"g1",instance:"main",port:Number(new URL(cache.url).port)});
   const port=Number(new URL(signed.grpcUrl).port),execution=signed.grpcUrl.replace(/^grpc/u,"http");
   const facts=await setFleetExecutionV1(store,{origin:"g1-server",port,protocolVersion:1}),now=Date.now();
   const localFacts=fleetCacheLocalPathV1(root);
   assert.equal(dirname(localFacts),join(state,"f"));
   writeFileSync(localFacts,JSON.stringify({version:1,fetchedAtMs:now,checkedAtMs:now,selectedEndpoint:cache.url,candidates:[cache.url],selectedExecution:execution,facts}));
   await Bun.sleep(5050);
   const configured={...environment,SEMIO_REMOTE_EXECUTION_PORTS:`${port},${new URL(signed.workerUrl).port}`};
   for(let round=0;round<4;round++){
    const [first,second]=round%2===0?[()=>retained([],configured),()=>publicStatus([],configured,false)]:[()=>publicStatus([],configured,false),()=>retained([],configured)];
    const wanted=await first(),found=await second();
    assert.deepEqual(found,wanted);
    assert.equal(found.resolution.endpointFrom,"fleet-facts");
    assert.equal(found.resolution.schedulerFrom,"derived");
    assert.equal(found.server.version,1);
    assert.equal(found.grpc.probe.reachable,true);
    assert.equal(found.token,null);
   }
  }finally{await signed.stop();}
 }finally{await cache.stop();}

 const rejectAfterBody=createServer();
 let blocked:(()=>void)|undefined;
 rejectAfterBody.on("stream",stream=>{
  stream.on("data",()=>{});
  stream.on("error",()=>{});
  if(blocked){blocked();return;}
  stream.on("wantTrailers",()=>stream.sendTrailers({"grpc-status":"16","grpc-message":"Unauthenticated"}));
  const header=Buffer.alloc(5);header.writeUInt32BE(neutral.length,1);
  stream.respond({":status":200,"content-type":"application/grpc"},{waitForTrailers:true});
  stream.end(Buffer.concat([header,neutral]));
 });
 await new Promise<void>(resolve=>rejectAfterBody.listen(0,host,resolve));
 try{
  const address=rejectAfterBody.address();
  assert.ok(address&&typeof address!=="string");
  const configured={...environment,SEMIO_REMOTE_EXECUTION_ENDPOINT:`grpc://${host}:${address.port}`,SEMIO_REMOTE_EXECUTION_SCHEDULER:"http://127.0.0.1:9"};
  const report=await publicStatus([],configured,false);
  assert.equal(report.grpc.capabilities,false);
  assert.equal(report.grpc.probe.detail,"Unauthenticated");
  const entered=new Promise<void>(resolve=>{blocked=resolve;});
  const child=Bun.spawn([candidate,"remote-execution","status"],{cwd:root,env:configured,stdout:"pipe",stderr:"pipe"});
  const stdout=new Response(child.stdout).text(),stderr=new Response(child.stderr).text();
  await Promise.race([entered,child.exited.then(exit=>{throw Error(`Cancelled probe exited before opening gRPC: ${exit}`);})]);
  child.kill("SIGINT");
  assert.equal(await child.exited,130,await stderr);
  assert.equal(await stdout,"");
 }finally{await new Promise<void>(resolve=>rejectAfterBody.close(()=>resolve()));}
 console.log(JSON.stringify({candidate:createHash("sha256").update(await Bun.file(candidate).bytes()).digest("hex"),timings:tim}));
}finally{rmSync(scratch,{recursive:true,force:true});}
