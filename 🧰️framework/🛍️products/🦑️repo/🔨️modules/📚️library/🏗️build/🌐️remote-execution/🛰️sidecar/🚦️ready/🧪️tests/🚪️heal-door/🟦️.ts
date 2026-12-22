/** 🚪️ Contract: one install owner per readiness role. The green heal watcher never runs an install of its own: its claim makes the installing stage the heal run of the loop (source `heal`, supervised and adopted like every stage), a turn with nothing to do runs or adopts it while the worker stays ready, the terminal end of the run writes the one outcome, a role restart hands the run to the next role, and an open claim of the origin that no role owns is ended as abandoned. The scenarios (with a replay of the g1-m16 21:03 sequence that must end with no further stage stop) run against the real loop and watcher here and against an independent Python model.
 * @see ../../🟦️.ts `runReadyV1` @see ../../🩹️green-heal/🟦️.ts @see ./🐍️.py */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,readFileSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{testPythonV1}from"../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import{READY_STAGES_V1,createReadyLeaseV1,readyStageCommandV1,readyStageRecipeV1,readyStageSourceEnvironmentV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyRunResultV1,type ReadyStatusV1}from"../../🟦️.ts";
import{GREEN_HEAL_POLICY_V1 as H,claimGreenHealV1,createGreenHealV1,greenHealDirectoryV1,greenHealSetV1,readGreenHealV1,type GreenHealFlightV1}from"../../🩹️green-heal/🟦️.ts";

type Kind="stall"|"publish"|"fail"|"detach";
type Scenario={name:string;start:{current:boolean;orphan:boolean};roles:{runs:Kind[]}[];expected:unknown};
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const scenarios=(JSON.parse(readFileSync(here("./🔣️.json"),"utf8")) as {scenarios:Scenario[]}).scenarios;
const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temporary=(prefix:string)=>{const path=mkdtempSync(join(tmpdir(),prefix));scratch.push(path);return path;};
const stage=READY_STAGES_V1.find(row=>row.name===H.command.stage)!,origin="g1-m16",contracts={"a.json":"1".repeat(64)},set=greenHealSetV1(contracts),triple="darwin-arm64";

/** 🎬️ Plays one scenario through the real readiness loop and the real watcher, role after role, on one shared machine (state, flight record, fleet store) and returns its trace. */
async function play(scenario:Scenario){
 const store=temporary("heal-door-store-"),directory=greenHealDirectoryV1(store,triple,set),lease=temporary("heal-door-lease-");
 const machine={now:1_800_000_000_000,compatible:false,inflight:false,flight:undefined as GreenHealFlightV1|undefined,state:{version:1,stages:{[stage.name]:{digest:"d0",doneMs:1_800_000_000_000-60_000}},failure:null,attempts:0,peakMegabytes:null,readyMs:1_800_000_000_000-60_000,adopted:false} as ReadyLocalStateV1,digest:scenario.start.current?"d0":"d1"};
 if(scenario.start.orphan){claimGreenHealV1(directory,{version:1,number:1,origin,set,triple,claimedMs:machine.now-600_000});}
 const runs:{stage:string;heal:boolean}[]=[];let installs=0,maxInstalls=0,stops=0,claimed=false,healCurrent=0,healReadyLost=false,running:{heal:boolean;current:boolean}|undefined;
 for(const role of scenario.roles){
  const queue=[...role.runs],controller=new AbortController();
  const watcher=createGreenHealV1({origin,signal:controller.signal,now:()=>machine.now,store:()=>store,tree:()=>"t",needSince:()=>machine.now-2*H.settleMaximumMilliseconds,observe:async()=>({fleet:true,compatible:machine.compatible,triple,contracts}),eligible:()=>machine.state.readyMs===null?{ok:false,reason:"not ready"}:machine.state.failure!==null?{ok:false,reason:"a stage failed"}:machine.inflight?{ok:false,reason:"a stage runs"}:{ok:true},flight:{read:()=>machine.flight,write:flight=>{machine.flight=flight;},clear:()=>{machine.flight=undefined;}},report:()=>undefined,say:()=>undefined,policy:{electionWindowMilliseconds:0}});
  let sleeps=0;
  const ports:ReadyPortsV1={
   server:false,stages:[stage],now:()=>machine.now,jitter:0,cores:4,
   sleep:async(milliseconds,signal)=>{machine.now+=milliseconds;sleeps++;await watcher.tick(true);await watcher.idle();if(watcher.claim()!==null)claimed=true;if(++sleeps>60||queue.length===0&&watcher.claim()===null||signal.aborted)controller.abort();},
   digests:async()=>({digest:machine.digest,stages:[{name:stage.name,digest:machine.digest}]}),
   state:{read:()=>structuredClone(machine.state),write:state=>{machine.state=structuredClone(state);}},
   marker:{exists:()=>true,write:()=>undefined},repoPresent:()=>true,human:()=>false,
   lease:createReadyLeaseV1({directory:lease,owner:`role-${scenario.roles.indexOf(role)}`,now:()=>Date.now()}),
   inflight:()=>machine.inflight?stage.name:null,
   memory:()=>({availableMegabytes:16384,ok:true}),
   run:async(row,options)=>{
    const kind=queue.shift(),base:ReadyRunResultV1={exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:machine.now,peakMegabytes:600,tail:[]};
    if(kind===undefined){controller.abort();return{...base,exit:null,detached:true};}
    runs.push({stage:row.name,heal:options.heal===true});installs++;maxInstalls=Math.max(maxInstalls,installs);
    running={heal:options.heal===true,current:machine.state.stages[row.name]?.digest===machine.digest};if(running.heal&&running.current)healCurrent++;
    try{
     options.onLine("Compiling semio-repo (bin \"repo\")");
     if(kind==="detach"){machine.inflight=true;controller.abort();return{...base,exit:null,detached:true};}
     machine.inflight=false;machine.now+=60_000;
     if(kind==="stall"){if(claimed)stops++;return{...base,exit:130,stalled:true,tail:["The repo install was cancelled. / Die Installation von repo wurde abgebrochen."]};}
     if(kind==="fail")return{...base,exit:1,tail:["error[E0308]: mismatched types","[install] exit status: 1"]};
     machine.compatible=true;return base;
    }finally{installs--;running=undefined;}
   },
   status:{update:(patch:Partial<ReadyStatusV1>)=>{if(running?.heal===true&&running.current&&patch.ready===false)healReadyLost=true;}},say:()=>undefined,
   greenHeal:watcher,
  };
  await runReadyV1(ports,controller.signal);
  await watcher.idle();await watcher.stop();
 }
 const records=readGreenHealV1(directory);
 return{runs,outcomes:[...records.outcomes.values()].sort((left,right)=>left.number-right.number).map(row=>({number:row.number,state:row.state})),stopsAfterClaim:stops,maxInstalls,readyDuringHeal:healCurrent>0&&!healReadyLost,flightLeft:machine.flight!==undefined};
}

const traces=await Promise.all(scenarios.map(play));

for(const [index,scenario] of scenarios.entries())test(scenario.name,()=>{expect(traces[index]).toEqual(scenario.expected as never);});

test("an independent Python model of one install owner per role gives the same traces",()=>{
 const run=spawnSync(testPythonV1()??"python3",["-I",here("./🐍️.py"),here("./🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(JSON.parse(JSON.stringify(traces)));
});

test("the heal run carries the install source heal, every other run of the installing stage green, and the source is no part of the recipe, so a heal run proves the same completion",()=>{
 expect(readyStageSourceEnvironmentV1(stage,true)).toEqual({SEMIO_REPO_INSTALL_SOURCE:H.source});
 expect(readyStageSourceEnvironmentV1(stage)).toEqual({SEMIO_REPO_INSTALL_SOURCE:"green"});
 const environment={PATH:"/bin"},launch={command:"repo",args:stage.arguments,env:environment};
 expect(readyStageRecipeV1(stage,{...launch,env:{...environment,...readyStageSourceEnvironmentV1(stage,true)}})).toBe(readyStageRecipeV1(stage,{...launch,env:{...environment,...readyStageSourceEnvironmentV1(stage)}}));
 const home=temporary("heal-door-home-");
 expect(readyStageCommandV1(stage,"/checkout",home,environment,false,true)).toBeUndefined();
});

test("a stage stopped at the install door names its holder in the say line and in the status in both languages",async()=>{
 const controller=new AbortController(),said:string[]=[],refusals:unknown[]=[],lease=temporary("heal-door-lease-");
 let state:ReadyLocalStateV1={version:1,stages:{},failure:null,attempts:0,peakMegabytes:null,readyMs:null,adopted:false},runsLeft=1,now=1_800_000_000_000;
 const ports:ReadyPortsV1={server:false,stages:[stage],now:()=>now,jitter:0,cores:4,sleep:async milliseconds=>{now+=milliseconds;controller.abort();},digests:async()=>({digest:"d1",stages:[{name:stage.name,digest:"d1"}]}),state:{read:()=>structuredClone(state),write:next=>{state=structuredClone(next);}},marker:{exists:()=>false,write:()=>undefined},repoPresent:()=>true,human:()=>false,lease:createReadyLeaseV1({directory:lease,owner:"door",now:()=>Date.now()}),memory:()=>({availableMegabytes:16384,ok:true}),
  run:async()=>{if(runsLeft--<=0){controller.abort();return{exit:null,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:true,startedMs:now,peakMegabytes:null,tail:[]};}return{exit:130,timedOut:false,spawnFailed:false,cancelled:false,stalled:true,detached:false,startedMs:now,peakMegabytes:50,tail:["The repo install was cancelled. / Die Installation von repo wurde abgebrochen."],holderSilent:{pid:16917,command:"repo run repo-mcp:install",seconds:950,door:{kind:"silent",waited:640,since:"2026-12-20T21:03:09.000Z"}}};},
  status:{update:patch=>{if(patch.refusal)refusals.push(patch.refusal);}},say:line=>{said.push(line);}};
 await runReadyV1(ports,controller.signal);
 const line=said.find(row=>row.includes("16917"))!;
 expect(line).toContain("repo run repo-mcp:install");expect(line).toContain("950 s");expect(line).toContain("Prozess 16917");expect(line).toContain("2026-12-20T21:03:09.000Z");
 expect(refusals).toContainEqual(expect.objectContaining({code:"stage-holder-silent"}));
 expect(JSON.stringify(refusals)).toContain("16917");
});
