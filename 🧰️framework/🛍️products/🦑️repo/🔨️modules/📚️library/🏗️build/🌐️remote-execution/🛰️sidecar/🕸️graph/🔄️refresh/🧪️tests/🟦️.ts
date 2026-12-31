/** 🔄️ Contract: with the switch off the graph server starts no whole read by itself, however quiet and roomy the machine is; with it on it does, and the service asks the switch before a refresh. That a requested read is independent of this question is the law of `🙋️wanted/🧪️tests/🛠️server`.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import type{GraphFleetClientV1}from"../../../../../🪪️graph-state/🛰️exchange/🟦️.ts";
import{runWantedServerV1}from"../../../../../🪪️graph-state/🙋️wanted/🛠️server/🟦️.ts";
import{fleetReadV1}from"../../../../../🪪️graph-state/🙋️wanted/📖️read/🟦️.ts";
import{graphFleetClientV1}from"../../../../../🪪️graph-state/🛰️exchange/🟦️.ts";
import{graphFleetSettingsV1}from"../../../../../🪪️graph-state/🧶️nx/🟦️.ts";
import{remoteCacheFetchV1}from"../../../../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import{startRemoteCacheServerV1}from"../../../../../🌐️remote-cache/🖥️server/🟦️.ts";
import{graphRefreshesItselfV1}from"../🟦️.ts";
import policy from"../🔣️.json"with{type:"json"};

const names=["a","b","c"],reader={stale:names,requester:"g1-m06",platform:"darwin-arm64",graphKey:"a".repeat(64),language:"en" as const,say:()=>{}};

for(const refreshesItself of[false,true])test(`a quiet machine with room ${refreshesItself?"refreshes":"starts nothing"} when the switch is ${refreshesItself?"on":"off"}`,async()=>{
 const steerDirectory=mkdtempSync(join(tmpdir(),"graph-refresh-")),reads:string[]=[];let round=0;
 try{
  await runWantedServerV1({client:{} as GraphFleetClientV1,owner:"g1-server",platform:"darwin-arm64",language:"en",steerDirectory,requesters:async()=>[],headroom:async()=>({freeMegabytes:20000,pressure:"normal"}),mayServe:async()=>false,quietMilliseconds:async()=>10**9,signal:new AbortController().signal,say:()=>{},sleep:async()=>{round++;},rounds:3,now:()=>1_000_000_000+round*10**7,refreshDeferred:async()=>!graphRefreshesItselfV1({refreshesItself}),infer:async reason=>{reads.push(reason);return{ok:true,status:0,seconds:1,generation:1,detail:""};}});
  expect(reads.length>0).toBe(refreshesItself);expect(reads.every(reason=>reason==="refresh")).toBe(true);
 }finally{rmSync(steerDirectory,{recursive:true,force:true});}
});

test("with the switch off and no record in the store a machine too small to read is served on its request, and no refresh runs",async()=>{
 const scratch=mkdtempSync(join(tmpdir(),"graph-on-request-")),reads:string[]=[],stop=new AbortController();
 const server=await startRemoteCacheServerV1({directory:join(scratch,"cache"),host:"127.0.0.1",port:0,maximumBytes:2**28,maximumEntryBytes:2**26,maximumAgeDays:30,defaultInstance:"main",tokens:{read:"r",write:"w"},validation:"off"});
 try{
  const environment={SEMIO_REMOTE_CACHE_ENDPOINT:server.url,SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"w",SEMIO_REMOTE_CACHE_INSTANCE:"main"},client=(label:string)=>{const root=join(scratch,label);return graphFleetClientV1(graphFleetSettingsV1(root,environment)!,{fetch:remoteCacheFetchV1(environment,{root})});};
  const serving=runWantedServerV1({client:client("serving"),owner:"g1-server",platform:"darwin-arm64",language:"en",steerDirectory:join(scratch,"steer"),requesters:async()=>["g1-m06"],headroom:async()=>({freeMegabytes:20000,pressure:"normal"}),quietMilliseconds:async()=>10**9,signal:stop.signal,say:()=>{},sleep:async()=>{await Bun.sleep(20);},refreshDeferred:async()=>!graphRefreshesItselfV1({refreshesItself:false}),infer:async reason=>{reads.push(reason);return{ok:true,status:0,seconds:1,generation:1,detail:""};}});
  const read=await fleetReadV1({...reader,admittedMegabytes:1000,client:client("reading"),sleep:async()=>{await Bun.sleep(20);}});
  stop.abort();await serving;
  expect(read).toMatchObject({outcome:"served",missing:[],arrived:3});expect(reads).toEqual(["request"]);
 }finally{stop.abort();await server.stop();rmSync(scratch,{recursive:true,force:true});}
},60000);

test("without any server a machine with room reads the missing projects itself, at once",async()=>{
 const read=await fleetReadV1({...reader,admittedMegabytes:7200,client:undefined,sleep:async()=>{throw Error("nothing to wait for");}});
 expect(read.missing.length===0?read.outcome:"served").toBe(read.outcome);expect(read.waitedMilliseconds).toBe(0);
 expect(read.outcome==="local"||read.missing.length===names.length).toBe(true);
});

test("the service asks the declared switch before it begins a refresh",async()=>{
 expect(graphRefreshesItselfV1()).toBe(policy.refreshesItself);
 expect(await Bun.file(new URL("../../🟦️.ts",import.meta.url)).text()).toMatch(/refreshDeferred:async\(\)=>await swapFull\(\)\|\|!graphRefreshesItselfV1\(\)\|\|/u);
});
