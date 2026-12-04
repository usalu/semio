import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {startRemoteCacheServerV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🟦️.ts";
import {publishFleetCacheFactsV1,setFleetExecutionV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📣️publication/🟦️.ts";
import {refreshFleetCacheFactsV1,remoteCacheFetchV1,resolveRemoteCacheV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
import {readNativeKeyComparisonV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📝️worker-report/🔑️keys/🟦️.ts";
import {readKeyComparisonV1,readKeySampleBodyV1, type KeySamplesRefV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🔑️key-samples/🟦️.ts";
import {repoProfileV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⏱️profile/🟨️.mjs";
import {runFleetCliV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/🟦️.ts";
import {startRemoteExecutionServerV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🖥️server/🟦️.ts";
import {httpRemoteExecutionContentV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗄️content/🟦️.ts";
import {createFleetRegistryV1,createFleetVerifierV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {createFleetGateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🛂️gate/🟦️.ts";

const [artifact,baseline,candidate,count="2",mode="buffered"]=process.argv.slice(2);
if(!artifact||!baseline||!candidate||!existsSync(baseline)||!existsSync(candidate))throw Error("Replay paths required");
if(!["buffered","signed-fetch","adaptive-signed-fetch","command"].includes(mode))throw Error("Unknown replay measurement mode");
if(mode==="adaptive-signed-fetch"||mode==="command")process.env.SEMIO_REPO_PROFILE="1";
const origins=Number(count);
if(!Number.isSafeInteger(origins)||origins<2||origins>16)throw Error("Replay origin count must be between 2 and 16");
const scratch=mkdtempSync(join(artifact,"fk-")),directory=(name:string)=>join(scratch,name);
const root=directory("cli"),store=directory("sto"),cache=directory("cas");
mkdirSync(join(root,".cache","f"),{recursive:true});
mkdirSync(join(store,"v1","origins","g1-m01"),{recursive:true});
writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-m01",groupId:"g1",storeRoot:store,key:"k"}));
const server=await startRemoteCacheServerV1({directory:cache,host:"127.0.0.1",port:0,maximumBytes:2**26,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"semio",tokens:{},validation:"off",fleet:{storeRoot:store,group:"g1",networks:["10.77.0.0/16"],registryTtlMilliseconds:200}});
const sha=(body:string|Uint8Array)=>createHash("sha256").update(body).digest("hex");
const canonical=(node:any):string=>JSON.stringify(node,(_,value)=>value!==null&&typeof value==="object"&&!Array.isArray(value)?Object.fromEntries(Object.keys(value).sort().map(key=>[key,value[key]])):value);
try{
 await publishFleetCacheFactsV1({admin:{role:"admin",originId:"g1-server"},storeRoot:store,directory:cache,group:"g1",instance:"semio",port:Number(new URL(server.url).port),now:Date.now()});
 writeFileSync(join(root,".cache","f","last-good.json"),JSON.stringify({"g1-server/cache":server.url}));
 await refreshFleetCacheFactsV1({root,force:true,probeMilliseconds:300});
 const environment={SEMIO_WORKSPACE_ROOT:root},resolved=resolveRemoteCacheV1(environment,{root})!;
 const signed=remoteCacheFetchV1({...environment,...resolved.environment},{root});
 const refs:Record<string,KeySamplesRefV1>={},bodies=new Map<string,Uint8Array>();
 for(let origin=0;origin<origins;origin++){
  const samples=Array.from({length:400},(_,index)=>({
   crate:"sample-unit-"+String(index).padStart(3,"0"),slot:sha(String(index)),atMs:1793000000000,
   components:Object.fromEntries(Array.from({length:59},(_,key)=>["feature"+key,sha(index+"-"+key+(index%19===0&&key===13?"-"+origin:"")).slice(0,27)]))
  }));
  const body=new TextEncoder().encode(JSON.stringify({version:1,atMs:1793000000000,samples})),blob=sha(body),url=server.url+"/semio/cas/"+blob;
  if(body.byteLength>1048576||body.byteLength<950000)throw Error("Benchmark sample outside target range "+body.byteLength);
  if((await fetch(url)).status!==401)throw Error("Private server accepted unsigned data request");
  const pushed=await signed(url,{method:"PUT",body});await pushed.body?.cancel();
  if(pushed.status!==200)throw Error("Signed PUT refused: "+pushed.status);
  const control=AbortSignal.timeout(3000),loaded=await readKeySampleBodyV1(await signed(url,{signal:control}),control);
  if(loaded===undefined||sha(loaded)!==blob)throw Error("Signed GET did not return exact bytes");
  refs["g1-m0"+(origin+1)]={blob,count:400,atMs:1793000000000};
  bodies.set(blob,loaded);
  if(origin===0)writeFileSync(join(artifact,"key-heavy.json"),loaded);
 }
 const fetches=new Map<string,number>();
 const get=async(blob:string)=>{
  fetches.set(blob,(fetches.get(blob)??0)+1);
  if(mode==="buffered")return bodies.get(blob);
  const control=AbortSignal.timeout(3000);
  return readKeySampleBodyV1(await signed(server.url+"/semio/cas/"+blob,{signal:control}),control);
 };
 const retained=()=>readKeyComparisonV1(refs,get);
 const rust=(executable:string,adaptive=false)=>readNativeKeyComparisonV1({executable,root,nowMs:Date.now(),signal:AbortSignal.timeout(4000),adaptive},refs,get);
 const expected=await retained();
 if(expected?.origins!==origins||expected.units!==400||expected.diffs.length!==22)throw Error("Unexpected reference fixture");
 const key=canonical(expected);
 if(mode==="command"){
  const now=Date.now(),registry=createFleetRegistryV1({storeRoot:store,group:"g1"});
  await registry.refresh(true);
  const gate=createFleetGateV1({home:"g1",networks:["127.0.0.0/8"],verifier:createFleetVerifierV1({registry,audience:"execution",adminOrigin:"g1-server"})});
  const scheduler=await startRemoteExecutionServerV1({host:"127.0.0.1",grpcPort:0,workerPort:0,content:httpRemoteExecutionContentV1({endpoint:server.url}),cacheUrl:server.url,tokens:{},gate,maximumMessageBytes:1048576,maximumBatchBytes:1048576,scheduler:{unmatchedSeconds:30,lingerSeconds:0.05,leaseSeconds:10,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:600,refusalCooldownSeconds:2,sweepMilliseconds:0,now:()=>now}});
  try{
   await setFleetExecutionV1(store,{origin:"g1-server",port:Number(new URL(scheduler.grpcUrl).port),protocolVersion:1});
   writeFileSync(join(root,".cache","f","last-good.json"),JSON.stringify({"g1-server/cache":server.url,"g1-server/execution":scheduler.grpcUrl.replace(/^grpc/u,"http")}));
   await refreshFleetCacheFactsV1({root,force:true,probeMilliseconds:300});
   await Bun.sleep(5050);
   if((await fetch(scheduler.workerUrl+"/v1/fleet/load")).status!==401)throw Error("Unsigned scheduler request accepted");
   const platform={key:"macos-arm64-aaaaaaaaaaaaaaaa",os:"macos",arch:"arm64",toolchain:"aaaaaaaaaaaaaaaa",target:"aarch64-apple-darwin"} as const;
   for(const [origin,keySamples] of Object.entries(refs))scheduler.scheduler.acceptLoad({version:1,origin,platform,capacity:{cores:8,memoryMegabytes:16384},running:0,queued:0,pressure:"normal",freeMegabytes:12000,load:1,headroom:true,wallMs:now,worker:{state:"idle",concurrency:4,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0},keySamples}});
   const resolved={...environment,SEMIO_REMOTE_EXECUTION_ENDPOINT:scheduler.grpcUrl,SEMIO_REMOTE_EXECUTION_SCHEDULER:scheduler.workerUrl};
   async function run(native:boolean){
    const lines:string[]=[],refusals:string[]=[],start=performance.now();
    const exit=await runFleetCliV1(root,["status","--section=fleet","--json","--lang=en"],native?{...resolved,SEMIO_FLEET_NATIVE_READER:candidate,SEMIO_FLEET_NATIVE_KEYS:"adaptive"}:resolved,line=>lines.push(line),{now:()=>now,refuse:line=>refusals.push(line)});
    if(exit!==0||refusals.length!==0||lines.length!==1)throw Error("Command failed: "+JSON.stringify({exit,refusals,lines}));
    const document=JSON.parse(lines[0]!);
    if(canonical(document.sections.fleet.keys)!==key)throw Error("Command's key comparison differs from signed replay");
    return performance.now()-start;
   }
   const retained:number[]=[],adaptive:number[]=[];
   for(let round=0;round<12;round++)for(const native of round%2===0?[false,true]:[true,false]){
    const elapsed=await run(native);
    if(round>=2)(native?adaptive:retained).push(elapsed);
   }
   const accepted=repoProfileV1().summary().rows.filter(row=>row.phase==="tool.fleet.fleet.native-keys.accepted").length;
   if(accepted!==(origins>=6?12:0))throw Error("Unexpected native acceptance count "+accepted);
   console.log(JSON.stringify({mode,accepted,origins,units:expected.units,diffs:expected.diffs.length,projectionSha256:sha(key),retained,adaptive}));
  }finally{await scheduler.stop();}
  process.exitCode=0;
 }else{
 const length=(size:number)=>{const word=Buffer.alloc(4);word.writeUInt32BE(size);return word;};
 const header=Buffer.from(JSON.stringify({version:1,refs:Object.entries(refs).map(([origin,{blob}])=>({origin,blob}))}));
 const wire=Buffer.concat([length(header.byteLength),header,...[...bodies].flatMap(([blob,body])=>[length(body.byteLength),Buffer.from(blob),Buffer.from(body)]),length(0)]);
 for(const executable of [baseline,candidate]){
  const child=Bun.spawn([executable,"--read-fleet","key-samples",root,String(Date.now())],{stdin:wire,stdout:"pipe",stderr:"pipe"});
  const [lines,stderr,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
  const frames=lines.trim().split("\n").filter(Boolean).map(line=>JSON.parse(line));
  if(exit!==0||stderr!==""||canonical(frames)!==canonical([{type:"keys",comparison:expected},{type:"complete",complete:true}]))throw Error("Focused worker refused the signed replay");
 }
 const phases:Record<string,number[]>={retained:[],baseline:[],candidate:[]};
 const runs={retained,baseline:()=>rust(baseline),candidate:()=>rust(candidate,mode==="adaptive-signed-fetch")};
 for(let round=0;round<12;round++){
  const order=Object.keys(runs) as (keyof typeof runs)[];
  for(let turn=0;turn<order.length;turn++){
   fetches.clear();
   const name=order[(turn+round)%order.length]!,start=performance.now();
   const result=await runs[name]();
   const elapsed=performance.now()-start;
   if(canonical(result)!==key)throw Error(name+" replay differed");
   if(fetches.size!==bodies.size||[...fetches.values()].some(count=>count!==1))throw Error("Repeated or missing distinct body observation");
   if(round>1)phases[name]!.push(elapsed);
  }
 }
 const accepted=repoProfileV1().summary().rows.filter(row=>row.phase==="tool.fleet.fleet.native-keys.accepted").length;
 if(mode==="adaptive-signed-fetch"&&accepted!==(origins>=6?24:12))throw Error("Unexpected native acceptance count "+accepted);
 console.log(JSON.stringify({mode,accepted,bytes:[...bodies.values()].map(body=>body.length),observedDigests:[...bodies.keys()],projectionSha256:sha(key),origins:expected.origins,units:expected.units,diffs:expected.diffs.length,phases}));
 }
}finally{await server.stop();rmSync(scratch,{recursive:true,force:true});}
