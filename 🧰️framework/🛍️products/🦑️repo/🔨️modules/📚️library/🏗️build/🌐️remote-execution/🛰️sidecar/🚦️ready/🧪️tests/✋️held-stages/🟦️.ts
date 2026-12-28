/** ✋️ A held stage is never started: decision and hold-file vectors checked against an independent Python model, and the loop over in-memory ports reading a real hold file. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {machineStateDirectoryV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {BUILD_HOLDS_PROTOCOL_V1 as H} from "../../../../../✋️holds/🟦️.ts";
import {READY_POLICY_V1 as P,READY_STAGES_V1 as STAGES,createReadyLeaseV1,createReadyPortsV1,createReadyStatusV1,emptyReadyStateV1,readyDecideV1,readyDigestsV1,readyLaunchPredecessorsV1,readyPassedOverV1,readyStageHoldsV1,readyStageCommandV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStatusV1} from "../../🟦️.ts";
import {javascriptDependencyProducerEnvironmentV1} from "../../../../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const path=(name:string)=>fileURLToPath(new URL(name,import.meta.url)),names=STAGES.map(stage=>stage.name),held=["fleet-host","worker-status","native"];
const scratch:string[]=[];
const temp=()=>{const directory=mkdtempSync(join(tmpdir(),"ready-held-"));scratch.push(directory);return directory;};
afterAll(()=>{for(const directory of scratch)rmSync(directory,{recursive:true,force:true});});

const files=vectors.files as Record<string,string>,machines=vectors.machines as Record<string,string>,delivered=path("../../../../../✋️holds/🔣️holds.json");
const isolated=machineStateDirectoryV1()===undefined;
function checkout(file:string|null,machine:string|null){
 const root=temp();
 const put=(relative:string,content:string|null)=>{const target=join(root,relative);mkdirSync(dirname(target),{recursive:true});if(content===null)rmSync(target,{force:true});else writeFileSync(target,content);};
 if(machine!==null)put(join(...H.machineFile),machine);
 put(H.file,file);
 return{root,declare:(next:string|null)=>put(H.file,next),holds:()=>readyStageHoldsV1(root,names)};
}
const compact=(rows:ReturnType<typeof readyStageHoldsV1>)=>Object.fromEntries(rows.map(row=>[row.stage,[row.state,row.code]]));

test("the decisions with held stages equal the vectors and the independent Python model",()=>{
 const stages=vectors.stages.map(name=>({name,digest:name}));
 const ours=vectors.cases.map(row=>readyDecideV1({server:false,digest:"d",stages,done:Object.fromEntries(row.done.map(name=>[name,name])),marker:false,repo:true,human:false,lease:"free",inflight:row.inflight,memoryOk:true,held:row.held,...row.recent===null?{}:{recent:row.recent},failure:row.failure===null?null:{digest:"d",...row.failure},now:row.now}));
 expect(ours).toEqual(vectors.cases.map(row=>row.expected) as typeof ours);
 if(!isolated)return;
 const done=Object.fromEntries(names.filter(name=>name!=="worker-status").map(name=>[name,name]));
 const sequences=vectors.sequences.map(sequence=>{
  const at=checkout(null,sequence.machine===null?null:machines[sequence.machine]!);
  return sequence.steps.map(step=>{
   at.declare(step.file===null?null:files[step.file]!);
   const rows=at.holds(),expected=readyDecideV1({server:false,digest:"d",stages,done,marker:false,repo:true,human:false,lease:"free",inflight:null,memoryOk:true,held:rows.filter(row=>row.state==="held").map(row=>row.stage),failure:step.failure===null?null:{digest:"d",...step.failure},now:step.now});
   return{rows:compact(rows),expected};
  });
 });
 vectors.sequences.forEach((sequence,index)=>{expect(sequences[index],sequence.name).toEqual(sequence.steps.map(step=>({rows:step.rows,expected:step.expected})) as never);});
 const release=compact(checkout(readFileSync(delivered,"utf8"),machines.m05!).holds());
 expect(release).toEqual(Object.fromEntries(held.map(name=>[name,["held","held"]])));
 const python=spawnSync("python3",["-I",path("./🐍️.py"),path("./🔣️.json"),path("../../🧬️schema/🔣️.json"),path("../../../../../✋️holds/🧬️schema/🔣️.json"),delivered],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(JSON.parse(python.stdout)).toEqual({decisions:ours,sequences,delivered:release,passing:passing(),proofs:proofs()});
});

function passing(){
 const stages=vectors.stages.map(name=>({name,digest:name}));
 return vectors.passing.map(row=>{
  const passed=readyPassedOverV1(row.held,row.inflight);
  return{passed,expected:readyDecideV1({server:false,digest:"d",stages,done:Object.fromEntries([...row.done,...passed].map(name=>[name,name])),marker:false,repo:true,human:false,lease:"free",inflight:row.inflight,memoryOk:true,held:row.held,failure:null,now:0})};
 });
}

test("passable held stages are passed over as the shared vectors say",()=>{
 expect(passing()).toEqual(vectors.passing.map(row=>({passed:row.passed,expected:row.expected})) as ReturnType<typeof passing>);
});

function proofs(){
 const stages=vectors.stages.map(name=>({name,digest:name}));
 return vectors.proofs.map(row=>readyLaunchPredecessorsV1(stages,vectors.stages.indexOf(row.stage),Object.fromEntries(row.done.map(name=>[name,name])),row.held)?.map(stage=>stage.name)??null);
}

test("a launch proof requires no passed-over held stage, as the shared vectors say",()=>{
 expect(proofs()).toEqual(vectors.proofs.map(row=>row.required));
});

const digest=readyDigestsV1({platform:"linux",hash:()=>"b".repeat(64)});
function world(options:Readonly<{done:readonly string[];state?:Partial<ReadyLocalStateV1>;marker?:boolean;repo?:boolean;heal?:boolean;sleeps?:number;slept?:(count:number,declare:(file:string|null)=>void)=>void}>){
 const at=checkout(readFileSync(delivered,"utf8"),machines.m05!);
 let now=1_000_000,state:ReadyLocalStateV1={...emptyReadyStateV1(),stages:Object.fromEntries(digest.stages.filter(row=>options.done.includes(row.name)).map(row=>[row.name,{digest:row.digest,doneMs:1}])),...options.state},marker=options.marker??false,beats=0;
 const controller=new AbortController(),calls:string[]=[],said:string[]=[],sleeps:number[]=[],updates:Partial<ReadyStatusV1>[]=[];
 const ports:ReadyPortsV1={
  server:false,holds:at.holds,now:()=>now,jitter:0,cores:4,
  sleep:async milliseconds=>{sleeps.push(milliseconds);now+=milliseconds;options.slept?.(sleeps.length,at.declare);if(sleeps.length>=(options.sleeps??25))controller.abort();},
  digests:async()=>digest,state:{read:()=>structuredClone(state),write:next=>{state=structuredClone(next);}},
  marker:{exists:()=>marker,write:()=>{marker=true;}},repoPresent:()=>options.repo??true,human:()=>false,
  lease:createReadyLeaseV1({directory:temp(),owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),
  run:async stage=>{calls.push(stage.name);return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:1,tail:[]};},
  status:{update:patch=>{updates.push(patch);},heartbeat:()=>{beats++;}},say:line=>{said.push(line);},
  ...options.heal===true?{greenHeal:{claim:()=>calls.length?null:{},line:()=>undefined,ended:async()=>undefined} as unknown as NonNullable<ReadyPortsV1["greenHeal"]>}:{},
 };
 return{ports,controller,calls,said,sleeps,updates,beats:()=>beats,last:()=>Object.assign({},...updates) as Partial<ReadyStatusV1>};
}
const without=(...missing:string[])=>names.filter(name=>!missing.includes(name));

test("a held stage is never run: the status waits with stage-held, the line is said once and the long poll keeps the heartbeat",async()=>{
 for(const stage of ["native"]){
  const w=world({done:without(stage)});
  await runReadyV1(w.ports,w.controller.signal);
  expect(w.calls,stage).toEqual([]);
  expect(w.last()).toMatchObject({state:"waiting",ready:false,stage,refusal:{code:"stage-held"}});
  expect(w.said.filter(line=>line.includes("is held"))).toHaveLength(1);
  expect(Math.max(...w.sleeps)).toBeLessThanOrEqual(P.statusHeartbeatMilliseconds);
  expect(w.beats()).toBeGreaterThan(0);
  expect(w.updates.some(patch=>patch.state==="backoff"||patch.state==="running")).toBe(false);
 }
});

test("a passable held stage is never run: the stages behind it run, the worker is ready and names the hold once",async()=>{
 const w=world({done:["native"]});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual(["repo-mcp","dependencies","tools","workspace"]);
 expect(w.last()).toMatchObject({state:"ready",ready:true,refusal:{code:"stage-held"}});
 for(const stage of ["fleet-host","worker-status"])expect(w.said.filter(line=>line.includes(stage)&&line.includes("is held"))).toHaveLength(1);
});

test("a failed held stage whose back-off ended is not run again, also in the first turn after a restart",async()=>{
 const w=world({done:without("worker-status"),state:{failure:{stage:"worker-status",digest:digest.digest,attempts:2,exit:1,code:"stage-timeout",atMs:10,nextAttemptMs:20,tail:[]},attempts:2}});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual([]);
 expect(w.last().refusal?.code).toBe("stage-held");
});

test("a ready worker whose passable held stage became stale stays ready, idles and names the hold",async()=>{
 const w=world({done:names,marker:true,sleeps:2});
 const stages=Object.fromEntries(digest.stages.map(row=>[row.name,{digest:row.name==="worker-status"?"c".repeat(64):row.digest,doneMs:1_000_000}]));
 w.ports.state.write({...emptyReadyStateV1(),stages,readyMs:5});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual([]);
 expect(w.last()).toMatchObject({state:"ready",ready:true,refreshing:false,stage:null,refusal:{code:"stage-held"}});
});

test("a green heal claim still runs its own stage while a later stage is held",async()=>{
 const w=world({done:without("worker-status"),heal:true,sleeps:2});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual(["repo-mcp"]);
});

test.skipIf(!isolated)("a release between two decisions starts the stage without a restart, inside one heartbeat of the long poll",async()=>{
 const w=world({done:without("worker-status"),sleeps:3,slept:(count,declare)=>{if(count===1)declare(files.mine!);}});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual(["worker-status"]);
 expect(w.sleeps[0]).toBeLessThanOrEqual(P.statusHeartbeatMilliseconds);
 expect(w.last().holds?.find(row=>row.stage==="worker-status")).toMatchObject({state:"released",code:"released",reason:"grant"});
});

test.skipIf(!isolated)("the status says per stage whether it is held, why, in both languages, and passes its own schema",async()=>{
 for(const [file,code] of [[readFileSync(delivered,"utf8"),"held"],[null,"file-missing"],[files.cutLastBrace!,"file-invalid"]] as const){
  const w=world({done:without("worker-status"),sleeps:2});
  const at=checkout(file,machines.m05!),written:string[]=[];
  await runReadyV1({...w.ports,holds:at.holds},w.controller.signal);
  const holds=w.last().holds!;
  expect(holds.map(row=>[row.stage,row.state,row.code])).toEqual(STAGES.filter(stage=>held.includes(stage.name)).map(stage=>[stage.name,"held",code]));
  for(const row of holds)for(const text of [row.en,row.de]){expect(text.length).toBeGreaterThan(10);expect(text).not.toMatch(/\{\w+\}/u);}
  const refusal=w.last().refusal!;
  expect(refusal.code).toBe("stage-held");expect(refusal.en).toContain(holds[0]!.en);expect(refusal.de).toContain(holds[0]!.de);
  const status=createReadyStatusV1({store:temp(),origin:"g1-m05",writer:{write:(_file,text)=>{written.push(text);},flush:async()=>{},pending:()=>0}});
  status.update({state:"waiting",stage:"worker-status",refusal:w.last().refusal!,holds});status.flush();
  expect(JSON.parse(written.at(-1)!)).toMatchObject({holds,refusal:{code:"stage-held"}});
 }
});

test.skipIf(!isolated)("the ports of a real worker read the hold of their checkout at every call",async()=>{
 const at=checkout(readFileSync(delivered,"utf8"),null);
 const ports=await createReadyPortsV1({root:at.root,environment:{},origin:"g1-m97",group:"g1",say:()=>undefined});
 expect(ports.holds!().map(row=>row.code)).toEqual(["not-fleet","not-fleet","not-fleet"]);
 mkdirSync(join(at.root,...H.machineFile.slice(0,-1)),{recursive:true});writeFileSync(join(at.root,...H.machineFile),machines.m05!);
 expect(ports.holds!().map(row=>row.state)).toEqual(["held","held","held"]);
 at.declare(files.mine!);
 expect(ports.holds!().find(row=>row.stage==="worker-status")!.state).toBe("released");
});

test("a held self-reinstall or native action is never reached from the loop: no held stage and no install runs for any set of current stages",async()=>{
 const reach=vectors.reach,native=digest.stages.findIndex(row=>row.name==="native");
 for(let set=0;set<1<<digest.stages.length;set++){
  const done=digest.stages.filter((_,index)=>set>>index&1).map(row=>row.name),w=world({done,sleeps:12});
  await runReadyV1(w.ports,w.controller.signal);
  const allowed=set>>native&1?reach.nativeCurrent:reach.nativeStale;
  expect(w.calls.filter(name=>!allowed.includes(name)),done.join(",")).toEqual([]);
  expect(w.calls.filter(name=>reach.heldStages.includes(name)),done.join(",")).toEqual([]);
 }
},60000);

test.skipIf(process.platform==="win32")("a held self-reinstall or native action is never reached from the loop's dependencies run: the installed repo it starts cannot replace itself",()=>{
 const stage=STAGES.find(row=>row.name==="dependencies")!,policy=readFileSync(path("../../../../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json"));
 for(const row of vectors.brake.holds){
  const holds={version:1,holds:Object.fromEntries(["self-reinstall","native","fleet-host","worker-status"].map(name=>[name,{reason:name==="self-reinstall"?"daemon-freeze":"grant",released:row.held.includes(name)?[]:["g1-m05"]}]))};
  const at=checkout(JSON.stringify(holds),JSON.stringify({originId:"g1-m05"}));
  for(const inherited of vectors.brake.inherited){
   const home=temp(),binary=join(home,".local","bin","repo"),marker=join(dirname(binary),"installed");
   mkdirSync(dirname(binary),{recursive:true});copyFileSync(path("./🚪️installed.py"),binary);chmodSync(binary,0o755);writeFileSync(join(dirname(binary),"policy.json"),policy);
   const command=readyStageCommandV1(stage,at.root,home,{...inherited,PATH:process.env.PATH})!,said=`${row.name} ${JSON.stringify(inherited)}`;
   expect(command.env.RUSTUP_AUTO_INSTALL,said).toBe(row.held.includes("native")?"0":undefined);
   expect([command.command,...command.args],said).toEqual([binary,"dependencies","sync","--all"]);
   for(const env of [command.env,{...javascriptDependencyProducerEnvironmentV1(at.root,command.env),PATH:command.env.PATH}]){
    if(!isolated)continue;
    const ran=spawnSync(command.command,[...command.args],{env,encoding:"utf8"});
    expect(ran.status,ran.stderr).toBe(0);
   }
   const operator=(inherited as Record<string,string>).SEMIO_REPO_SELF_REINSTALL==="off";
   if(isolated)expect(existsSync(marker),said).toBe(row.reinstalls&&!operator);
  }
 }
},60000);
