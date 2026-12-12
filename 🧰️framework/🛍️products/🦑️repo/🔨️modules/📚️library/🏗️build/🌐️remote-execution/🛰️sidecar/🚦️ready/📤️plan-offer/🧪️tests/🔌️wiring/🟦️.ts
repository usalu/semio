import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{createReadyLeaseV1,createReadyPortsV1,emptyReadyStateV1,readyDigestsV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyRunResultV1,type ReadyStageV1}from"../../../🟦️.ts";
import{currentLauncherScriptV1}from"../../../🧪️tests/🧫️fixtures/🟦️.ts";

/** 🔌️ Contract: the readiness loop offers the sealed plan once after a plan stage that read above the memory bound of a publication ended with success, after it recorded the stage as done and never changing that verdict; a small read, a failed stage and a loop without the port offer nothing; the production port runs the repo command as a dry run.
 * @see ../../🟦️.ts */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const stage=(name:string):ReadyStageV1=>({name,kind:"repo",arguments:["run-many","--projects=a","--targets=build"],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false});
const ended=(exit:number,peakMegabytes:number|null):ReadyRunResultV1=>({exit,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:0,peakMegabytes,tail:[]});
const loop=async(input:Readonly<{exit:number;peak:number|null;plan?:NonNullable<ReadyPortsV1["plan"]>;said?:string[];order?:string[]}>)=>{
 const lease=mkdtempSync(join(tmpdir(),"ready-po-"));scratch.push(lease);
 const stages=[stage("workspace")],digest=readyDigestsV1({platform:"macos",hash:()=>"c".repeat(64),stages}),shared={state:emptyReadyStateV1() as ReadyLocalStateV1,marker:false,now:1_000_000},controller=new AbortController();let sleeps=0;
 const ports:ReadyPortsV1={server:false,stages,now:()=>shared.now,jitter:0,cores:4,sleep:async(milliseconds,signal)=>{shared.now+=milliseconds;await new Promise<void>(next=>setTimeout(next,2));if(++sleeps>=3||signal.aborted)controller.abort();},digests:async()=>digest,state:{read:()=>structuredClone(shared.state),write:state=>{shared.state=structuredClone(state);input.order?.push("state");}},marker:{exists:()=>shared.marker,write:()=>{shared.marker=true;}},repoPresent:()=>true,human:()=>false,lease:createReadyLeaseV1({directory:lease,owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),...input.plan===undefined?{}:{plan:input.plan},run:async()=>ended(input.exit,input.peak),status:{update:()=>undefined},say:line=>{input.said?.push(line);}};
 await runReadyV1(ports,controller.signal);
 return shared;
};
const plan=(offers:string[][],exit=0,order?:string[]):NonNullable<ReadyPortsV1["plan"]>=>({ceilingMegabytes:6553,self:"g1-m07",peers:()=>[],offer:async request=>{order?.push("offer");offers.push([...request.arguments]);return exit;}});

test("a plan stage that read at 8328 MB of a 6553 MB ceiling is recorded as done and then offered once, told in both languages",async()=>{
 const offers:string[][]=[],said:string[]=[],order:string[]=[];
 const shared=await loop({exit:0,peak:8328,plan:plan(offers,0,order),said,order});
 expect(offers).toEqual([["run-many","--projects=a","--targets=build"]]);
 expect(shared.state.stages.workspace).toBeDefined();
 expect(order.indexOf("state")).toBeLessThan(order.indexOf("offer"));
 expect(said.filter(line=>line.includes("offering")||line.includes("angeboten")).length).toBe(2);
 expect(said.some(line=>line.includes(" / Stufe workspace: der Graphplan"))).toBe(true);
});

test("a failed lean run changes nothing about the stage and is told",async()=>{
 const said:string[]=[],shared=await loop({exit:0,peak:8328,plan:plan([],9),said});
 expect(shared.state.stages.workspace).toBeDefined();expect(shared.state.failure).toBeNull();
 expect(said.some(line=>line.includes("exit 9")&&line.includes("schlug fehl"))).toBe(true);
});

test("a small read, a failed stage and a loop without the plan port offer nothing",async()=>{
 const offers:string[][]=[];
 await loop({exit:0,peak:900,plan:plan(offers)});
 await loop({exit:1,peak:8328,plan:plan(offers)});
 await loop({exit:0,peak:8328,plan:{ceilingMegabytes:6553,self:"g1-m07",peers:()=>[]}});
 await loop({exit:0,peak:8328});
 expect(offers).toEqual([]);
});

test("the production port runs the repo command of the stage as a dry run and answers its exit",async()=>{
 const home=mkdtempSync(join(tmpdir(),"ready-po-home-"));scratch.push(home);
 const bin=join(home,".local","bin");mkdirSync(bin,{recursive:true});
 const log=join(home,"args.txt");
 writeFileSync(join(bin,"repo"),currentLauncherScriptV1(`#!/bin/sh\necho "$@ $SEMIO_BUILD_GRAPH_POLICY" > "${log}"\nexit 3\n`),{mode:0o755});
 const ports=await createReadyPortsV1({root:home,environment:{HOME:home,PATH:`${bin}:${process.env.PATH??""}`},origin:"g1-m07",group:"g1",home,say:()=>undefined});
 const exit=await ports.plan!.offer!({arguments:["run-many","--projects=a"],signal:new AbortController().signal});
 expect(exit).toBe(3);
 expect(readFileSync(log,"utf8").trim()).toBe("run-many --projects=a --dry-run current");
});
