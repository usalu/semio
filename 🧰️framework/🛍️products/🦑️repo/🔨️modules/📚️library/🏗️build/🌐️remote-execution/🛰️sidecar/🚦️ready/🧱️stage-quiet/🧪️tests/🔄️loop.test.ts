import{expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{READY_STAGES_V1 as STAGES,createReadyLeaseV1,emptyReadyStateV1,readyCombineDigestsV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStatusV1}from"../../🟦️.ts";
import{READY_FLUX_POLICY_V1 as Q}from"../../🌬️source-in-flux/🟦️.ts";

/** 🧱️ Contract of the loop: edits of the replicated tree that leave the input digest of a stage alone never hold the stage back; edits of its own inputs hold it for the quiet window, at most the staleness bound; a Ready worker stays Ready while the re-check waits.
 * @see ../🧬️schema/🔣️.json */
const START=1_000_000;
const recorded=(done:number):ReadyLocalStateV1=>({...emptyReadyStateV1(),stages:Object.fromEntries(STAGES.map(stage=>[stage.name,{digest:stage.name==="tools"?"tools-0x":`${stage.name}-0`,doneMs:done,...stage.name==="repo-mcp"?{generation:"g1"}:{}}])),readyMs:5});
function world(input:Readonly<{editsUntil:number;own:boolean;turns:number}>){
 const lease=mkdtempSync(join(tmpdir(),"stage-quiet-")),controller=new AbortController(),updates:Partial<ReadyStatusV1>[]=[],store={state:recorded(START-1000),now:START,runs:[] as {stage:string;at:number}[],said:[] as string[]};let sleeps=0;
 const edit=():number=>Math.floor(Math.min(store.now,START+input.editsUntil)/3000)-Math.floor(START/3000);
 const ports:ReadyPortsV1={server:false,now:()=>store.now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{store.now+=Math.min(milliseconds,3000);await new Promise<void>(done=>setTimeout(done,1));if(++sleeps>=input.turns||signal.aborted)controller.abort();},
  digests:async()=>readyCombineDigestsV1(STAGES.map(stage=>({name:stage.name,digest:stage.name==="tools"?`tools-${input.own?edit():0}x`:`${stage.name}-0`}))),
  tree:()=>String(Math.floor(store.now/1000)),
  state:{read:()=>structuredClone(store.state),write:next=>{store.state=structuredClone(next);}},
  marker:{exists:()=>true,write:()=>undefined},repoPresent:()=>true,human:()=>false,generation:()=>"g1",
  lease:createReadyLeaseV1({directory:lease,owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),
  run:async stage=>{store.runs.push({stage:stage.name,at:store.now});await new Promise<void>(done=>setTimeout(done,2));return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:store.now,peakMegabytes:512,tail:[]};},
  status:{update:patch=>{updates.push(patch);}},say:line=>{store.said.push(line);}};
 return{ports,controller,store,updates,done:()=>rmSync(lease,{recursive:true,force:true})};
}

test("a tree that changes every second but not the inputs of the stale stage starts it at once and the worker stays ready",async()=>{
 const w=world({editsUntil:0,own:false,turns:3});
 w.store.state={...w.store.state,stages:{...w.store.state.stages,tools:{digest:"tools-old",doneMs:START-1000}}};
 await runReadyV1(w.ports,w.controller.signal);w.done();
 expect(w.store.runs[0]).toEqual({stage:"tools",at:START});
 expect(w.updates.some(update=>update.ready===false)).toBe(false);
 expect(w.store.said.some(line=>line.includes("its own inputs changed"))).toBe(false);
});

test("edits of its own inputs hold the stage until they were quiet for the quiet window, the worker stays ready",async()=>{
 const w=world({editsUntil:60_000,own:true,turns:60});
 await runReadyV1(w.ports,w.controller.signal);w.done();
 const first=w.store.runs.find(row=>row.stage==="tools");
 expect(first).toBeDefined();
 expect(first!.at).toBeGreaterThanOrEqual(START+60_000-3000+Q.settleMilliseconds);
 expect(first!.at).toBeLessThan(START+60_000+Q.settleMilliseconds+2*Q.settlePollMilliseconds);
 expect(w.store.said.filter(line=>line.includes("its own inputs changed")).length).toBeGreaterThan(0);
 expect(w.updates.some(update=>update.ready===false)).toBe(false);
});

test("inputs that never stop changing delay the stage by the staleness bound at most",async()=>{
 const w=world({editsUntil:10_000_000,own:true,turns:200});
 await runReadyV1(w.ports,w.controller.signal);w.done();
 const first=w.store.runs.find(row=>row.stage==="tools");
 expect(first).toBeDefined();
 expect(first!.at-START).toBeLessThanOrEqual(Q.settleMaximumMilliseconds+Q.settlePollMilliseconds);
 expect(first!.at-START).toBeGreaterThanOrEqual(Q.settleMaximumMilliseconds-Q.settlePollMilliseconds);
});
