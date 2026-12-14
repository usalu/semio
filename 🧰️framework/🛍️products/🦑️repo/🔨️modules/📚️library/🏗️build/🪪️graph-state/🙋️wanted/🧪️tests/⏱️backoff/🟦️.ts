/** ⏱️ Contract: a graph refresh that died of memory (a warden kill, status 137) is never retried blindly: every further failure for the same reason waits exponentially longer (the schedule is declared in the schema and checked by an independent Python model), the next read is asked of the capacity gate at the peak the last one measured, a request read keeps its priority but is sized the same way, and both survive a restart of the server.
 * @see ../../⏱️backoff/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{testPythonV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{startRemoteCacheServerV1}from"../../../../🌐️remote-cache/🖥️server/🟦️.ts";
import{remoteCacheFetchV1}from"../../../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import{graphFleetClientV1}from"../../../🛰️exchange/🟦️.ts";
import{graphFleetSettingsV1}from"../../../🧶️nx/🟦️.ts";
import{publishWantedV1,readServeStateV1,wantedTextV1}from"../../🟦️.ts";
import{backoffDelayMillisecondsV1,classifyReadFailureV1,nextRefreshBackoffV1,readSizeMegabytesV1,refreshBackoffPolicyV1,readSizingPolicyV1,type RefreshBackoffV1}from"../../⏱️backoff/🟦️.ts";
import{runWantedServerV1,serveStateFileV1,type WantedInferV1}from"../../🛠️server/🟦️.ts";
import type{GraphFleetClientV1}from"../../../🛰️exchange/🟦️.ts";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🔣️.json"with{type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),scratch:string[]=[];
const temp=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`wanted-backoff-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const PLATFORM="darwin-arm64",roomy=async()=>({freeMegabytes:60000,pressure:"normal" as const});
const killed:WantedInferV1={ok:false,status:137,seconds:90,generation:null,detail:"killed",cause:"memory-kill",peakMegabytes:21256};

test("the declared numbers are the ones the fixture was written for",()=>{
 const rows=fixture.policy.refreshBackoff as Record<string,number[]>;
 for(const[reason,[initial,factor,maximum]]of Object.entries(rows))expect(refreshBackoffPolicyV1[reason as keyof typeof refreshBackoffPolicyV1],reason).toEqual({initialMilliseconds:initial,factorBasisPoints:factor,maximumMilliseconds:maximum});
 expect([readSizingPolicyV1.marginBasisPoints,readSizingPolicyV1.minimumMegabytes,readSizingPolicyV1.maximumMegabytes,readSizingPolicyV1.roundMegabytes]).toEqual(fixture.policy.readSizing);
});

test("the schedule, the sizes, the causes and the sequence are the fixture's and the independent model's",()=>{
 const python=testPythonV1();expect(python,"python3 is required for the independent model").toBeTruthy();
 const ran=Bun.spawnSync([python!,"-I",join(here,"🐍️.py"),join(here,"🔣️.json"),join(here,"..","..","🧬️schema","🔣️.json")]);expect(ran.exitCode,ran.stderr.toString()).toBe(0);
 const model=JSON.parse(ran.stdout.toString()) as{delays:number[];sizes:(number|null)[];classes:string[];sequence:RefreshBackoffV1[]};
 const delays=fixture.delays.map(row=>backoffDelayMillisecondsV1(row.reason as never,row.failures));
 expect(delays).toEqual(fixture.delays.map(row=>row.expected));expect(model.delays).toEqual(delays);
 const sizes=fixture.sizes.map(row=>readSizeMegabytesV1(row.peak)??null);
 expect(sizes).toEqual(fixture.sizes.map(row=>row.expected));expect(model.sizes).toEqual(sizes);
 const classes=fixture.classes.map(row=>classifyReadFailureV1({status:row.status,wardenKilled:row.warden,...row.stopped===null?{}:{stopped:row.stopped as never}}));
 expect(classes).toEqual(fixture.classes.map(row=>row.expected) as never);expect(model.classes).toEqual(classes);
 let state:RefreshBackoffV1|undefined;const sequence=fixture.sequence.map(row=>state=nextRefreshBackoffV1(state,{cause:row.cause as never,atMs:row.atMs}));
 expect(sequence).toEqual(fixture.expectedSequence as never);expect(model.sequence).toEqual(sequence);
});

test("the schema declares every cause the code can name",()=>{
 const enumeration=(schema.definitions.ServeState.properties.backoff.items.properties.reason.enum as string[]).slice().sort();
 expect(enumeration).toEqual(Object.keys(refreshBackoffPolicyV1).sort());
});

const rounds=(count:number,step:number,start:number)=>{let round=0;return{now:()=>start+round*step,sleep:async()=>{round++;},rounds:count};};
type InferV1=(reason:"request"|"refresh",signal:AbortSignal|undefined,published?:readonly string[],megabytes?:number)=>Promise<WantedInferV1>;
const go=(infer:InferV1,clock:ReturnType<typeof rounds>,extra:Readonly<{state?:ReturnType<typeof serveStateFileV1>;say?:(line:string)=>void;headroom?:()=>Promise<{freeMegabytes:number;pressure:"normal"}>}>={})=>runWantedServerV1({client:{} as GraphFleetClientV1,owner:"g1-server",platform:PLATFORM,language:"en",steerDirectory:temp("steer"),requesters:async()=>[],headroom:extra.headroom??roomy,mayServe:async()=>false,quietMilliseconds:async()=>10**9,signal:new AbortController().signal,say:extra.say??(()=>{}),...extra.state===undefined?{}:{state:extra.state},now:clock.now,sleep:clock.sleep,rounds:clock.rounds,infer});

test("a refresh the warden killed is not started again at once: the retry waits the declared backoff and asks the gate for the measured peak plus margin",async()=>{
 const starts:{at:number;megabytes:number|undefined}[]=[],lines:string[]=[],clock=rounds(40,600_000,1_000_000);
 await go(async(reason,_signal,_published,megabytes)=>{expect(reason).toBe("refresh");starts.push({at:clock.now(),megabytes});return killed;},clock,{say:line=>lines.push(line)});
 const first=1_000_000,wait1=1_800_000,wait2=3_600_000;
 expect(starts[0]).toEqual({at:first,megabytes:undefined});
 expect(starts[1]!.at).toBeGreaterThanOrEqual(first+wait1);expect(starts[1]!.at-first).toBeLessThan(wait1+2*600_000);
 expect(starts[1]!.megabytes).toBe(readSizeMegabytesV1(21256));expect(starts[1]!.megabytes).toBe(23552);
 expect(starts[2]!.at-starts[1]!.at).toBeGreaterThanOrEqual(wait2);
 expect(starts.every((row,at)=>at===0||row.at-starts[at-1]!.at>=1_800_000)).toBe(true);
 expect(lines).toContain(wantedTextV1("backedOff","en",{reason:"refresh",cause:"memory-kill",status:137,peak:21256,failures:1,minutes:30,sized:23552}));
});

test("the backoff and the measured peak survive a restart of the server: a new process neither starts early nor forgets the size",async()=>{
 const file=join(temp("state"),"serve-state.json"),state=serveStateFileV1(file),starts:number[]=[];
 const clock=rounds(2,5_000,5_000_000);
 await go(async()=>{starts.push(clock.now());return killed;},clock,{state});
 const saved=JSON.parse(readFileSync(file,"utf8"));
 expect(readServeStateV1(saved)).toBeDefined();expect(saved.peakMegabytes).toBe(21256);expect(saved.backoff).toHaveLength(1);expect(saved.backoff[0]).toMatchObject({reason:"memory-kill",failures:1});expect(saved.backoff[0].untilMs).toBeGreaterThanOrEqual(5_000_000+1_800_000);expect(saved.backoff[0].untilMs).toBeLessThanOrEqual(5_000_000+5_000+1_800_000);
 const second:{at:number;megabytes:number|undefined}[]=[],again=rounds(8,300_000,5_100_000);
 await go(async(_reason,_signal,_published,megabytes)=>{second.push({at:again.now(),megabytes});return killed;},again,{state:serveStateFileV1(file)});
 expect(second.length).toBeGreaterThan(0);expect(second[0]!.at).toBeGreaterThanOrEqual(5_000_000+1_800_000);expect(second[0]!.megabytes).toBe(23552);
 expect(readServeStateV1(JSON.parse(readFileSync(file,"utf8")))?.backoff[0]).toMatchObject({reason:"memory-kill",failures:2});
});

test("a refresh that ends well clears the backoff and the peak: the next read books what it books today",async()=>{
 const file=join(temp("state-ok"),"serve-state.json");
 writeFileSync(file,JSON.stringify({version:1,owner:"g1-server",platform:PLATFORM,savedMs:1,held:[],told:[],reading:"none",backoff:[{reason:"memory-kill",failures:2,untilMs:1_000}],peakMegabytes:21256,peakKilledAtMs:null}));
 const seen:(number|undefined)[]=[],clock=rounds(4,600_000,2_000_000);
 await go(async(_reason,_signal,_published,megabytes)=>{seen.push(megabytes);return{ok:true,status:0,seconds:200,generation:3,detail:"refresh",peakMegabytes:1700};},clock,{state:serveStateFileV1(file)});
 expect(seen[0]).toBe(23552);
 const saved=readServeStateV1(JSON.parse(readFileSync(file,"utf8")));
 expect(saved?.backoff).toEqual([]);expect(saved?.peakMegabytes).toBe(1700);expect(seen[1]).toBe(readSizeMegabytesV1(1700));
});

test("a read that stalled, ran too long or overran measures its pathology: the size of the next read stays at what a good read needed",async()=>{
 const file=join(temp("state-pathology"),"serve-state.json");
 writeFileSync(file,JSON.stringify({version:1,owner:"g1-server",platform:PLATFORM,savedMs:1,held:[],told:[],reading:"none",backoff:[],peakMegabytes:5324,peakKilledAtMs:null}));
 const seen:(number|undefined)[]=[],clock=rounds(6,600_000,2_000_000),causes=["too-long","stalled","overrun"] as const;
 await go(async(_reason,_signal,_published,megabytes)=>{seen.push(megabytes);return{ok:false,status:1,seconds:7600,generation:null,detail:"stopped",cause:causes[(seen.length-1)%3]!,peakMegabytes:9542};},clock,{state:serveStateFileV1(file)});
 expect(seen.length).toBeGreaterThan(0);expect(new Set(seen)).toEqual(new Set([readSizeMegabytesV1(5324)]));
 expect(readServeStateV1(JSON.parse(readFileSync(file,"utf8")))?.peakMegabytes).toBe(5324);
});

test("a refresh waits instead of starting when the host cannot carry its measured size",async()=>{
 const file=join(temp("state-tight"),"serve-state.json");
 writeFileSync(file,JSON.stringify({version:1,owner:"g1-server",platform:PLATFORM,savedMs:1,held:[],told:[],reading:"none",backoff:[],peakMegabytes:21256,peakKilledAtMs:null}));
 const starts:number[]=[],lines:string[]=[],clock=rounds(4,600_000,2_000_000);
 await go(async()=>{starts.push(1);return killed;},clock,{state:serveStateFileV1(file),headroom:async()=>({freeMegabytes:12000,pressure:"normal"}),say:line=>lines.push(line)});
 expect(starts).toEqual([]);expect(lines.filter(line=>line===wantedTextV1("sizeDeferred","en",{free:12000,sized:23552}))).toHaveLength(1);
});

test("a requested read keeps its priority (no backoff) and is sized by the same measured peak",async()=>{
 const remote=await startRemoteCacheServerV1({directory:temp("cache"),host:"127.0.0.1",port:0,maximumBytes:2**28,maximumEntryBytes:2**26,maximumAgeDays:30,defaultInstance:"main",tokens:{read:"r",write:"w"},validation:"off"});
 try{
  const environment={SEMIO_REMOTE_CACHE_ENDPOINT:remote.url,SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"w",SEMIO_REMOTE_CACHE_INSTANCE:"main"};
  const client=(label:string)=>{const root=temp(label);return graphFleetClientV1(graphFleetSettingsV1(root,environment)!,{fetch:remoteCacheFetchV1(environment,{root})});};
  const requester=client("requester"),serving=client("serving"),file=join(temp("state-request"),"serve-state.json");
  writeFileSync(file,JSON.stringify({version:1,owner:"g1-server",platform:PLATFORM,savedMs:1,held:[],told:[],reading:"none",backoff:[{reason:"memory-kill",failures:3,untilMs:Number.MAX_SAFE_INTEGER}],peakMegabytes:21256,peakKilledAtMs:null}));
  await publishWantedV1({client:requester,requester:"g1-m06",platform:PLATFORM,graphKey:"a".repeat(64),projects:["a","b"]});
  const reads:{reason:string;megabytes:number|undefined}[]=[];
  await runWantedServerV1({client:serving,owner:"g1-server",platform:PLATFORM,steerDirectory:temp("steer-request"),language:"en",requesters:async()=>["g1-m06","g1-server"],headroom:roomy,state:serveStateFileV1(file),quietMilliseconds:async()=>0,say:()=>{},signal:new AbortController().signal,sleep:async()=>{},rounds:1,infer:async(reason,_signal,_published,megabytes)=>{reads.push({reason,megabytes});return{ok:true,status:0,seconds:5,generation:7,detail:"request"};}});
  expect(reads).toEqual([{reason:"request",megabytes:23552}]);
 }finally{await remote.stop();}
},60000);
