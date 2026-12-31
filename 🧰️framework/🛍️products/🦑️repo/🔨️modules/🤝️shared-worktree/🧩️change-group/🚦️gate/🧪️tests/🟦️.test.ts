/** 🧪️ The compile gate of a closed change set: the shared vectors for plan, blame and verdict (also played by the Python oracle), and the run with a fake port and a fake clock.
 * @see ../🧬️schema/🔣️.json */
import {describe,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {GATE_POLICY_V1,GateRefusalV1,gateBlameV1,gatePlanV1,gateQueryV1,gateTextV1,gateVerdictV1,runGateV1,type GatePortsV1,type GateProgressV1,type GateRunV1} from "../🟦️.ts";
import {gateResultV1} from "../🛰️fleet/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import {textsProblemV1} from "../../../🛡️resilience/🟦️.ts";
import catalogue from "../📖️texts/🔣️.json";
import vectors from "./🧫️fixtures/🔣️.json";

const valid=(definition:string,value:unknown):boolean=>new Ajv({strict:false}).compile({$ref:`#/definitions/${definition}`,definitions:schema.definitions})(value) as boolean;

describe("vectors",()=>{
 test("schema-valid fixtures and policy",()=>{expect([valid("Vectors",vectors),valid("GatePolicy",GATE_POLICY_V1)]).toEqual([true,true]);});
 test.each(vectors.plan)("plan $id",row=>{
  const present=new Set(row.present);
  expect(gateQueryV1(row.members,present)).toEqual(row.query);
  expect(gatePlanV1(row.members,present,row.facts as never)).toEqual(row.checks as never);
 });
 test.each(vectors.blame)("blame $id",row=>{expect(gateBlameV1(row.check as never,new Set(row.members),row.path)).toBe(row.blame as never);});
 test.each(vectors.verdict)("verdict $id",row=>{expect(gateVerdictV1(row.state as never)??null).toEqual(row.verdict as never);});
 test.each(vectors.answer)("answer $id",row=>{
  const check={id:row.kind,kind:row.kind as "typecheck"|"cargo",paths:row.members,scope:Object.keys(row.scope)},run=gateResultV1(check,{kind:"done",origin:"w1",result:row.result,exitCode:0,stderr:"",streamed:false,seconds:1} as never,"hub",GATE_POLICY_V1,{workspace:"w/Cargo.toml",names:new Map(Object.entries(row.scope) as [string,string][])});
  if(run.kind==="held")throw Error(run.reason);
  const state={members:row.members,checks:[check],results:run.kind==="none"?{}:{[check.id]:{errors:run.errors,blocked:run.blocked}},green:{},causes:run.kind==="none"?{[check.id]:run.cause}:{},changed:[],expired:true};
  expect(gateVerdictV1(state)?.kind).toBe(row.verdict as never);
 });
 test("the Python oracle agrees with every vector",()=>{
  const ran=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py"),join(import.meta.dir,"🧫️fixtures","🔣️.json"),join(import.meta.dir,"..","🧬️schema","🔣️.json")],{encoding:"utf8"});
  expect([ran.stderr,JSON.parse(ran.stdout)]).toEqual(["",{cases:vectors.plan.length+vectors.blame.length+vectors.verdict.length+vectors.answer.length,failures:[]}]);
 });
 test("every reason has a text in English and German",()=>{
  const texts=catalogue.messages;
  expect(textsProblemV1(catalogue)).toBeNull();
  for(const key of Object.keys(texts))expect([gateTextV1(key as never).en.length>0,gateTextV1(key as never).de.length>0]).toEqual([true,true]);
  for(const row of vectors.verdict)if(row.verdict!==null)expect(Object.keys(texts)).toContain(row.verdict.reason);
 });
});

/** ⏱️ A clock that jumps to the next sleeper as soon as everything else is idle. */
const clockV1=()=>{
 let time=0;const sleepers:{at:number;wake:()=>void}[]=[];
 return {
  now:()=>time,
  sleep:(milliseconds:number,signal?:AbortSignal)=>new Promise<void>((wake,fail)=>{const row={at:time+milliseconds,wake};sleepers.push(row);signal?.addEventListener("abort",()=>{const at=sleepers.indexOf(row);if(at>=0)sleepers.splice(at,1);fail(signal.reason);},{once:true});}),
  async drive<T>(work:Promise<T>):Promise<T>{
   let done=false;void work.finally(()=>{done=true;}).catch(()=>{});
   while(!done){await new Promise(next=>setImmediate(next));if(done||!sleepers.length)continue;sleepers.sort((left,right)=>left.at-right.at);const row=sleepers.shift()!;time=row.at;row.wake();}
   return work;
  },
 };
};

const passed:GateRunV1={kind:"done",errors:[],blocked:[]},none=(cause:"no-worker"|"refused"|"worker-lost"):GateRunV1=>({kind:"none",cause,reason:cause});
const set={group:"g",members:["m/a.ts"]};
const portsV1=(overrides:Partial<GatePortsV1>={})=>{
 const clock=clockV1(),progress:GateProgressV1[]=[],calls:string[]=[],hashes=new Map([["m/a.ts","1"]]);
 const ports:GatePortsV1={now:clock.now,sleep:clock.sleep,hash:path=>hashes.get(path)??null,plan:async()=>({importers:{},owners:{},crates:[]}),run:async check=>{calls.push(check.id);return passed;},greenBefore:async()=>({kind:"done",green:[]}),progress:event=>progress.push(event),...overrides};
 return {clock,progress,calls,hashes,ports,run:(input:Parameters<typeof runGateV1>[0]=set,signal=new AbortController().signal)=>clock.drive(runGateV1(input,ports,signal))};
};

describe("run",()=>{
 test("a green check passes and reports progress",async()=>{
  const it=portsV1();
  expect(await it.run()).toEqual({kind:"passed",reason:"passed",problems:[]});
  expect([it.calls,it.progress.map(event=>event.stage)]).toEqual([["typecheck"],["planned","checking","done"]]);
 });
 test("documents ask no port for a check",async()=>{
  const it=portsV1({plan:async()=>{throw Error("not asked");}});
  expect((await it.run({group:"g",members:["a.md"]})).reason).toBe("nothing");
  expect(it.calls).toEqual([]);
 });
 test("a set with missing files is refused before anything runs",async()=>{
  const it=portsV1();
  await expect(it.run({...set,missing:[{path:"m/b.ts",reason:"missing-file"}]})).rejects.toBeInstanceOf(GateRefusalV1);
  expect(it.calls).toEqual([]);
 });
 test("a lost worker is retried and the next one decides",async()=>{
  let asked=0;
  const it=portsV1({run:async()=>++asked<3?none("worker-lost"):passed});
  expect((await it.run()).kind).toBe("passed");
  expect([asked,it.clock.now()]).toEqual([3,2*GATE_POLICY_V1.retryMs]);
 });
 test("a throwing port counts as a lost worker",async()=>{
  const it=portsV1({run:async()=>{throw Error("boom");}});
  expect(await it.run()).toMatchObject({kind:"unchecked",cause:"worker-lost",detail:"Error: boom"});
 });
 test.each(["no-worker","refused","worker-lost"] as const)("%s until the deadline leaves unchecked with that cause",async cause=>{
  const it=portsV1({run:async()=>none(cause)});
  expect(await it.run()).toMatchObject({kind:"unchecked",cause,detail:cause});
  expect(it.clock.now()).toBe(GATE_POLICY_V1.deadlineMs);
 });
 test("a check that never answers ends as timeout after ten minutes and is aborted",async()=>{
  let stopped=false;
  const it=portsV1({run:(_,signal)=>new Promise(()=>{signal.addEventListener("abort",()=>{stopped=true;});})});
  expect(await it.run()).toMatchObject({kind:"unchecked",cause:"timeout"});
  expect([it.clock.now(),stopped]).toEqual([600000,true]);
 });
 test("an edit during the check is stale at the next look",async()=>{
  const it=portsV1({run:()=>new Promise(()=>{it.hashes.set("m/a.ts","2");})});
  expect((await it.run()).kind).toBe("stale");
  expect(it.clock.now()).toBe(GATE_POLICY_V1.watchMs);
 });
 test("an importer that was green makes the set red; the baseline is asked for that file only",async()=>{
  const asked:string[][]=[],error={path:"n/user.ts",reason:"TS2: y"};
  const it=portsV1({run:async()=>({kind:"done",errors:[error],blocked:[]}),greenBefore:async(_,files)=>{asked.push([...files]);return {kind:"done",green:files};}});
  expect(await it.run()).toEqual({kind:"red",reason:"red",problems:[error]});
  expect(asked).toEqual([["n/user.ts"]]);
 });
 test("a red member stays red when another check never answers",async()=>{
  const error={path:"m/a.ts",reason:"TS1: x"};
  const it=portsV1({plan:async()=>({importers:{},owners:{"c/src/lib.rs":"c"},crates:[{name:"c",manifest:"c/Cargo.toml",directory:"c",workspace:"Cargo.toml",dependents:[]}]}),run:check=>check.kind==="typecheck"?Promise.resolve({kind:"done",errors:[error],blocked:[]}):new Promise(()=>{})});
  it.hashes.set("c/src/lib.rs","1");
  expect((await it.run({group:"g",members:["m/a.ts","c/src/lib.rs"]})).kind).toBe("red");
  expect(it.clock.now()).toBe(0);
 });
 test("the signal stops everything",async()=>{
  const stop=new AbortController();let stopped=false;
  const it=portsV1({run:(_,signal)=>new Promise(()=>{signal.addEventListener("abort",()=>{stopped=true;});stop.abort(Error("stop"));})});
  await expect(it.run(set,stop.signal)).rejects.toThrow("stop");
  expect(stopped).toBe(true);
 });
});

