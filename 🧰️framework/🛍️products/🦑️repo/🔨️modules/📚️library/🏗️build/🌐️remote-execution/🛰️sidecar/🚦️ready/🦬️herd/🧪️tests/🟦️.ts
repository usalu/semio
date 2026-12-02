import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{createReadyLeaseV1,emptyReadyStateV1,readyDecideV1,readyDigestsV1,readyRefusalV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyRunResultV1,type ReadyStageV1,type ReadyStatusV1}from"../../🟦️.ts";
import{READY_HERD_POLICY_V1 as P,readReadyHerdPeersV1,readyHerdRankV1,readyHerdV1,type ReadyHerdPeerV1}from"../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

/** 🦬️ A new key is built once by the fleet: the builder runs, the others wait and restore its units. */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const NOW=1_800_000_000_000;

test("the verdict of every scenario equals the Python oracle and the policy is the one the oracle read",()=>{
 expect(fixture.policy).toEqual(P);
 for(const row of fixture.cases){
  const verdict=readyHerdV1({stage:row.stage,digest:row.digest,origin:row.origin,peers:row.peers as ReadyHerdPeerV1[],nowMs:row.nowMs,waitedMilliseconds:row.waitedMilliseconds});
  expect([verdict.action,verdict.reason,verdict.builder],row.name).toEqual(row.expected);
 }
});

test("of 16 workers that all want the stage of one digest exactly one leads, whoever looks, and the leader differs between digests",()=>{
 const origins=Array.from({length:16},(_,index)=>`g1-m${String(index+1).padStart(2,"0")}`),leaders=new Set<string>();
 for(const digest of["d1","d2","d3","d4","d5","d6"]){
  const peers=origins.map(origin=>({origin,digest,state:"waiting",ready:false,stage:"workspace",refusal:null,updatedMs:NOW}));
  const leading=origins.filter(origin=>readyHerdV1({stage:"workspace",digest,origin,peers,nowMs:NOW,waitedMilliseconds:0}).action==="go");
  expect(leading.length,digest).toBe(1);leaders.add(leading[0]!);
  expect(leading[0]).toBe([...origins].sort((a,b)=>readyHerdRankV1(digest,a)-readyHerdRankV1(digest,b))[0]);
 }
 expect(leaders.size).toBeGreaterThan(1);
});

type Worker={origin:string;state:"waiting"|"running"|"backoff"|"ready";builtAt?:number;since:number;failsLeft:number};
function fleet(count:number,failures:Readonly<Record<string,number>>,buildMilliseconds:number,backoffMilliseconds:number){
 const origins=Array.from({length:count},(_,index)=>`g1-m${String(index+1).padStart(2,"0")}`),workers:Worker[]=origins.map(origin=>({origin,state:"waiting",since:0,failsLeft:failures[origin]??0}));
 const builds:string[]=[];let now=NOW;
 const peers=():ReadyHerdPeerV1[]=>workers.map(worker=>({origin:worker.origin,digest:"d1",state:worker.state,ready:worker.state==="ready",stage:worker.state==="ready"?null:"workspace",refusal:null,updatedMs:now}));
 const turn=():void=>{
  for(const worker of workers){
   if(worker.state==="running"&&now-worker.since>=buildMilliseconds){if(worker.failsLeft>0){worker.failsLeft--;worker.state="backoff";worker.since=now;}else worker.state="ready";}
   else if(worker.state==="backoff"&&now-worker.since>=backoffMilliseconds)worker.state="waiting";
  }
  for(const worker of workers){
   if(worker.state!=="waiting")continue;
   const verdict=readyHerdV1({stage:"workspace",digest:"d1",origin:worker.origin,peers:peers(),nowMs:now,waitedMilliseconds:0});
   if(verdict.reason==="published")worker.state="ready";
   else if(verdict.action==="go"){worker.state="running";worker.since=now;builds.push(worker.origin);}
  }
 };
 return{workers,builds,run(limitMilliseconds:number){while(now-NOW<limitMilliseconds){turn();now+=P.pollMilliseconds;}}};
}

test("16 workers after one digest change: one builds, the 15 others wait and then restore the published units, all are ready after one build",()=>{
 const world=fleet(16,{},40*60_000,5*60_000);
 world.run(3*3_600_000);
 expect(world.builds.length).toBe(1);
 expect(world.workers.every(worker=>worker.state==="ready")).toBe(true);
});

test("followers that saw the builder ready go at once and restore: no second build is ever started",()=>{
 const peers:ReadyHerdPeerV1[]=[{origin:"g1-m03",digest:"d1",state:"ready",ready:true,stage:null,refusal:null,updatedMs:NOW}];
 expect(readyHerdV1({stage:"workspace",digest:"d1",origin:"g1-m09",peers,nowMs:NOW,waitedMilliseconds:0}).reason).toBe("published");
});

test("a builder that fails hands over: the next rank builds while the failed one is in back-off, never two at once",()=>{
 const origins=Array.from({length:6},(_,index)=>`g1-m${String(index+1).padStart(2,"0")}`),first=[...origins].sort((a,b)=>readyHerdRankV1("d1",a)-readyHerdRankV1("d1",b))[0]!;
 const world=fleet(6,{[first]:1},30*60_000,10*60_000);
 world.run(6*3_600_000);
 expect(world.builds[0]).toBe(first);
 expect(world.builds.length).toBe(2);
 expect(world.builds[1]).not.toBe(first);
 expect(world.workers.every(worker=>worker.state==="ready")).toBe(true);
});

test("the herd waits at most the patience: after it a machine builds even if a builder looks alive",()=>{
 const peers:ReadyHerdPeerV1[]=[{origin:"g1-m03",digest:"d1",state:"running",ready:false,stage:"workspace",refusal:null,updatedMs:NOW}];
 const waiting=(waitedMilliseconds:number)=>readyHerdV1({stage:"workspace",digest:"d1",origin:"g1-m09",peers,nowMs:NOW,waitedMilliseconds}).action;
 expect(waiting(P.patienceMilliseconds-1)).toBe("wait");
 expect(waiting(P.patienceMilliseconds)).toBe("go");
});

test("the peers are read from the store: malformed, foreign-shaped and missing records are no peers",()=>{
 const store=mkdtempSync(join(tmpdir(),"ready-herd-"));scratch.push(store);
 const put=(origin:string,text:string)=>{mkdirSync(join(store,"v1","origins",origin),{recursive:true});writeFileSync(join(store,"v1","origins",origin,"ready.json"),text);};
 put("g1-m01",JSON.stringify({origin:"g1-m01",digest:"d1",state:"running",ready:false,stage:"workspace",refusal:null,updatedMs:5}));
 put("g1-m02",JSON.stringify({origin:"g1-m02",digest:"d1",state:"waiting",ready:false,stage:"workspace",refusal:{code:"memory-low",en:"x",de:"y"},updatedMs:6}));
 put("g1-m03","{not json");
 put("g1-m04",JSON.stringify({digest:7}));
 mkdirSync(join(store,"v1","origins","g1-m05"),{recursive:true});
 expect(readReadyHerdPeersV1(store)).toEqual([
  {origin:"g1-m01",digest:"d1",state:"running",ready:false,stage:"workspace",refusal:null,updatedMs:5},
  {origin:"g1-m02",digest:"d1",state:"waiting",ready:false,stage:"workspace",refusal:"memory-low",updatedMs:6},
 ]);
 expect(readReadyHerdPeersV1(undefined)).toEqual([]);
 expect(readReadyHerdPeersV1(join(store,"missing"))).toEqual([]);
});

const stage=(name:string):ReadyStageV1=>({name,kind:"repo",arguments:[name],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false});
const ended=(exit:number):ReadyRunResultV1=>({exit,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:0,peakMegabytes:1,tail:["end"]});

function world(verdicts:readonly("go"|"wait")[],turns:number){
 const lease=mkdtempSync(join(tmpdir(),"ready-herd-loop-"));scratch.push(lease);
 const stages=["tools","workspace"].map(stage),digest=readyDigestsV1({platform:"macos",hash:()=>"c".repeat(64),stages});
 const shared={state:{...emptyReadyStateV1(),stages:Object.fromEntries(digest.stages.filter(row=>row.name==="tools").map(row=>[row.name,{digest:row.digest,doneMs:1000}]))} as ReadyLocalStateV1,marker:false,now:1_000_000,calls:[] as string[],said:[] as string[],patches:[] as Partial<ReadyStatusV1>[],asked:[] as number[]};
 const controller=new AbortController();let sleeps=0,next=0;
 const ports:ReadyPortsV1={
  server:false,stages,now:()=>shared.now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{shared.now+=milliseconds;await new Promise<void>(done=>setTimeout(done,2));if(++sleeps>=turns||signal.aborted)controller.abort();},
  digests:async()=>digest,
  state:{read:()=>structuredClone(shared.state),write:state=>{shared.state=structuredClone(state);}},
  marker:{exists:()=>shared.marker,write:()=>{shared.marker=true;}},
  repoPresent:()=>true,human:()=>false,
  lease:createReadyLeaseV1({directory:lease,owner:"one",now:()=>Date.now()}),
  memory:()=>({availableMegabytes:8192,ok:true}),
  herd:(name,_digest,waited)=>{shared.asked.push(waited);return{action:verdicts[Math.min(next++,verdicts.length-1)]!,reason:"building",builder:"g1-m03"};},
  run:async row=>{shared.calls.push(row.name);return ended(0);},
  status:{update:patch=>{shared.patches.push(patch);}},say:line=>{shared.said.push(line);},
 };
 return{ports,controller,shared};
}

test("the loop does not start the stage while the fleet builds it, says so in both languages and starts it when the verdict turns",async()=>{
 const w=world(["wait","wait","go"],6);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.calls[0]).toBe("workspace");
 expect(w.shared.patches.filter(patch=>patch.refusal?.code==="fleet-building").length).toBe(2);
 expect(w.shared.patches.find(patch=>patch.refusal?.code==="fleet-building")).toMatchObject({state:"waiting",stage:"workspace",ready:false});
 const said=w.shared.said.filter(line=>line.includes("g1-m03 builds it"));
 expect(said.length,"said once per builder").toBe(1);
 expect(said[0]).toContain("baut sie zuerst");
 expect(w.shared.asked[0]).toBe(0);
 expect(w.shared.asked[2]!,"the wait is measured from the first wait").toBe(P.pollMilliseconds*2);
});

test("the refusal text of the herd names the stage in English and German",()=>{
 const refusal=readyRefusalV1("fleet-building",{stage:"workspace"});
 expect(refusal.en).toContain("workspace");
 expect(refusal.de).toContain("workspace");
 expect(refusal.en).not.toBe(refusal.de);
});

test("the decision waits for the fleet before it looks at memory and never while a stage is in flight",()=>{
 const stages=[{name:"tools",digest:"a"},{name:"workspace",digest:"b"}];
 const base={server:false,digest:"x",stages,done:{tools:"a"},marker:true,repo:true,human:false,lease:"free" as const,inflight:null,memoryOk:false,failure:null,now:NOW};
 expect(readyDecideV1({...base,herd:"wait"})).toMatchObject({action:"wait",code:"fleet-building",stageIndex:1,waitMilliseconds:P.pollMilliseconds});
 expect(readyDecideV1({...base,herd:"go"})).toMatchObject({action:"wait",code:"memory-low"});
 expect(readyDecideV1({...base,herd:"wait",inflight:"workspace"})).toMatchObject({action:"run"});
});
