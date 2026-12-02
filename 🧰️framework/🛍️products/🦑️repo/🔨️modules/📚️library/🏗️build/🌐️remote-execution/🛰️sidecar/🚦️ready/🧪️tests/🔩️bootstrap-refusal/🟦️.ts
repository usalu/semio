import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{createReadyLeaseV1,emptyReadyStateV1,readyBootstrapRefusalsV1,readyBootstrapRerunV1,readyDigestsV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyRunResultV1,type ReadyStageV1}from"../../🟦️.ts";
import cases from"./🔣️.json"with{type:"json"};

/** 🔩️ A stage `tools` that refuses a tool only the bootstrap installs sends the loop back to the stage `native` once, instead of retrying `tools` for hours (a Linux worker kept a newer rustup than its pin for 28 hours). */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const stage=(name:string):ReadyStageV1=>({name,kind:"repo",arguments:[name],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false});
const refusal=cases.refusals[0]!.lines[0]!;
const ended=(exit:number,failure:string[]=[]):ReadyRunResultV1=>({exit,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:0,peakMegabytes:1,tail:["end"],...failure.length===0?{}:{failure}});

function world(results:Record<string,ReadyRunResultV1[]>,done:readonly string[],turns:number){
 const lease=mkdtempSync(join(tmpdir(),"ready-br-"));scratch.push(lease);
 const stages=["native","tools"].map(stage),digest=readyDigestsV1({platform:"linux",hash:()=>"c".repeat(64),stages});
 const shared={state:{...emptyReadyStateV1(),stages:Object.fromEntries(digest.stages.filter(row=>done.includes(row.name)).map(row=>[row.name,{digest:row.digest,doneMs:1000}]))} as ReadyLocalStateV1,marker:false,now:1_000_000,calls:[] as string[]};
 const controller=new AbortController();let sleeps=0;
 const ports:ReadyPortsV1={
  server:false,stages,now:()=>shared.now,jitter:0,cores:4,
  sleep:async(milliseconds,signal)=>{shared.now+=milliseconds;await new Promise<void>(next=>setTimeout(next,2));if(++sleeps>=turns||signal.aborted)controller.abort();},
  digests:async()=>digest,
  state:{read:()=>structuredClone(shared.state),write:state=>{shared.state=structuredClone(state);}},
  marker:{exists:()=>shared.marker,write:()=>{shared.marker=true;}},
  repoPresent:()=>true,human:()=>false,
  lease:createReadyLeaseV1({directory:lease,owner:"one",now:()=>Date.now()}),
  memory:()=>({availableMegabytes:8192,ok:true}),
  run:async row=>{shared.calls.push(row.name);return results[row.name]!.shift()??ended(0);},
  status:{update:()=>{}},say:()=>{},
 };
 return{ports,controller,shared};
}

test("the refused bootstrap-owned tools of a stage are read from its own evidence lines, language-agnostic table",()=>{
 for(const row of cases.refusals)expect(readyBootstrapRefusalsV1(row.stage,row.lines)).toEqual(row.ids);
});

test("only a stage that ran, not yet sent back for this digest, is sent back",()=>{
 const native={doneMs:1};
 expect(readyBootstrapRerunV1({stage:"tools",ids:["rustup"],native,sent:false})).toBe(true);
 expect(readyBootstrapRerunV1({stage:"tools",ids:["rustup"],native,sent:true})).toBe(false);
 expect(readyBootstrapRerunV1({stage:"tools",ids:[],native,sent:false})).toBe(false);
 expect(readyBootstrapRerunV1({stage:"tools",ids:["rustup"],native:undefined,sent:false})).toBe(false);
 expect(readyBootstrapRerunV1({stage:"native",ids:["rustup"],native,sent:false})).toBe(false);
});

test("a tools refusal of a tool the bootstrap owns drops the done record of native so native runs next, then tools",async()=>{
 const w=world({tools:[ended(1,[refusal]),ended(0)],native:[ended(0)]},["native"],4);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.calls.slice(0,3)).toEqual(["tools","native","tools"]);
 expect(w.shared.state.stages.tools).toBeDefined();
});

test("a second refusal after native ran again is not sent back again, tools keeps its back-off",async()=>{
 const w=world({tools:Array.from({length:8},()=>ended(1,[refusal])),native:[ended(0),ended(0)]},["native"],6);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.calls.filter(name=>name==="native").length).toBe(1);
 expect(w.shared.state.stages.native).toBeDefined();
expect(w.shared.state.failure?.stage).toBe("tools");
});

test("a failure that is no refusal of a bootstrap tool leaves native done",async()=>{
 const w=world({tools:[ended(1)],native:[]},["native"],1);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.calls).toEqual(["tools"]);
 expect(w.shared.state.stages.native).toBeDefined();
});
