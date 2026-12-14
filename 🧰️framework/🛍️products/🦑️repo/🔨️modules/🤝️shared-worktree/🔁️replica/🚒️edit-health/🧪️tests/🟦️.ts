/** 🧪️ Contract: after a burst of local edits the replica checks the touched files off its publication path and states the result per origin; a broken tree is named with its editor, never silently cleared, never held back, and peers can wait for it for a bounded time (language-agnostic cases checked against an independent Python oracle, schema-closed records, fake clock and fake compilers).
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join,relative,resolve}from"node:path";
import{EDIT_HEALTH_POLICY_V1 as policy,editHealthDigestsV1,type EditHealthScopeV1,awaitHealthyTreeV1,createEditHealthCheckerV1,createEditHealthRuntimeV1,editBatchV1,editHealthDeferralTextV1,editHealthDeferralV1,editLaneOfV1,foldEditHealthV1,parseEditHealthRecordV1,readEditHealthV1,writeEditHealthV1,type EditHealthEventV1,type EditHealthPortsV1,type EditHealthRecordV1,type EditLaneV1,type EditOutcomeV1}from"../🟦️.ts";
import{editHealthStoreRootV1,editHealthWithinScopeV1,editHealthWithoutFixesV1,editHealthWithoutStaleV1,editHealthWithoutTypeErrorsV1,waitForHealthyTreeV1}from"../⏳️wait/🟦️.ts";
import{snapshotEditHealthScopeV1}from"../../../../📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts";
import{createEditHealthPortsV1,editHealthTypescriptMegabytesV1,editOutcomeOfTypecheckV1,editorsOfV1,runEditHealthGrantV1}from"../🔌️adapters/🟦️.ts";
import typecheckPolicy from "../../../../📚️library/🏗️build/🔬️typecheck/🔣️.json" with {type:"json"};
import{BUILD_HOST_CAPACITY_POLICY_V1 as hostPolicy}from"../../../../📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import{hostGateLineageV1,recordHostOutcomeV1,type HostEstimateStoreV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import {Database} from "bun:sqlite";
import queued from "./🔣️queued-edits.json" with {type:"json"};
import rustAdmission from "./🔣️rust-admission.json" with {type:"json"};
import capacityFixture from"./🔣️capacity.json"with{type:"json"};
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};

const NOW=1_000_000_000_000,ajv=new Ajv({strict:false,allowUnionTypes:true}),validRecord=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Record"});
const scratch=():string=>mkdtempSync(join(tmpdir(),"edit-health-"));
const ok:EditOutcomeV1={status:"ok",files:[]};
const broken=(files:readonly string[],message="Type 'string' is not assignable to type 'number'."):EditOutcomeV1=>({status:"broken",files,diagnostics:[{file:files[0]!,line:3,code:"TS2322",message}]});

type Harness=Readonly<{checker:ReturnType<typeof createEditHealthCheckerV1>;calls:{lane:EditLaneV1;files:readonly string[]}[];said:EditHealthEventV1[];published:EditHealthRecordV1[];script:EditOutcomeV1[];advance:(milliseconds:number)=>Promise<void>;clock:()=>number;timers:()=>number}>;

function harness(extra:Partial<EditHealthPortsV1>={},limits?:typeof policy):Harness{
 let clock=NOW;
 const timers:{at:number;run:()=>void}[]=[],calls:Harness["calls"]=[],said:EditHealthEventV1[]=[],published:EditHealthRecordV1[]=[],script:EditOutcomeV1[]=[];
 const ports:EditHealthPortsV1={
  check:async(lane,files)=>{calls.push({lane,files});return script.shift()??ok;},
  editors:files=>files.some(file=>file.startsWith("x/"))?["H2"]:["H1"],
  digest:async()=>({}),
  publish:async record=>{published.push(record);},
  say:event=>{said.push(event);},
  after:(milliseconds,run)=>{const timer={at:clock+milliseconds,run};timers.push(timer);return()=>{const index=timers.indexOf(timer);if(index>=0)timers.splice(index,1);};},
  now:()=>clock,
  ...extra
 };
 const checker=createEditHealthCheckerV1({origin:"m1",ports,...limits===undefined?{}:{limits}});
 const advance=async(milliseconds:number):Promise<void>=>{
  const target=clock+milliseconds;
  for(;;){
   timers.sort((left,right)=>left.at-right.at);
   const next=timers[0];
   if(next===undefined||next.at>target)break;
   timers.shift();clock=Math.max(clock,next.at);next.run();await checker.settled();
  }
  clock=target;
 };
 return{checker,calls,said,published,script,advance,clock:()=>clock,timers:()=>timers.length};
}

test("the fixture satisfies the closed schema",()=>{
 const check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
});

test("every path routes to the lane of the fixture",()=>{
 for(const row of fixture.routes)expect(editLaneOfV1(row.path),row.path).toBe((row.lane??undefined)as EditLaneV1|undefined);
});

test("every fold ends in the lane states and the record status of the fixture",()=>{
 for(const row of fixture.folds){
  let record:EditHealthRecordV1|undefined;
  for(const step of row.steps)record=foldEditHealthV1(record,"m1",step.lane as EditLaneV1,step.outcome as EditOutcomeV1,step.agent,step.atMs);
  expect(record!.lanes.map(lane=>({lane:lane.lane,status:lane.status,sinceMs:lane.sinceMs,files:lane.files,agent:lane.agent})),row.id).toEqual(row.lanes as never);
  if(row.status!==undefined)expect(record!.status,row.id).toBe(row.status);
  expect(validRecord(record),JSON.stringify(validRecord.errors)).toBe(true);
 }
});

test("every deferral lists exactly the rows of the fixture",()=>{
 for(const row of fixture.deferrals)expect(editHealthDeferralV1(row.records as never,row.nowMs),row.id).toEqual(row.rows as never);
});

test("the independent Python oracle agrees with the fixture",()=>{
 const result=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(result.stderr).toBe("");expect(result.stdout).toContain(" 0 mismatches");expect(result.status).toBe(0);
});

test("a batch is sorted into lanes, unique, and bounded by the path ceiling",()=>{
 expect([...editBatchV1(["b.ts","a.ts","a.ts","c.rs","d.md"])].sort()).toEqual([["rust",["c.rs"]],["typescript",["a.ts","b.ts"]]]);
 expect(editBatchV1(Array.from({length:policy.maximumPaths+5},(_,index)=>`f${index}.ts`)).get("typescript")).toHaveLength(policy.maximumPaths);
});

test("a burst is coalesced into one check, note returns at once, and the record is published",async()=>{
 const h=harness();
 expect(h.checker.note(["src/b.ts","src/a.ts"])).toBe(2);
 expect(h.checker.note(["src/a.ts","src/c.ts","README.md"])).toBe(2);
 expect(h.calls).toEqual([]);expect(h.timers()).toBe(1);
 await h.advance(policy.debounceMilliseconds);
 expect(h.calls).toEqual([{lane:"typescript",files:["src/a.ts","src/b.ts","src/c.ts"]}]);
 expect(h.published).toHaveLength(1);expect(h.published[0]!.status).toBe("ok");
 expect(validRecord(h.published[0]),JSON.stringify(validRecord.errors)).toBe(true);
 expect(h.checker.note(["README.md"])).toBe(0);expect(h.timers()).toBe(0);
});

test("a break is said once in both languages naming the editor, published, and cleared only by a clean check of the failing files",async()=>{
 const h=harness();
 h.script.push(broken(["src/a.ts","src/b.ts"]));
 h.checker.note(["src/a.ts"]);
 await h.advance(policy.debounceMilliseconds);
 expect(h.published.at(-1)).toMatchObject({status:"broken",origin:"m1",lanes:[{lane:"typescript",status:"broken",agent:"H1",files:["src/a.ts","src/b.ts"]}]});
 expect(h.said).toHaveLength(1);
 const first=h.said[0]!;
 expect(first).toMatchObject({event:"edit-health",reason:"broken",stage:"typescript",path:"src/a.ts",winner:"H1",origin:"m1",count:2});
 expect(first.message).toContain(" / ");expect(first.message).toContain("TS2322");expect(first.message).toContain("Ihre Änderung");expect(first.message).toContain("your edit broke");
 h.script.push(ok);
 h.checker.note(["src/c.ts"]);
 await h.advance(policy.lanes.typescript.minimumGapMilliseconds);
 expect(h.calls.at(-1)).toEqual({lane:"typescript",files:["src/a.ts","src/b.ts","src/c.ts"]});
 expect(h.published.at(-1)!.status).toBe("ok");
 expect(h.said.map(event=>event.reason)).toEqual(["broken","recovered"]);
});

test("the same break is not said again, a changed set of failing files is",async()=>{
 const h=harness();
 h.script.push(broken(["a.ts"]),broken(["a.ts"]),broken(["a.ts","b.ts"]));
 for(const path of["a.ts","c.ts","d.ts"]){h.checker.note([path]);await h.advance(policy.lanes.typescript.minimumGapMilliseconds);}
 expect(h.said.map(event=>event.count)).toEqual([1,2]);
});

test("a lane is not checked twice within its minimum gap and the second burst waits for it",async()=>{
 const h=harness();
 h.checker.note(["a.ts"]);await h.advance(policy.debounceMilliseconds);
 h.checker.note(["b.ts"]);await h.advance(policy.debounceMilliseconds);
 expect(h.calls).toHaveLength(1);
 await h.advance(policy.lanes.typescript.minimumGapMilliseconds);
 expect(h.calls.map(call=>call.files)).toEqual([["a.ts"],["b.ts"]]);
});

test("a broken lane is checked again every heartbeat, which keeps its record younger than the stale age",async()=>{
 const h=harness();
 h.script.push(broken(["a.ts"]),broken(["a.ts"]));
 h.checker.note(["a.ts"]);await h.advance(policy.debounceMilliseconds);
 expect(h.calls).toHaveLength(1);
 await h.advance(policy.heartbeatMilliseconds);
 expect(h.calls.map(call=>call.files)).toEqual([["a.ts"],["a.ts"]]);
 expect(h.checker.record()!.lanes[0]!.atMs-NOW).toBeGreaterThan(policy.heartbeatMilliseconds);
 h.script.push(ok);
 await h.advance(policy.heartbeatMilliseconds);
 expect(h.published.at(-1)!.status).toBe("ok");
 const before=h.calls.length;
 await h.advance(policy.heartbeatMilliseconds*3);
 expect(h.calls).toHaveLength(before);
});

test("a check that fails to run is unchecked, never an exception, and it keeps an earlier break",async()=>{
 const h=harness({check:async()=>{throw Error("compiler missing");}});
 h.checker.note(["a.ts"]);await h.advance(policy.debounceMilliseconds);
 expect(h.published.at(-1)).toMatchObject({status:"unchecked",lanes:[{status:"unchecked",reason:"compiler missing"}]});
 const kept=harness();
 kept.script.push(broken(["a.ts"]));
 kept.checker.note(["a.ts"]);await kept.advance(policy.debounceMilliseconds);
 const record=foldEditHealthV1(kept.checker.record(),"m1","typescript",{status:"unchecked",files:[],reason:"load"},"H1",NOW+60_000);
 expect(record.status).toBe("broken");
});

test("a lane over its load ceiling or beyond its crate limit stays unchecked and says why",async()=>{
 const h=harness({check:async()=>({status:"unchecked",files:[],reason:"load"})});
 h.checker.note(["crates/a/src/lib.rs"]);await h.advance(policy.debounceMilliseconds);
 expect(h.published[0]).toMatchObject({status:"unchecked",lanes:[{lane:"rust",reason:"load"}]});
});

test("more paths than the ceiling become one unchecked burst, never a flood of work",async()=>{
 const limits={...policy,maximumPaths:3};
 const h=harness({},limits);
 h.checker.note(["a.ts","b.ts","c.ts"]);h.checker.note(["d.ts","e.ts"]);
 await h.advance(policy.debounceMilliseconds);
 expect(h.calls).toEqual([]);
 expect(h.published.at(-1)).toMatchObject({status:"unchecked",lanes:[{lane:"typescript",reason:"burst"}]});
});

test("one large publication checks each lane or reports that its unique paths exceeded the ceiling",async()=>{
 const row=queued.singlePublication,h=harness({},{...policy,maximumPaths:row.limit});
 h.checker.note(row.paths);await h.advance(policy.debounceMilliseconds);
 expect(h.calls.flatMap(call=>call.files)).toEqual(row.checked);
 expect(h.checker.record()?.lanes.filter(lane=>lane.reason==="burst").map<string>(lane=>lane.lane)).toEqual(row.unchecked);
 await h.checker.close();
});

test("a queued edit check consumes edits up to admission and leaves subsequent edits for the next check",async()=>{
 const queuedGrant=Promise.withResolvers<void>(),admit=Promise.withResolvers<void>();
 const checking=Promise.withResolvers<void>(),finish=Promise.withResolvers<void>();
 const calls:string[][]=[];
 const h=harness({
  grant:async(_label,body)=>{queuedGrant.resolve();await admit.promise;return body();},
  check:async(_lane,files)=>{calls.push([...files]);checking.resolve();await finish.promise;return ok;}
 });
 h.checker.note(queued.initial);
 const first=h.advance(policy.debounceMilliseconds);await queuedGrant.promise;
 h.checker.note(queued.waiting);admit.resolve();await checking.promise;
 h.checker.note(queued.checking);finish.resolve();await first;
 await h.advance(policy.lanes.typescript.minimumGapMilliseconds+policy.debounceMilliseconds);
 const db=new Database(":memory:");
 try{
  const groups=[[...queued.initial,...queued.waiting],queued.checking];
  const oracle=groups.map(files=>db.query("select distinct value from json_each(?) order by value").all(JSON.stringify(files)).map(row=>(row as {value:string}).value));
  expect(oracle).toEqual(queued.expected);expect(calls).toEqual(oracle);
 }finally{db.close();await h.checker.close();}
});

test("edits arriving before admission use one grant and obey the combined path limit",async()=>{
 for(const maximumPaths of [1,2]){
  const waiting=Promise.withResolvers<void>(),admitted=Promise.withResolvers<void>();
  let grants=0;
  const h=harness({grant:async(_label,body)=>{grants++;waiting.resolve();await admitted.promise;return body();}},{...policy,maximumPaths});
  h.checker.note(queued.initial);
  const first=h.advance(policy.debounceMilliseconds);await waiting.promise;
  h.checker.note([queued.waiting[0]!]);admitted.resolve();await first;
  await h.advance(policy.lanes.typescript.minimumGapMilliseconds+policy.debounceMilliseconds);
  expect(grants).toBe(1);
  if(maximumPaths===1){expect(h.calls).toEqual([]);expect(h.published.at(-1)?.lanes[0]?.reason).toBe("burst");}
  else {expect(h.calls.map(call=>call.files)).toEqual([queued.expected[0]!]);}
  await h.checker.close();
 }
});

test("rust capacity timeout requeues all changed files and leaves the lane unchecked",async()=>{
 const validate=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/RustAdmissionFixture"});expect(validate(rustAdmission)).toBe(true);
 const started=Promise.withResolvers<void>(),finish=Promise.withResolvers<void>(),calls:string[][]=[];let count=0;
 const h=harness({check:async(_lane,files)=>{calls.push([...files]);if(++count===1){started.resolve();await finish.promise;throw Object.assign(Error("capacity-wait-expired"),{code:"capacity-wait-expired"});}return ok;}});
 h.checker.note(rustAdmission.initial);const first=h.advance(policy.debounceMilliseconds);await started.promise;h.checker.note(rustAdmission.newer);finish.resolve();await first;
 expect(h.published.at(-1)?.status).toBe("unchecked");await h.advance(policy.lanes.rust.minimumGapMilliseconds+policy.debounceMilliseconds);
 const db=new Database(":memory:");try{const oracle=db.query("select distinct value from json_each(?) order by value").all(JSON.stringify([...rustAdmission.initial,...rustAdmission.newer])).map(row=>(row as {value:string}).value);expect(oracle).toEqual(rustAdmission.expected);expect(calls).toEqual([rustAdmission.initial,oracle]);}finally{db.close();await h.checker.close();}
});

test("rust capacity timeout applies only to inner admission",async()=>{
 const {rustLocalGrantedV1}=await import("../../../../📚️library/🏗️build/🦀️rust-change/🚦️gate/🟦️.ts");let received:unknown,spawned=0;
 const capacity=async(_suite:unknown,_environment:unknown,_body:unknown,_args:unknown,wait:unknown)=>{received=wait;throw Object.assign(Error("capacity-wait-expired"),{code:"capacity-wait-expired"});};
 const run=rustLocalGrantedV1({capacity:capacity as never,waitMilliseconds:321,spawn:async()=>{spawned++;return{exitCode:0,output:""};}} as never);
 const signal=new AbortController().signal;
 await expect(run({root:"/work",overlay:"/work",group:{id:0,crates:["x"],jobs:1,workspace:"Cargo.toml"},phase:"check",signal})).rejects.toThrow("capacity-wait-expired");
 expect(received).toEqual({signal,milliseconds:321});expect(spawned).toBe(0);
});

test("rust capacity timeout cancels only the waiting gate, not admitted work",async()=>{
 const {createTestFileCapacityV1}=await import("../../../../📚️library/🏗️build/🔬️test-file/🛂️capacity/🟦️.ts"),signal=new AbortController().signal;let waitingAborted=false,ran=false;
 const hold=async(options:any,body:any)=>{if(!ran)return await new Promise((_resolve,reject)=>options.control.signal.addEventListener("abort",()=>{waitingAborted=true;reject(options.control.signal.reason);},{once:true}));return body({environment:{},plan:{memoryMegabytes:4096}});};
 const capacity=createTestFileCapacityV1({totalMegabytes:16384,hold:hold as never,write:()=>{}});
 await expect(capacity("rust-gate:check",{},async()=>{throw Error("must not run");},undefined,{signal,milliseconds:20})).rejects.toMatchObject({code:"capacity-wait-expired"});expect(waitingAborted).toBe(true);
 ran=true;expect(await capacity("rust-gate:check",{},async()=>{await new Promise(resolve=>setTimeout(resolve,35));return "completed";},undefined,{signal,milliseconds:20})).toBe("completed");
});

test("a refused reservation preserves edits submitted after the request",async()=>{
 const waiting=Promise.withResolvers<void>(),refuse=Promise.withResolvers<void>();
 let grants=0;
 const h=harness({grant:async(_label,body)=>{if(++grants===1){waiting.resolve();await refuse.promise;throw Error("declined");}return body();}});
 h.checker.note(queued.initial);
 const first=h.advance(policy.debounceMilliseconds);await waiting.promise;
 h.checker.note(queued.checking);refuse.resolve();await first;
 await h.advance(policy.lanes.typescript.minimumGapMilliseconds+policy.debounceMilliseconds);
 expect(h.published[0]?.lanes[0]?.reason).toBe("declined");
 expect(h.calls.map(call=>call.files)).toEqual([queued.checking]);
 await h.checker.close();
});

test("the capacity grant wraps every check and a refused grant leaves the lane unchecked",async()=>{
 const labels:string[]=[];
 const h=harness({grant:async(label,body)=>{labels.push(label);return body();}});
 h.checker.note(["a.ts"]);await h.advance(policy.debounceMilliseconds);
 expect(labels).toEqual(["edit-health typescript"]);
 const refused=harness({grant:async()=>{throw Error("no capacity");}});
 refused.checker.note(["a.ts"]);await refused.advance(policy.debounceMilliseconds);
 expect(refused.published.at(-1)).toMatchObject({status:"unchecked",lanes:[{reason:"no capacity"}]});
});

test("closing cancels the check in flight and publishes nothing after it",async()=>{
 let started!:()=>void;const begun=new Promise<void>(resolve=>{started=resolve;});let seen:AbortSignal|undefined;
 const h=harness({check:(_lane,_files,signal)=>new Promise<EditOutcomeV1>((_,reject)=>{seen=signal;started();signal.addEventListener("abort",()=>reject(Error("aborted")));})});
 h.checker.note(["a.ts"]);
 const running=h.advance(policy.debounceMilliseconds);
 await begun;
 await h.checker.close();await running;
 expect(seen!.aborted).toBe(true);expect(h.published).toEqual([]);expect(h.said).toEqual([]);
 expect(h.checker.note(["a.ts"])).toBe(0);
});

test("the editor is the agent that claims the file, else the previous editor, else unknown",async()=>{
 const h=harness({editors:files=>files.includes("x/a.ts")?["H9","H3"]:[]});
 h.script.push(broken(["x/a.ts"]),broken(["x/a.ts"]));
 h.checker.note(["x/a.ts"]);await h.advance(policy.debounceMilliseconds);
 expect(h.published.at(-1)!.lanes[0]!.agent).toBe("H3, H9");
 h.checker.note(["y/b.ts"]);await h.advance(policy.lanes.typescript.minimumGapMilliseconds);
 expect(h.published.at(-1)!.lanes[0]!.agent).toBe("H3, H9");
 const unnamed=harness({editors:()=>[]});
 unnamed.script.push(broken(["a.ts"]));
 unnamed.checker.note(["a.ts"]);await unnamed.advance(policy.debounceMilliseconds);
 expect(unnamed.published.at(-1)!.lanes[0]!.agent).toBe("unknown");
});

test("records round-trip through the store, torn and foreign records are skipped, and the shape is closed",async()=>{
 const store=scratch();
 try{
  const record=foldEditHealthV1(undefined,"m1","typescript",broken(["a.ts"]),"H1",NOW);
  await writeEditHealthV1(store,record);
  await writeEditHealthV1(store,{...foldEditHealthV1(undefined,"m2","rust",ok,"H2",NOW)});
  expect(await readEditHealthV1(store)).toEqual([record,foldEditHealthV1(undefined,"m2","rust",ok,"H2",NOW)]);
  await Bun.write(join(store,"v1","origins","m2","edit-health.json"),"{\"torn\"");
  await Bun.write(join(store,"v1","origins","m3","edit-health.json"),JSON.stringify({...record,origin:"m1"}));
  expect((await readEditHealthV1(store)).map(row=>row.origin)).toEqual(["m1"]);
  expect(parseEditHealthRecordV1(JSON.stringify({...record,lanes:[{...record.lanes[0],status:"weird"}]}))).toBeUndefined();
  expect(parseEditHealthRecordV1(JSON.stringify({...record,extra:1}))).toBeDefined();
  expect(await readEditHealthV1(join(store,"missing"))).toEqual([]);
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("a peer waits for a broken tree for a bounded time, goes on when it heals, when the wait ends, when the store cannot be read, and stops on cancel",async()=>{
 let clock=NOW;const lines:string[]=[];
 const row=foldEditHealthV1(undefined,"m1","typescript",broken(["a.ts"]),"H1",NOW),healed=foldEditHealthV1(row,"m1","typescript",ok,"H1",NOW+1);
 let reads=0;
 const base={now:()=>clock,sleep:async(milliseconds:number)=>{clock+=milliseconds;},say:(line:string)=>{lines.push(line);}};
 expect(await awaitHealthyTreeV1({...base,read:async()=>[reads++<2?row:healed]})).toBe("healthy");
 expect(lines.length).toBe(2);expect(lines[0]).toContain("m1's broken edit of a.ts (edited by H1)");expect(lines[0]).toContain("defekte Änderung von m1");
 lines.length=0;clock=NOW;
 const live=async()=>[foldEditHealthV1(undefined,"m1","typescript",broken(["a.ts"]),"H1",clock)];
 expect(await awaitHealthyTreeV1({...base,read:live})).toBe("gave-up");
 expect(clock-NOW).toBeGreaterThanOrEqual(policy.maximumWaitMilliseconds);expect(lines.at(-1)).toContain("starting anyway");
 expect(await awaitHealthyTreeV1({...base,read:async()=>{throw Error("nfs stalled");}})).toBe("healthy");
 const controller=new AbortController();controller.abort();
 expect(await awaitHealthyTreeV1({...base,read:live,signal:controller.signal})).toBe("cancelled");
 expect(editHealthDeferralTextV1({origin:"m1",agent:"H1",lane:"typescript",files:["a.ts"],sinceMs:NOW,ageMs:5000})).toContain("H1 auf m1");
});

test("a stalled fleet health read respects the deadline and caller cancellation",async()=>{
 const read=()=>new Promise<readonly EditHealthRecordV1[]>(()=>{});
 const notices:string[]=[];
 const base={read,now:Date.now,sleep:async()=>{},say:(line:string)=>{notices.push(line);}};
 expect(await awaitHealthyTreeV1({...base,limits:{...policy,maximumWaitMilliseconds:20}})).toBe("gave-up");
 expect(notices.at(-1)).toContain("starting anyway");

 const controller=new AbortController();
 const pending=awaitHealthyTreeV1({...base,signal:controller.signal});
 controller.abort();
 expect(await pending).toBe("cancelled");
});

test("the typecheck answer becomes an outcome: failed files from errors and drift, missing packages are inconclusive",()=>{
 const error=(file:string,message:string)=>({file,line:4,code:"TS2307",message});
 expect(editOutcomeOfTypecheckV1({status:"passed",diagnostics:[],drift:[]})).toEqual(ok);
 expect(editOutcomeOfTypecheckV1({status:"failed",diagnostics:[error("a.ts","Cannot find module 'left-pad' or its corresponding type declarations.")],drift:[]})).toEqual({status:"unchecked",files:[],reason:"inputs-missing"});
 const relative=editOutcomeOfTypecheckV1({status:"failed",diagnostics:[error("a.ts","Cannot find module './gone.ts' or its corresponding type declarations."),error("b.ts","x".repeat(900))],drift:[{script:"c.mjs"}]});
 expect(relative).toMatchObject({status:"broken",files:["a.ts","b.ts","c.mjs"]});
 expect(relative.diagnostics![1]!.message).toHaveLength(policy.maximumMessageCharacters);
 expect(editOutcomeOfTypecheckV1({status:"failed",diagnostics:[],drift:[{script:"c.mjs"}]})).toMatchObject({status:"broken",files:["c.mjs"]});
});

test("the claims of this machine name the editors of a file and the real ports publish locally first, name editors and refuse a loaded host",async()=>{
 expect(editorsOfV1([{origin:"m1",agent:"H1",path:"src/"},{origin:"m2",agent:"H2",path:"src/a.ts"},{origin:"m1",agent:"H3",path:"lib/b.ts"}],"m1",["src/a.ts","lib/b.ts","other/c.ts"])).toEqual(["H1","H3"]);
 const worktree=scratch(),store=scratch(),said:EditHealthEventV1[]=[];
 try{
  let load=0;const asked:string[]=[];
  const ports=createEditHealthPortsV1({worktree,storeRoot:store,originId:"m1",say:event=>said.push(event),load:()=>load,claims:()=>[{origin:"m1",agent:"H7",path:"src/"}],runners:{typescript:async(_root,files)=>{asked.push(...files);return ok;},rust:async()=>ok}});
  expect(ports.editors(["src/a.ts"])).toEqual(["H7"]);
  expect(await ports.check("typescript",["src/a.ts"],new AbortController().signal)).toEqual(ok);expect(asked).toEqual(["src/a.ts"]);
  load=100;
  expect(await ports.check("typescript",["src/a.ts"],new AbortController().signal)).toEqual({status:"unchecked",files:[],reason:"load"});
  const record=foldEditHealthV1(undefined,"m1","typescript",broken(["src/a.ts"]),"H7",NOW);
  await ports.publish(record);
  const local=join(worktree,".cache","f",policy.localName);
  expect(existsSync(local)).toBe(true);expect(JSON.parse(readFileSync(local,"utf8"))).toEqual(JSON.parse(JSON.stringify(record)));
  expect(await readEditHealthV1(store)).toEqual([record]);
  rmSync(store,{recursive:true,force:true});
  await Bun.write(store,"not a directory");
  await ports.publish(record);
  expect(JSON.parse(readFileSync(local,"utf8")).status).toBe("broken");
 }finally{rmSync(worktree,{recursive:true,force:true});rmSync(store,{recursive:true,force:true});}
});

test("the runtime builds its checker only for a path of a lane and hands every publication on",async()=>{
 const calls:string[][]=[];let built=0;
 const runtime=createEditHealthRuntimeV1({worktree:"/w",storeRoot:"/s",originId:"m1",say:()=>{},options:{
  get check(){built++;return async(_lane:EditLaneV1,files:readonly string[])=>{calls.push([...files]);return ok;};},
  editors:()=>[],digest:async()=>({}),publish:async()=>{},say:()=>{},after:(milliseconds,run)=>{const timer=setTimeout(run,Math.min(milliseconds,5));return()=>clearTimeout(timer);},now:Date.now
 } as EditHealthPortsV1});
 runtime.note(["README.md"]);await Bun.sleep(20);
 expect(built).toBe(0);
 runtime.note(["a.ts"]);await Bun.sleep(80);
 expect(calls).toEqual([["a.ts"]]);
 await runtime.close();
});

test("a command that works on the failing files never waits for the break it repairs",()=>{
 const record=foldEditHealthV1(undefined,"m1","typescript",broken(["lib/a.ts","lib/deep/b.ts"]),"H1",NOW);
 expect(editHealthWithoutFixesV1([record],"/r",["lib/a.ts"])[0]!.lanes).toEqual([]);
 expect(editHealthWithoutFixesV1([record],"/r",["/r/lib/deep/"])[0]!.lanes).toEqual([]);
 expect(editHealthWithoutFixesV1([record],"/r",["./lib/other.ts","lib"])[0]!.lanes).toEqual([]);
 expect(editHealthWithoutFixesV1([record],"/r",["lib/c.ts","-x"])[0]!.lanes).toHaveLength(1);
 expect(editHealthWithoutFixesV1([record],"/r",[])[0]!.lanes).toHaveLength(1);
});

test("a long command waits in the asked languages, only for a break that is not its own fix, and marks its children as waited",async()=>{
 let clock=NOW;const lines:string[]=[];
 const base={root:"/r",operation:"cargo",paths:["crates/a"],languages:["en"],say:(line:string)=>{lines.push(line);},now:()=>clock,sleep:async(milliseconds:number)=>{clock+=milliseconds;}};
 let reads=0;
 const read=async()=>[reads++<2?foldEditHealthV1(undefined,"m1","typescript",broken(["a.ts"]),"H1",clock):foldEditHealthV1(undefined,"m1","typescript",ok,"H1",clock)];
 const environment:Record<string,string|undefined>={};
 expect(await waitForHealthyTreeV1({...base,environment,read})).toBe("healthy");
 expect(lines[0]).toBe("waiting for m1's broken edit of a.ts (edited by H1)");expect(lines.join("")).not.toContain("defekte");
 expect(environment[policy.waitedVariable]).toBe("1");
 lines.length=0;reads=0;
 expect(await waitForHealthyTreeV1({...base,environment,read})).toBe("skipped");expect(lines).toEqual([]);
 expect(await waitForHealthyTreeV1({...base,read,environment:{[policy.switchVariable]:"off"}})).toBe("skipped");
 expect(await waitForHealthyTreeV1({...base,read,environment:{},operation:"show"})).toBe("skipped");
 expect(await waitForHealthyTreeV1({...base,read,environment:{},paths:["a.ts"]})).toBe("healthy");
 expect(lines).toEqual([]);
 expect(await waitForHealthyTreeV1({...base,environment:{},read:async()=>{throw Error("nfs stalled");}})).toBe("healthy");
 expect(await waitForHealthyTreeV1({...base,environment:{}})).toBe("skipped");
 const failedEnvironment:Record<string,string|undefined>={};
 const brokenRead=async()=>[foldEditHealthV1(undefined,"m1","typescript",broken(["a.ts"]),"H1",clock)];
 await expect(waitForHealthyTreeV1({...base,read:brokenRead,environment:failedEnvironment,say:()=>{throw Error("notice failed");}})).rejects.toThrow("notice failed");
 expect(failedEnvironment[policy.waitedVariable]).toBe("1");

});

test("the store of a machine is named by the variable first, then by the machine file, else the command does not wait",async()=>{
 const root=scratch();
 try{
  expect(editHealthStoreRootV1(root,{})).toBeUndefined();
  await Bun.write(join(root,".cache","f","machine.json"),JSON.stringify({storeRoot:"/mnt/store"}));
  expect(editHealthStoreRootV1(root,{})).toBe("/mnt/store");
  expect(editHealthStoreRootV1(root,{[policy.storeVariable]:"/env/store"})).toBe("/env/store");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the TypeScript compiler inherits the one retained edit-health admission",async()=>{
 const directory=scratch(),controller=new AbortController(),timeout=setTimeout(()=>controller.abort(Error("nested admission waited")),3000);
 const environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY_GRANT:"stale-grant-0000"};
 const {reserveRootCommandCapacityV1}=await import("../../../../📚️library/🏗️build/🌡️host-capacity/🟦️.ts");
 const {withTypecheckCompilerCapacityV1}=await import("../../../../📚️library/🏗️build/🔬️typecheck/🛂️capacity/🟦️.ts");
 const reserve=(input:{label:string;megabytes?:number;retainReservation?:boolean;observe?:(pid:number)=>Promise<number|null>;signal:AbortSignal})=>reserveRootCommandCapacityV1({...input,directory,environment,sample:async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:10,openFilesMaximum:10000,attachedImages:0},swappedOutMegabytes:0}),write:()=>undefined});
 const previous=process.env.SEMIO_HOST_CAPACITY_DIRECTORY;process.env.SEMIO_HOST_CAPACITY_DIRECTORY=directory;
 try{
  await runEditHealthGrantV1("edit-health typescript",async inherited=>{
   expect(inherited?.SEMIO_HOST_CAPACITY_GRANT).toBeDefined();expect(inherited?.SEMIO_HOST_CAPACITY_GRANT).not.toBe(environment.SEMIO_HOST_CAPACITY_GRANT);
   await withTypecheckCompilerCapacityV1({...environment,...inherited},controller.signal,async child=>{
    expect(child.SEMIO_HOST_CAPACITY_GRANT).toBe(inherited?.SEMIO_HOST_CAPACITY_GRANT);
    const grants=readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json"));expect(grants).toHaveLength(1);
    expect(JSON.parse(readFileSync(join(directory,"grants",grants[0]!),"utf8"))).toMatchObject({reservedMegabytes:4608,priority:"batch",retainReservation:true});
    expect(readdirSync(join(directory,"queue")).filter(name=>name.endsWith(".json"))).toHaveLength(0);
   });
  },controller.signal,reserve);
 }finally{if(previous===undefined)delete process.env.SEMIO_HOST_CAPACITY_DIRECTORY;else process.env.SEMIO_HOST_CAPACITY_DIRECTORY=previous;clearTimeout(timeout);rmSync(directory,{recursive:true,force:true});}
},10000);

test("edit health sizes TypeScript from measured capacity and never runs after denied admission",async()=>{
 const empty=scratch(),previous=process.env.SEMIO_HOST_CAPACITY_DIRECTORY;process.env.SEMIO_HOST_CAPACITY_DIRECTORY=empty;
 try{
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️capacity.py")],{input:JSON.stringify(capacityFixture),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(capacityFixture.cases.map(row=>[row.megabytes,row.granted?"done":"refused",row.priority]));
 const signal=new AbortController().signal,seen:{label:string;megabytes?:number;priority?:string;retainReservation?:boolean;observe?:(pid:number)=>Promise<number|null>}[]=[],released:string[]=[];
 let permitted=true,ran=0;
 const reserve=(input:{label:string;megabytes?:number;retainReservation?:boolean;signal:AbortSignal})=>{seen.push(input);return{granted:Promise.resolve(permitted?{jobs:1,megabytes:input.megabytes??768,environment:{SEMIO_HOST_CAPACITY_GRANT:"original-grant"}}:undefined),release:()=>released.push(input.label),ended:async()=>{}};};
 for(const row of capacityFixture.cases){
  permitted=row.granted;
  const action=()=>runEditHealthGrantV1(row.label,async environment=>{ran++;expect(environment?.SEMIO_HOST_CAPACITY_GRANT??null).toBe(row.inherit?"original-grant":null);return "done";},signal,reserve);
  if(row.granted)expect(await action()).toBe("done");else await expect(action()).rejects.toThrow("capacity");
  expect(seen.at(-1)?.megabytes??null).toBe(row.megabytes);
  expect(seen.at(-1)?.priority).toBe(row.priority);
  expect(seen.at(-1)?.retainReservation??false).toBe(row.inherit);
  if(row.inherit){expect(typeof await seen.at(-1)?.observe?.(process.pid)).toBe("number");expect(await seen.at(-1)?.observe?.(2147483646)).toBeNull();}
 }
 expect(ran).toBe(capacityFixture.cases.filter(row=>row.granted).length);
 expect(released).toHaveLength(capacityFixture.cases.length);
 }finally{if(previous===undefined)delete process.env.SEMIO_HOST_CAPACITY_DIRECTORY;else process.env.SEMIO_HOST_CAPACITY_DIRECTORY=previous;rmSync(empty,{recursive:true,force:true});}
});

import transpileOnly from "./🔣️transpile-only.json";
const laneRecord=(lane:EditLaneV1,files:readonly string[]):EditHealthRecordV1=>foldEditHealthV1(undefined,"m1",lane,files.length===0?{status:"broken",files:[]}:broken(files),"H1",NOW);

test("a broken lane stays for a command only when its failing files can matter to it, in every case of the fixture",()=>{
 for(const row of fixture.relevances){
  const records=[row.broken.reduce<EditHealthRecordV1|undefined>((record,lane)=>foldEditHealthV1(record,"m1",lane.lane as EditLaneV1,lane.files.length===0?{status:"broken",files:[]}:broken(lane.files),"H1",NOW),undefined)!];
  const lanes=editHealthWithinScopeV1(records,(row.scope??undefined)as EditHealthScopeV1|undefined)[0]!.lanes.map(lane=>lane.lane);
  expect(lanes,row.id).toEqual([...row.kept].sort() as never);
 }
});

test("a scope never hides lanes that are not broken and is never required",()=>{
 const healthy=foldEditHealthV1(undefined,"m1","typescript",ok,"H1",NOW),scope=fixture.relevances[1]!.scope as EditHealthScopeV1;
 expect(editHealthWithinScopeV1([healthy],scope)[0]!.lanes).toHaveLength(1);
 const record=laneRecord("typescript",["other/z.ts"]);
 expect(editHealthWithinScopeV1([record],undefined)).toEqual([record]);
 expect(editHealthWithinScopeV1([record],{version:1,proof:"named-tests",lanes:{}})[0]!.lanes).toHaveLength(1);
});

test("the scope of every resolution is the one of the fixture and satisfies the closed schema",()=>{
 const check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Scope"});
 for(const row of fixture.resolutions){
  const root=scratch();
  try{
   for(const[name,text]of Object.entries(row.files)){const target=join(root,name);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,text);}
   const scope=snapshotEditHealthScopeV1({root,cwd:resolve(root,row.cwd),operation:row.operation});
   expect(scope??null,row.id).toEqual(row.scope as never);
   if(scope!==undefined)expect(check(scope),JSON.stringify(check.errors)).toBe(true);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("the import closure of a named test equals the one of the Bun transpiler on static fixtures",()=>{
 const row=fixture.resolutions.find(row=>row.id==="exact-test-closure-and-member")!,root=scratch();
 try{
  for(const[name,text]of Object.entries(row.files)){const target=join(root,name);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,text);}
  const transpiler=new Bun.Transpiler({loader:"ts"}),entry=row.operation[1]!,seen=new Set([entry]),queue=[entry];
  for(let at=0;at<queue.length;at++){
   const file=queue[at]!;
   for(const found of transpiler.scanImports(readFileSync(join(root,file),"utf8"))){
    const target=relative(root,resolve(root,dirname(file),found.path)).split("\\").join("/");
    if(!seen.has(target)){seen.add(target);queue.push(target);}
   }
  }
  expect(snapshotEditHealthScopeV1({root,cwd:root,operation:row.operation})!.lanes.typescript!.files).toEqual([...seen].sort());
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a scoped wait goes on at once for a disjoint break, waits for a reachable or unproven one, and computes its proof only when something is broken",async()=>{
 let clock=NOW;const lines:string[]=[];
 const scope=fixture.relevances[1]!.scope as EditHealthScopeV1;
 const base={root:"/r",operation:"typecheck",paths:["m/x/🧪️tests/🟦️.ts"],languages:["en"],say:(line:string)=>{lines.push(line);},now:()=>clock,sleep:async(milliseconds:number)=>{clock+=milliseconds;}};
 const disjoint=async()=>[foldEditHealthV1(undefined,"m1","typescript",broken(["other/z.ts"]),"H1",clock)];
 expect(await waitForHealthyTreeV1({...base,environment:{},read:disjoint,scope})).toBe("healthy");
 expect(lines).toEqual([]);expect(clock).toBe(NOW);
 const reachable=async()=>[foldEditHealthV1(undefined,"m1","typescript",broken(["shared/b.ts"]),"H1",clock)];
 expect(await waitForHealthyTreeV1({...base,environment:{},read:reachable,scope})).toBe("gave-up");
 expect(clock-NOW).toBeGreaterThanOrEqual(policy.maximumWaitMilliseconds);
 clock=NOW;lines.length=0;
 expect(await waitForHealthyTreeV1({...base,environment:{},read:disjoint})).toBe("gave-up");
 clock=NOW;
 let computed=0;
 expect(await waitForHealthyTreeV1({...base,environment:{},read:async()=>[foldEditHealthV1(undefined,"m1","typescript",ok,"H1",clock)],scope:()=>{computed++;return scope;}})).toBe("healthy");
 expect(computed).toBe(0);
 expect(await waitForHealthyTreeV1({...base,environment:{},read:disjoint,scope:()=>{computed++;return scope;}})).toBe("healthy");
 expect(computed).toBe(1);
 expect(await waitForHealthyTreeV1({...base,environment:{},read:disjoint,scope:async()=>{computed++;return scope;}})).toBe("healthy");
 expect(computed).toBe(2);
 const lockScope:EditHealthScopeV1={version:1,proof:"cargo-workspace-lock",lanes:{typescript:{files:[],directories:[]}}};
 expect(await waitForHealthyTreeV1({...base,environment:{},operation:"cargo",read:disjoint,scope:lockScope})).toBe("healthy");
 const rust=async()=>[foldEditHealthV1(undefined,"m1","rust",broken(["crate/a.rs"]),"H1",clock)];
 expect(await waitForHealthyTreeV1({...base,environment:{},operation:"cargo",read:rust,scope:lockScope})).toBe("gave-up");
 clock=NOW;
 expect(await waitForHealthyTreeV1({...base,environment:{},read:disjoint,scope:()=>{throw Error("resolver failed");}})).toBe("gave-up");
 clock=NOW;
 expect(await waitForHealthyTreeV1({...base,environment:{},read:disjoint,scope:()=>undefined})).toBe("gave-up");
 const controller=new AbortController();controller.abort();
 clock=NOW;
 expect(await waitForHealthyTreeV1({...base,environment:{},read:reachable,scope,signal:controller.signal})).toBe("cancelled");
 expect(await waitForHealthyTreeV1({...base,environment:{[policy.switchVariable]:"off"},read:reachable,scope})).toBe("skipped");
});

const sha=(text:string):string=>new Bun.CryptoHasher("sha256").update(text).digest("hex");

test("a report bound to other bytes than the checkout holds is dropped, in every case of the fixture, and the digests are the ones of a third-party hasher",()=>{
 for(const row of fixture.stalenesses){
  const listed=("listed"in row?row.listed:Object.keys(row.reported))as string[],reported=row.reported as Record<string,string>,local=row.local as Record<string,string>;
  const lane={...foldEditHealthV1(undefined,"m1",row.lane as EditLaneV1,{status:"broken",files:listed,digests:Object.fromEntries(Object.entries(reported).map(([file,text])=>[file,sha(text)]))},"H1",NOW).lanes[0]!};
  const [out]=editHealthWithoutStaleV1([{version:1,origin:"m1",atMs:NOW,status:"broken",lanes:[lane]}],file=>file in local?sha(local[file]!):undefined);
  expect(out!.lanes.length===0?null:out!.lanes[0]!.files,row.id).toEqual(row.kept as never);
 }
});

test("the digests of the adapter are SHA-256 of the bytes on disk and skip a file that cannot be read",async()=>{
 const root=scratch();
 try{
  writeFileSync(join(root,"a.ts"),"export const a=1;\n");
  expect(await editHealthDigestsV1(root,["a.ts","missing.ts"])).toEqual({"a.ts":sha("export const a=1;\n")});
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a checker binds every broken report to the bytes of its files and a lane that checks clean binds none",async()=>{
 const h=harness({digest:async files=>Object.fromEntries(files.map(file=>[file,sha(file)]))});
 h.script.push(broken(["b.ts","a.ts"]));
 h.checker.note(["a.ts"]);await h.advance(policy.debounceMilliseconds+1);await h.checker.settled();
 const lane=h.published.at(-1)!.lanes[0]!;
 expect(lane.digests).toEqual({"a.ts":sha("a.ts"),"b.ts":sha("b.ts")});
 expect(validRecord(h.published.at(-1))).toBe(true);
});

test("a wait does not wait for a remote report whose file changed since, but waits while the bytes still match, and gives up with a proceed outcome",async()=>{
 const root=scratch();let clock=NOW;const lines:string[]=[];
 try{
  writeFileSync(join(root,"a.ts"),"export const a:number=1;\n");
  const report=(text:string)=>async()=>[foldEditHealthV1(undefined,"g1-m07","typescript",{status:"broken",files:["a.ts"],digests:{"a.ts":sha(text)}},"H1",clock)];
  const base={root,operation:"test-file",paths:["other.ts"],languages:["en","de"],environment:{},say:(line:string)=>{lines.push(line);},now:()=>clock,sleep:async(milliseconds:number)=>{clock+=milliseconds;}};
  expect(await waitForHealthyTreeV1({...base,read:report("export const a:number='x';\n")})).toBe("healthy");
  expect(lines).toEqual([]);expect(clock).toBe(NOW);
  expect(await waitForHealthyTreeV1({...base,environment:{},read:report("export const a:number=1;\n")})).toBe("gave-up");
  expect(clock-NOW).toBeGreaterThanOrEqual(policy.maximumWaitMilliseconds);
  expect(lines.some(line=>line.includes("starting anyway")&&line.includes("starte trotzdem"))).toBe(true);
  rmSync(join(root,"a.ts"));clock=NOW;
  expect(await waitForHealthyTreeV1({...base,environment:{},read:report("export const a:number=1;\n")})).toBe("healthy");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a cargo proof lets neither the sealed door nor a tool test outside the crate closure gate, and names only the files that matter",()=>{
 const scope=fixture.relevances.find(row=>row.id==="cargo-typescript-file-inside-a-crate-still-waits")!.scope as EditHealthScopeV1;
 const tool="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📍️establish/🧪️tests/🟦️.ts";
 const record=laneRecord("typescript",["📜️script.ts",tool]);
 expect(editHealthWithinScopeV1([record],scope)[0]!.lanes).toHaveLength(0);
 const mixed=laneRecord("typescript",["📜️script.ts",tool,"m/c/build.ts"]);
 expect(editHealthWithinScopeV1([mixed],scope)[0]!.lanes[0]!.files).toEqual(["m/c/build.ts"]);
});

test("a capacity admission that never answers is bounded, cancelled through its signal and the check is skipped without running",async()=>{
 let aborted=false,ran=0,released=0;
 const reserve=(input:{label:string;signal:AbortSignal})=>{input.signal.addEventListener("abort",()=>{aborted=true;},{once:true});return{granted:new Promise<never>(()=>{}),release:()=>{released++;},ended:async()=>{}};};
 const started=Date.now();
 await expect(runEditHealthGrantV1("edit-health typescript",async()=>{ran++;return "done";},new AbortController().signal,reserve as never,60)).rejects.toThrow("did not answer within");
 expect(Date.now()-started).toBeLessThan(3000);expect(aborted).toBe(true);expect(ran).toBe(0);expect(released).toBe(1);
 expect(policy.admissionMilliseconds).toBe(900_000);
});

test("a command that runs TypeScript without checking types waits only for breaks that stop a module from loading",()=>{
 for(const row of transpileOnly.cases){
  const diagnostics=row.codes.map((code,index)=>({file:"a/b.ts",line:index+1,code,message:"m"})),record=foldEditHealthV1(undefined,"m1",row.lane as EditLaneV1,{status:"broken",files:["a/b.ts"],diagnostics},"H1",NOW);
  expect(editHealthWithoutTypeErrorsV1([record],row.operation).flatMap(entry=>entry.lanes).length>0,row.id).toBe(row.expected);
 }
});

/** 📏️ The TypeScript lane is sized by the learned class of the typecheck gate, never by a fixed 4096 MB: cold it asks for the declared compiler floor (minimum heap plus child start, 4608 MB, above the 2048 MB gate default), and a typecheck that measured more is admitted at more. */
test("edit health sizes the TypeScript lane from the learned typecheck gate",()=>{
 const empty:HostEstimateStoreV1={version:1,classes:{}},now=1_800_000_000_000,cold=editHealthTypescriptMegabytesV1(now,empty);
 expect(cold).toBe(typecheckPolicy.compiler.heap.minimumMegabytes+hostPolicy.memory.childStartMegabytes!);expect(cold).toBe(4608);
 expect(cold).toBeGreaterThan(hostPolicy.gates.typecheck.megabytes);
 const taught=Array.from({length:5}).reduce<HostEstimateStoreV1>((held,_,index)=>recordHostOutcomeV1(hostPolicy,held,hostGateLineageV1("typecheck"),{operation:"exec",jobs:1,peakMegabytes:900,defaultMegabytes:hostPolicy.gates.typecheck.megabytes,activeMilliseconds:30000,peakAtMilliseconds:20000,endedAtMs:now-index*1000,keepPeak:true}),empty);
 expect(editHealthTypescriptMegabytesV1(now,taught)).toBeGreaterThanOrEqual(cold);
});

test("a break outside the command's proven scope is reported once as a non-blocking note and never waited for",async()=>{
 let clock=NOW;const lines:string[]=[],notes:string[]=[];
 const read=async()=>[foldEditHealthV1(undefined,"m1","typescript",{status:"broken",files:["peer/x.ts"],diagnostics:[{file:"peer/x.ts",line:1,code:"TS1005",message:"';' expected."}],digests:{"peer/x.ts":"d1"}},"H1",clock)];
 const scope={version:1 as const,proof:"named-tests-widened" as const,lanes:{typescript:{files:["mine/a.ts"],directories:["mine"]}}};
 const result=await waitForHealthyTreeV1({root:"/r",operation:"test-file",paths:["mine/a.ts"],languages:["en"],say:line=>{lines.push(line);},note:line=>{notes.push(line);},now:()=>clock,sleep:async(milliseconds:number)=>{clock+=milliseconds;},environment:{},read,scope,digest:async()=>({"peer/x.ts":"d1"})});
 expect(result).toBe("healthy");expect(lines).toEqual([]);
 expect(notes).toEqual(["1 broken file(s) of m1 lie outside everything this command reads (peer/x.ts); not waiting for them"]);
});
