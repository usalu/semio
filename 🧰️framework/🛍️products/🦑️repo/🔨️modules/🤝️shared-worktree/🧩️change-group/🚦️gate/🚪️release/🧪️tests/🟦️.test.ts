/** 🧪️ The compile gate in the release path: the shared cases through the guard (also decided by the Python oracle), an edit during the check, a red answer that does not expire, the wait that frees only this gate. Temporary folders, fake ports and clocks.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import {typescriptFactsV1} from "../../../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {conflictedV1} from "../../../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {groupEventsV1,openGroupsV1,releaseCountsV1,releaseGroupV1} from "../../../🟦️.ts";
import {GUARD_SWITCH_PATH_V1,guardStateV1,guardTurnV1} from "../../../🛡️guard/🟦️.ts";
import {runChangeCommandV1} from "../../../✍️change/🟦️.ts";
import type {GuardWiringV1} from "../../../🛡️guard/🟦️.ts";
import groupSchema from "../../../🧬️schema/🔣️.json";
import {GATE_POLICY_V1,type GatePortsV1,type GateRunV1} from "../../🟦️.ts";
import {gateRequestV1} from "../../🛰️fleet/🟦️.ts";
import {compileGateV1,type CompileGateV1,type CompileStateV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"compile-release-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const holding=(root:string):void=>write(root,GUARD_SWITCH_PATH_V1,JSON.stringify({mode:"hold",machines:["*"]}));
const settled=()=>new Promise(done=>setTimeout(done,20));

/** 🎭️ A gate whose answers the test sets. */
function told(){
 let state:CompileStateV1={state:"pending",reason:"pending",problems:[]};
 const asked:string[][]=[];
 const gate:CompileGateV1={peek:members=>{asked.push([...members]);return state;},known:()=>state,settle:async()=>state,changed:()=>{},stop:()=>{}};
 return{gate,asked,say:(verdict:string)=>{state=verdict==="none"?{state:"pending",reason:"pending",problems:[]}:{state:verdict as "passed",reason:verdict==="unchecked"?"uncheckedNoWorker":verdict,problems:verdict==="red"?[{path:"a.ts",reason:"compile:TS1: broken"}]:[]};}};
}
const at=(milliseconds:number,compile:CompileGateV1)=>({now:()=>milliseconds,holds:true,compile});

test("the cases through the guard: leaves, how it is counted and why it is held",()=>{
 for(const row of fixture.cases){
  const root=temp(),state=guardStateV1(),{gate,asked,say}=told();
  write(root,"a.ts",row.missing?'import "./gone.ts";\n':"export {};\n");say(row.verdict);
  guardTurnV1(root,state,["a.ts"],typescriptFactsV1,at(1000,gate));
  guardTurnV1(root,state,[],typescriptFactsV1,at(4000,gate));
  const left=groupEventsV1(root).find(event=>event.event==="group-released");
  expect([row.name,!conflictedV1(root,"a.ts"),left?.how??null,openGroupsV1(groupEventsV1(root))[0]?.held??null,asked.length>0]).toEqual([row.name,row.leaves,row.how,row.held,row.asked]);
 }
});

test("a red set stays however long it takes and is not freed by any other way out",()=>{
 const root=temp(),state=guardStateV1(),{gate,say}=told();
 write(root,"a.ts","export {};\n");say("red");
 guardTurnV1(root,state,["a.ts"],typescriptFactsV1,at(1000,gate));
 expect(guardTurnV1(root,state,[],typescriptFactsV1,at(4000,gate)).map(notice=>[notice.event,notice.causes![0]!.reason])).toEqual([["held","compile-error"]]);
 guardTurnV1(root,state,[],typescriptFactsV1,at(90_000_000,gate));
 const[set]=openGroupsV1(groupEventsV1(root));
 for(const how of ["passed","unchecked"] as const)expect(()=>releaseGroupV1(root,set!,"group-released",{how})).toThrow();
 expect([conflictedV1(root,"a.ts"),set!.held]).toEqual([true,"compile"]);
 releaseGroupV1(root,set!,"group-released",{how:"by-hand",reason:"test"});
 expect([conflictedV1(root,"a.ts"),releaseCountsV1(groupEventsV1(root)).at(-1)!.byHand]).toEqual([false,1]);
});

/** 🧪️ Ports of a fake fleet with a fake clock: every run waits until the test answers it. */
function fleet(root:string){
 let time=0;
 const sleepers:{at:number;wake:()=>void}[]=[],runs:{paths:readonly string[];answer:(run:GateRunV1)=>void}[]=[];
 const ports=(members:readonly string[]):GatePortsV1=>({
  now:()=>time,hash:path=>{try{return new Bun.CryptoHasher("sha256").update(readFileSync(join(root,path))).digest("hex");}catch{return null;}},
  sleep:(milliseconds,signal)=>new Promise<void>((wake,fail)=>{sleepers.push({at:time+milliseconds,wake});signal?.addEventListener("abort",()=>fail(signal.reason),{once:true});}),
  plan:async()=>({importers:{},owners:{},crates:[]}),
  run:(check,signal)=>new Promise<GateRunV1>((answer,fail)=>{runs.push({paths:check.paths,answer});signal.addEventListener("abort",()=>fail(signal.reason),{once:true});}),
  greenBefore:async()=>({kind:"done",green:[]})
 });
 const pass=async(milliseconds:number):Promise<void>=>{time+=milliseconds;for(const sleeper of sleepers.splice(0))if(sleeper.at<=time)sleeper.wake();else sleepers.push(sleeper);await settled();};
 return{gate:compileGateV1(root,ports,()=>time),runs,pass};
}
const red:GateRunV1={kind:"done",errors:[{path:"a.ts",reason:"TS1: broken"}],blocked:[]},green:GateRunV1={kind:"done",errors:[],blocked:[]};

test("an edit during the check drops the old verdict and checks the new content",async()=>{
 const root=temp(),{gate,runs,pass}=fleet(root);
 write(root,"a.ts","export const a=1;\n");
 expect(gate.peek(["a.ts"]).state).toBe("pending");await settled();
 write(root,"a.ts","export const a=2;\n");
 expect(gate.peek(["a.ts"]).state).toBe("pending");await settled();
 runs[0]!.answer(red);await pass(0);
 expect([runs.length,gate.known(["a.ts"]).state]).toEqual([2,"pending"]);
 runs[1]!.answer(green);await pass(0);
 expect(gate.known(["a.ts"]).state).toBe("passed");
 gate.stop();
});

test("a red answer is kept until a member changes",async()=>{
 const root=temp(),{gate,runs,pass}=fleet(root);
 write(root,"a.ts","export const a=1;\n");
 gate.peek(["a.ts"]);await settled();runs[0]!.answer(red);await pass(0);
 await pass(GATE_POLICY_V1.deadlineMs*10);
 expect([gate.peek(["a.ts"]).state,gate.known(["a.ts"]).problems,runs.length]).toEqual(["red",[{path:"a.ts",reason:"compile:TS1: broken"}],1]);
 write(root,"a.ts","export const a=2;\n");
 expect(gate.peek(["a.ts"]).state).toBe("pending");
 gate.stop();
});

test("a fleet that never answers leaves the set unchecked after the wait, not before",async()=>{
 const root=temp(),{gate,pass}=fleet(root);
 write(root,"a.ts","export const a=1;\n");
 gate.peek(["a.ts"]);await settled();
 await pass(GATE_POLICY_V1.deadlineMs-1);
 expect(gate.known(["a.ts"]).state).toBe("pending");
 await pass(GATE_POLICY_V1.watchMs+1);
 expect(gate.known(["a.ts"])).toMatchObject({state:"unchecked",reason:"uncheckedTimeout"});
 gate.stop();
});

test("change publish waits for the gate, names what it breaks and counts a set it could not check",async()=>{
 for(const[verdict,code,open]of [["red",1,1],["unchecked",0,0],["passed",0,0]] as const){
  const root=temp(),{gate,say}=told();
  let answered=false;
  const late:CompileGateV1={...gate,known:members=>answered?gate.known(members):{state:"pending",reason:"pending",problems:[]},settle:async members=>{answered=true;return gate.known(members);}},journal={compile:late,refresh:async()=>{},received:()=>false} as unknown as GuardWiringV1;
  write(root,"a.ts","export {};\n");holding(root);say(verdict);
  const request={root,cwd:root,language:"de" as const,environment:{},journal};
  await runChangeCommandV1({...request,words:["begin","a.ts"]});
  const out=await runChangeCommandV1({...request,words:["publish"]});
  expect([verdict,out.code,openGroupsV1(groupEventsV1(root)).length]).toEqual([verdict,code,open]);
  if(verdict==="red")expect(out.lines.join("\n")).toContain("a.ts bricht den Bau: TS1: broken");
  else expect(releaseCountsV1(groupEventsV1(root)).at(-1)).toMatchObject({[verdict==="passed"?"passed":"unchecked"]:1});
 }
});

test("nothing changes while the switch is off: publish releases at once and the gate is never asked",async()=>{
 const root=temp(),{gate,asked,say}=told(),state=guardStateV1();
 const journal={compile:gate,refresh:async()=>{throw Error("not asked");},received:()=>false} as unknown as GuardWiringV1,request={root,cwd:root,language:"en" as const,environment:{},journal};
 write(root,"a.ts","export {};\n");write(root,"b.ts","export {};\n");say("red");
 await runChangeCommandV1({...request,words:["begin","a.ts"]});
 expect((await runChangeCommandV1({...request,words:["publish"]})).code).toBe(0);
 guardTurnV1(root,state,["b.ts"],typescriptFactsV1,{now:()=>1000,compile:gate});
 guardTurnV1(root,state,[],typescriptFactsV1,{now:()=>9000,compile:gate});
 expect([asked,conflictedV1(root,"b.ts")]).toEqual([[],false]);
});

test("the check never goes to the author's machine or a hub",()=>{
 const request=gateRequestV1({id:"typecheck",kind:"typecheck",paths:["a.ts"],scope:[]},{entries:[],bytes:new Map()},{root:temp(),environment:{},avoid:["g1-m01","g1-m21-server"]});
 expect(request.avoid).toEqual(["g1-m01","g1-m21-server"]);
});

test("the cases match the schema and the Python oracle decides them the same way",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({definitions:groupSchema.definitions,$ref:"#/definitions/CompileReleaseFixture"});
 expect([check(fixture),check.errors??[]]).toEqual([true,[]]);
 const ran=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect([ran.status,ran.stdout.trim()]).toEqual([0,`${fixture.cases.length} cases, 0 failed`]);
});

