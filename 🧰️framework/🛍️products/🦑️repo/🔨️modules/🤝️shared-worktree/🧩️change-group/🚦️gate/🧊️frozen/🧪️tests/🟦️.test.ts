/** 🧪️ The frozen-value check over the shared vectors (also read by the Python oracle), the listed values and what the gate makes of a moved one.
 * @see ../🟦️.ts */
import {describe,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {compileStateV1} from "../../🚪️release/🟦️.ts";
import {runGateV1,type GatePortsV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import {GATE_FROZEN_LIST_V1,GATE_FROZEN_V1,gateFrozenConcernsV1,gateFrozenV1} from "../🟦️.ts";
import vectors from "./🧫️fixtures/🔣️.json";

describe("frozen values",()=>{
 test("the list and the vector rules are schema-valid, and the channel is in the list",()=>{
  const valid=new Ajv({strict:false}).compile({$ref:"#/definitions/FrozenValues",definitions:schema.definitions});
  expect([valid(GATE_FROZEN_V1),valid(vectors.rules)]).toEqual([true,true]);
  expect(GATE_FROZEN_V1.map(row=>[row.path.endsWith("🧵️channel/🦀️.rs"),row.value,new RegExp(row.pattern,"u").test("pub const CHANNEL_VERSION: u32 = 29;")])).toContainEqual([true,"29",true]);
 });
 test.each(vectors.cases)("$id",row=>{
  const answer=gateFrozenV1(row.members,{read:()=>row.after,previous:()=>row.before},vectors.rules);
  for(const[problems,wanted]of [[answer.red,row.red],[answer.elsewhere,row.elsewhere]] as const){
   expect(problems.length).toBe(wanted.length);
   for(const[at,word]of (wanted as readonly string[]).entries()){
    expect(problems[at]!.reason).toContain(word==="nothing"?"nothing":word);
    expect(problems[at]!.reason).toContain(" / ");
    if(word!=="landing")expect(problems[at]!.reason).toContain("until play is released");
   }
  }
 });
 test("the Python oracle agrees with every vector",()=>{
  const ran=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️fixtures","🔣️.json"),GATE_FROZEN_LIST_V1],{encoding:"utf8"});
  expect([ran.stderr,JSON.parse(ran.stdout)]).toEqual(["",{cases:vectors.cases.length,failures:[]}]);
 });
 test("only listed files and the list concern it",()=>{
  expect([gateFrozenConcernsV1(["a/b.rs"]),gateFrozenConcernsV1([GATE_FROZEN_V1[0]!.path]),gateFrozenConcernsV1([GATE_FROZEN_LIST_V1])]).toEqual([false,true,true]);
 });
 test("a moved value holds the set as red with its whole reason",async()=>{
  const ports:GatePortsV1={now:()=>0,sleep:(_,signal)=>new Promise((_resolve,reject)=>signal?.addEventListener("abort",()=>reject(signal.reason),{once:true})),hash:()=>"h",plan:async()=>({importers:{},owners:{},crates:[]}),run:async()=>({kind:"done",errors:[],blocked:[]}),greenBefore:async()=>({kind:"done",green:[]}),frozen:async()=>({red:[{path:"a.rs",reason:"x".repeat(300)}],elsewhere:[]})};
  const verdict=await runGateV1({group:"g",members:["a.rs"]},ports,new AbortController().signal);
  expect([verdict.kind,verdict.reason,compileStateV1(verdict).problems[0]!.reason.length]).toEqual(["red","frozen","compile:".length+300]);
 });
});

