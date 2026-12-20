import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,readyProviderFaultV1,readyProviderMissingV1,readyProviderRefusedV1,readyProviderRepeatsV1,readyProviderRerunV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyRunResultV1,type ReadyStageV1}from"../../🟦️.ts";
import{javascriptDependencyProviderMissingV1,refuseJavascriptDependencyProviderMissingV1}from"../../../../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts";
import{spawnSync}from"node:child_process";
import cases from"./🔣️.json"with{type:"json"};

/** 🧩️ A stage `tools` that finds a package of a declared edge missing in the dependency store (g1-m12 failed 18 times in a row, every run 17 to 52 s, while the stage `dependencies` stayed done on receipts that said the store was current) sends the loop back to the stage `dependencies` once per digest, with its receipts and ready markers discarded. */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const stage=(name:string):ReadyStageV1=>({name,kind:"repo",arguments:[name],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false});
const missing=cases.evidence[0]!.lines[0]!,named=cases.evidence[2]!.lines[0]!;
const ended=(exit:number,failure:string[]=[]):ReadyRunResultV1=>({exit,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:0,peakMegabytes:1,tail:["end"],...failure.length===0?{}:{failure}});

function world(results:Record<string,ReadyRunResultV1[]>,done:readonly string[],turns:number){
 const lease=mkdtempSync(join(tmpdir(),"ready-pm-"));scratch.push(lease);
 const stages=["dependencies","native","tools"].map(stage),digest=readyDigestsV1({platform:"macos",hash:()=>"c".repeat(64),stages});
 const shared={state:{...emptyReadyStateV1(),stages:Object.fromEntries(digest.stages.filter(row=>done.includes(row.name)).map(row=>[row.name,{digest:row.digest,doneMs:1000}]))} as ReadyLocalStateV1,marker:false,now:1_000_000,calls:[] as string[],discards:0,said:[] as string[],refusals:[] as {code:string;en:string;de:string}[]};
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
  discardDependencies:async()=>{shared.discards++;return{receipts:3,generations:2};},
  status:{update:patch=>{if(patch.refusal)shared.refusals.push(patch.refusal as {code:string;en:string;de:string});}},say:line=>{shared.said.push(line);},
 };
 return{ports,controller,shared};
}

test("the missing package is read from the evidence lines of the stage tools, language-agnostic table",()=>{
 for(const row of cases.evidence){
  expect(readyProviderMissingV1(row.stage,row.lines),row.name).toBe(row.lacking);
  expect(readyProviderFaultV1(row.stage,row.lines),row.name).toEqual(row.fault);
 }
});

test("the repeat count and the refusal follow the table of the Python oracle",()=>{
 expect(cases.limit).toBe(3);
 for(const row of cases.repeats){
  const repeats=readyProviderRepeatsV1({before:row.before,digest:row.digest,fault:row.fault});
  expect(repeats,row.name).toBe(row.repeats);
  expect(readyProviderRefusedV1(repeats),row.name).toBe(row.refused);
 }
});

test("the vectors are the output of the independent Python oracle",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"--check"]);
 expect(run.status).toBe(0);
});

test("the machine line of the real refusal is recognised and names its parts, as the stage log of g1-m13 carries it",()=>{
 const line="Internal error: "+refuseJavascriptDependencyProviderMissingV1("@semio-tech/print","workspace:*","j/07c216e0176dc54f1c7e","♻️mit-bestand/package.json").message;
 expect(readyProviderFaultV1("tools",[line])).toEqual({package:"@semio-tech/print",range:"workspace:*",manifest:"♻️mit-bestand/package.json"});
 expect(readyProviderFaultV1("tools",[cases.evidence[3]!.lines[0]!])).toEqual(cases.evidence[3]!.fault);
});

test("the fault the store writes is the one the loop recognises, whatever package it names",()=>{
 expect(readyProviderMissingV1("tools",["Internal error: "+javascriptDependencyProviderMissingV1("@scope/dep","^1.0.0","j/a/w/0","m/package.json")])).toBe(true);
});

test("only a stage that ran, not yet sent back for this digest, is sent back",()=>{
 for(const row of cases.rerun)expect(readyProviderRerunV1({stage:row.stage,lacking:row.lacking,dependencies:row.dependencies?{doneMs:1}:undefined,sent:row.sent}),JSON.stringify(row)).toBe(row.rerun);
});

test("a tools failure with a missing package drops the done record of dependencies and discards its receipts once, so dependencies runs next, then tools",async()=>{
 const w=world({tools:[ended(1,[missing]),ended(0)],dependencies:[ended(0)],native:[]},["dependencies","native"],4);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.calls.slice(0,3)).toEqual(["tools","dependencies","tools"]);
 expect(w.shared.discards).toBe(1);
 expect(w.shared.said.some(line=>line.includes("dependencies runs again before tools")&&line.includes("dependencies läuft vor tools erneut"))).toBe(true);
 expect(w.shared.said.some(line=>line.includes("lacks a package that a declared dependency edge needs")&&line.includes("es fehlt aber ein Paket"))).toBe(true);
 expect(w.shared.state.stages.native,"native stays done").toBeDefined();
});

test("a second failure for the same digest is not sent back again, tools keeps its back-off",async()=>{
 const w=world({tools:Array.from({length:8},()=>ended(1,[missing])),dependencies:[ended(0),ended(0)],native:[]},["dependencies","native"],6);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.calls.filter(name=>name==="dependencies").length).toBe(1);
 expect(w.shared.discards).toBe(1);
 expect(w.shared.state.failure?.stage).toBe("tools");
});

test("a failure of tools without the evidence leaves dependencies done and discards nothing",async()=>{
 const w=world({tools:[ended(1)],dependencies:[],native:[]},["dependencies","native"],1);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.calls).toEqual(["tools"]);
 expect(w.shared.discards).toBe(0);
 expect(w.shared.state.stages.dependencies).toBeDefined();
});

test("the same package missing again and again ends in one typed refusal naming the package and the declaring manifest, and a restart does not start the count again",async()=>{
 const w=world({tools:Array.from({length:8},()=>ended(1,[named])),dependencies:[ended(0),ended(0),ended(0)],native:[]},["dependencies","native"],4);
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.calls.filter(name=>name==="tools").length).toBe(3);
 expect(w.shared.calls.filter(name=>name==="dependencies").length).toBe(1);
 expect(w.shared.state.failure?.code).toBe("provider-missing");
 expect(w.shared.state.failure!.nextAttemptMs-w.shared.now).toBeGreaterThan(0);
 expect(w.shared.state.provider).toMatchObject({package:"@semio-tech/print",repeats:3});
 const refusal=w.shared.refusals.find(row=>row.code==="provider-missing")!;
 expect(refusal.en).toContain("@semio-tech/print");
 expect(refusal.en).toContain("print/🧬️schema/💡️inferences/📦️packages/🟦️typescript/package.json");
 expect(refusal.de).toContain("@semio-tech/print");
 expect(refusal.de).toContain("deklariert von");
 expect(w.shared.said.some(line=>line.includes("refused: package @semio-tech/print")&&line.includes("verweigert: Paket @semio-tech/print"))).toBe(true);
});

test("a restarted supervisor reads the count from the persistent record and does not send dependencies back again",async()=>{
 const w=world({tools:[ended(1,[named])],dependencies:[ended(0)],native:[]},["dependencies","native"],1),fault=readyProviderFaultV1("tools",[named])!;
 w.shared.state={...w.shared.state,provider:{digest:(await w.ports.digests()).digest,package:fault.package,range:fault.range,manifest:fault.manifest,repeats:2}};
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.shared.calls).toEqual(["tools"]);
 expect(w.shared.discards).toBe(0);
 expect(w.shared.state.failure?.code).toBe("provider-missing");
 expect(w.shared.state.provider?.repeats).toBe(3);
});
