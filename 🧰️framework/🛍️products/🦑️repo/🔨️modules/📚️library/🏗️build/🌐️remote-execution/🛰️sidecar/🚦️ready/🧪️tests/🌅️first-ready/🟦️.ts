import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{READY_STAGES_V1 as STAGES,createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,readyFirstV1,readyRecentNamesV1,readyRefreshV1,readyStaleIndexV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStatusV1}from"../../🟦️.ts";
import vectors from"./🔣️.json"with{type:"json"};

/** 🌅️ Contract: a worker without the marker whose every stale stage has a recorded success younger than `refreshMaximumAgeMilliseconds` becomes ready by recent completion (marker written, stale stages re-verified in the background); a worker that cannot yet, runs the stages that never passed or passed long ago first, in order, and is never sent back to an earlier stage whose success still counts. The rule equals an independent Python oracle on every vector.
 * @see ../../🟦️.ts */
const DAY=86400000,stages=vectors.stages.map(name=>({name,digest:`current-${name}`}));
const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),JSON.stringify(vectors)],{encoding:"utf8"});
const expected=JSON.parse(oracle.stdout) as {first:string[]|null;index:number}[];
const inputOf=(vector:(typeof vectors.vectors)[number])=>{
 const never:readonly string[]=vector.never,stale:readonly string[]=vector.stale;
 const done=Object.fromEntries(vectors.stages.filter(name=>!never.includes(name)).map(name=>[name,stale.includes(name)?"older":`current-${name}`]));
 const doneMs=Object.fromEntries(Object.keys(done).map(name=>[name,vectors.now-(vector.ageDays as Record<string,number>)[name]!*DAY*Number(stale.includes(name))]));
 const standing=(vector as {standing?:{stage:string;ageDays:number}}).standing;
 return{stages,done,doneMs,now:vectors.now,marker:vector.marker,repo:vector.repo,failure:vector.failure,...standing===undefined?{}:{standing:{stage:standing.stage,atMs:vectors.now-standing.ageDays*DAY}}};
};

test("the oracle ran",()=>{expect(oracle.status,oracle.stderr).toBe(0);expect(expected.length).toBe(vectors.vectors.length);});

test("the first-ready stages and the stage a turn works on equal the vectors and an independent Python oracle",()=>{
 vectors.vectors.forEach((vector,row)=>{
  const input=inputOf(vector),recent=vector.marker?undefined:readyRecentNamesV1(input);
  expect(expected[row]!.first,vector.name).toEqual(vector.first);expect(expected[row]!.index,vector.name).toBe(vector.index);
  expect(readyFirstV1(input),vector.name).toEqual(vector.first);
  expect(readyStaleIndexV1(stages,input.done,input.repo,recent),vector.name).toBe(vector.index);
 });
});

test("the first-ready rule is the refresh rule of a worker that is not marked yet: with a marker and readyMs the same stages refresh",()=>{
 for(const vector of vectors.vectors.filter(row=>!row.marker&&row.first!==null)){
  const input=inputOf(vector);
  expect(readyRefreshV1({...input,marker:true,readyMs:5})).toEqual(readyFirstV1(input));
 }
});

test("the real stages: a changed repo-mcp digest with a recent success no longer sends an unmarked worker back to repo-mcp, an unfinished workspace runs first",()=>{
 const real=STAGES.map(stage=>({name:stage.name,digest:`d-${stage.name}`})),done=Object.fromEntries(real.map(stage=>[stage.name,stage.name==="repo-mcp"?"older":stage.digest]));
 const workspace=real.findIndex(stage=>stage.name==="workspace"),repoMcp=real.findIndex(stage=>stage.name==="repo-mcp");
 expect(readyStaleIndexV1(real,done,true)).toBe(repoMcp);
 const never={...done,workspace:"older"};
 expect(readyStaleIndexV1(real,never,true,real.map(stage=>stage.name).filter(name=>name!=="workspace"))).toBe(workspace);
 expect(readyStaleIndexV1(real,done,true,real.map(stage=>stage.name))).toBe(repoMcp);
});

const allPaths=[...new Set(STAGES.flatMap(stage=>stage.inputs))];
const digestsOf=(salt:Record<string,string>)=>readyDigestsV1({platform:"linux",hash:path=>salt[path]??"1".repeat(64)});
function world(state:ReadyLocalStateV1,landing:Record<string,string>,marker:boolean,turns:number){
 const lease=mkdtempSync(join(tmpdir(),"first-ready-")),after=digestsOf(landing),controller=new AbortController(),updates:Partial<ReadyStatusV1>[]=[];
 const store={state:structuredClone(state),marker,now:1_000_000,calls:[] as string[],readyAtRun:[] as boolean[],marked:0};let sleeps=0;
 const ports:ReadyPortsV1={server:false,now:()=>store.now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{store.now+=milliseconds;await new Promise<void>(done=>setTimeout(done,2));if(++sleeps>=turns||signal.aborted)controller.abort();},
  digests:async()=>after,state:{read:()=>structuredClone(store.state),write:next=>{store.state=structuredClone(next);}},
  marker:{exists:()=>store.marker,write:()=>{store.marker=true;store.marked++;}},repoPresent:()=>true,human:()=>false,
  lease:createReadyLeaseV1({directory:lease,owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),
  run:async stage=>{store.calls.push(stage.name);store.readyAtRun.push(updates.some(update=>update.ready===true));await new Promise<void>(done=>setTimeout(done,4));return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:store.now,peakMegabytes:512,tail:[]};},
  status:{update:patch=>{updates.push(patch);}},say:()=>undefined};
 return{ports,controller,store,updates,after,done:()=>rmSync(lease,{recursive:true,force:true})};
}
const recorded=(digests:ReturnType<typeof digestsOf>,doneMs:number,skip:readonly string[]=[]):ReadyLocalStateV1=>({...emptyReadyStateV1(),stages:Object.fromEntries(digests.stages.filter(row=>!skip.includes(row.name)).map(row=>[row.name,{digest:row.digest,doneMs}])),readyMs:5});
const landingOn=(stage:string)=>({[STAGES.find(row=>row.name===stage)!.inputs.find(path=>STAGES.filter(other=>other.inputs.includes(path)).length===1)!]:"2".repeat(64)});

test("a worker without the marker whose stages all succeeded recently becomes ready at once: the marker is written, readyMs is set and the stale stage re-verifies as a refresh, never as not ready",async()=>{
 const w=world(recorded(digestsOf({}),1_000_000-1000),landingOn("tools"),false,2);
 await runReadyV1(w.ports,w.controller.signal);w.done();
 expect(w.store.marked).toBe(1);expect(w.store.state.readyMs).toBeGreaterThanOrEqual(1_000_000);
 expect(w.store.calls[0]).toBe("tools");
 expect(w.updates.some(update=>update.ready===false)).toBe(false);
 expect(w.updates.some(update=>update.refreshing===true&&update.stage==="tools")).toBe(true);
});

test("a worker without the marker whose workspace never passed first renews the stale tools, whose current completion workspace needs, then runs workspace, and is not ready before",async()=>{
 const w=world(recorded(digestsOf({}),1_000_000-1000,["workspace"]),landingOn("tools"),false,1);
 await runReadyV1(w.ports,w.controller.signal);w.done();
 expect(w.store.calls.slice(0,2)).toEqual(["tools","workspace"]);expect(w.store.state.stages.workspace).toBeDefined();
 expect(w.store.readyAtRun.slice(0,2)).toEqual([false,false]);
});

test("a worker whose recorded success is older than the maximum age keeps the old chain from the first stale stage",async()=>{
 const old=1_000_000-604800000-1,w=world(recorded(digestsOf({}),old),landingOn("tools"),false,1);
 await runReadyV1(w.ports,w.controller.signal);w.done();
 expect(w.store.calls[0]).toBe("tools");expect(w.store.readyAtRun[0]).toBe(false);expect(w.updates.some(update=>update.refreshing===true)).toBe(false);
});
