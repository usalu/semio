import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{READY_STAGES_V1 as STAGES,createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,readyDoneV1,readyFirstV1,readyInvalidateV1,readyRefreshV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStatusV1}from"../../🟦️.ts";
import vectors from"./🔣️.json"with{type:"json"};

/** 🧠️ Contract: a restart of the boot program or of the daemon never makes the supervisor forget a passed stage, and a worker that was ready stays ready while it re-verifies: an intact record keeps it idle and ready, a changed digest, a new installed generation of the binary or a package a stage lacks only mark the stage (`invalidated`, its success stays as evidence) and the stage re-verifies as a background refresh; only a failing check, or evidence older than the maximum age, ends readiness. Vectors are checked against an independent Python oracle.
 * @see ../../🟦️.ts */
const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),JSON.stringify(vectors)],{encoding:"utf8"});
const expected=JSON.parse(oracle.stdout) as {done:string[];refresh:string[]|null;rows:string[]}[];
const stages=vectors.stages.map(name=>({name,digest:"c"}));

test("the oracle ran",()=>{expect(oracle.status,oracle.stderr).toBe(0);expect(expected.length).toBe(vectors.vectors.length);});

test("passed stages, the rows that survive an invalidation and the refresh set equal the vectors and the Python oracle",()=>{
 vectors.vectors.forEach((vector,row)=>{
  const records=Object.fromEntries(Object.entries(vector.records).map(([name,value])=>[name,{digest:value.d,doneMs:vectors.now-value.age}]));
  const kept=readyInvalidateV1(records,vector.invalidate),recordedDone=readyDoneV1(kept),done=recordedDone,current=Object.keys(done).filter(name=>done[name]==="c");
  expect(Object.keys(kept).sort(),vector.name).toEqual(expected[row]!.rows);
  expect(current,vector.name).toEqual(expected[row]!.done);
  expect(current,vector.name).toEqual(vector.done);
  const doneMs=Object.fromEntries(Object.entries(kept).map(([name,value])=>[name,value.doneMs])),input={stages,done,doneMs,now:vectors.now,repo:true,failure:null};
  expect(readyRefreshV1({...input,marker:true,readyMs:5}),vector.name).toEqual(expected[row]!.refresh);
  expect(readyFirstV1({...input,marker:false}),vector.name).toEqual(expected[row]!.refresh);
 });
});

const digests=readyDigestsV1({platform:"linux",hash:()=>"1".repeat(64)});
const recorded=(doneMs:number,changed:Readonly<Record<string,string>>={}):ReadyLocalStateV1=>({...emptyReadyStateV1(),stages:Object.fromEntries(digests.stages.map(row=>[row.name,{digest:changed[row.name]??row.digest,doneMs,...row.name==="repo-mcp"?{generation:"g1"}:{}}])),readyMs:5});
function world(state:ReadyLocalStateV1,generation:string,turns:number){
 const lease=mkdtempSync(join(tmpdir(),"amnesia-")),controller=new AbortController(),updates:Partial<ReadyStatusV1>[]=[];
 const store={state:structuredClone(state),now:1_000_000,calls:[] as string[]};let sleeps=0;
 const ports:ReadyPortsV1={server:false,now:()=>store.now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{store.now+=milliseconds;await new Promise<void>(done=>setTimeout(done,2));if(++sleeps>=turns||signal.aborted)controller.abort();},
  digests:async()=>digests,state:{read:()=>structuredClone(store.state),write:next=>{store.state=structuredClone(next);}},
  marker:{exists:()=>true,write:()=>undefined},repoPresent:()=>true,human:()=>false,generation:()=>generation,
  lease:createReadyLeaseV1({directory:lease,owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),
  run:async stage=>{store.calls.push(stage.name);await new Promise<void>(done=>setTimeout(done,4));return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:store.now,peakMegabytes:512,tail:[]};},
  status:{update:patch=>{updates.push(patch);}},say:()=>undefined};
 return{ports,controller,store,updates,done:()=>rmSync(lease,{recursive:true,force:true})};
}

test("a restart with an intact record runs no stage, stays ready and claims no first run",async()=>{
 const w=world(recorded(1_000_000-1000),"g1",2);
 await runReadyV1(w.ports,w.controller.signal);w.done();
 expect(w.store.calls).toEqual([]);
 expect(w.updates.some(update=>update.ready===false)).toBe(false);
 expect(w.updates.some(update=>update.reason?.code==="first-run")).toBe(false);
});

test("a new installed generation keeps the worker ready: repo-mcp keeps its success, re-verifies as a refresh and is never a first run",async()=>{
 const w=world(recorded(1_000_000-1000),"g2",1);
 await runReadyV1(w.ports,w.controller.signal);w.done();
 expect(w.store.calls[0]).toBe("repo-mcp");
 expect(w.updates.some(update=>update.ready===false)).toBe(false);
 expect(w.updates.some(update=>update.refreshing===true&&update.stage==="repo-mcp")).toBe(true);
 expect(w.updates.some(update=>update.reason?.code==="first-run")).toBe(false);
 expect(w.updates.find(update=>update.stage==="repo-mcp"&&update.reason!==undefined)?.reason?.code).toBe("refreshing");
 expect(w.store.state.stages["repo-mcp"]?.invalidated).toBeUndefined();
 expect(w.store.state.stages["repo-mcp"]?.generation).toBe("g2");
});

test("a changed digest with a recent success stays ready while the stage re-verifies",async()=>{
 const w=world(recorded(1_000_000-1000,{tools:"older"}),"g1",1);
 await runReadyV1(w.ports,w.controller.signal);w.done();
 expect(w.store.calls[0]).toBe("tools");
 expect(w.updates.some(update=>update.ready===false)).toBe(false);
 expect(w.updates.some(update=>update.refreshing===true&&update.stage==="tools")).toBe(true);
});
