/** 🧪️ The taxonomy check over the shared vectors (also read by the Python oracle), the real clash of 31 December among them, and what the gate makes of its answer.
 * @see ../🟦️.ts */
import {describe,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {compileHowV1,compileStateV1} from "../../🚪️release/🟦️.ts";
import {gateVerdictV1,runGateV1,type GatePortsV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import {GATE_TAXONOMY_V1,gateTaxonomyConcernsV1,gateTaxonomyV1,type GateTaxonomyV1} from "../🟦️.ts";
import cases from "./🧫️fixtures/🔣️.json";

const judged=(row:(typeof cases)[number]):GateTaxonomyV1=>{
 const after=typeof row.after==="string"?row.after:JSON.stringify(row.after),added:readonly string[]=row.added,existing:readonly string[]=row.existing;
 return gateTaxonomyV1(row.members,{read:path=>path===GATE_TAXONOMY_V1?after:"",previous:path=>path===GATE_TAXONOMY_V1?JSON.stringify(row.before):added.includes(path)?null:"",files:folder=>existing.filter(path=>path.startsWith(folder+"/"))});
};

describe("taxonomy",()=>{
 test("schema-valid vectors",()=>{expect(new Ajv({strict:false}).compile({type:"array",items:{$ref:"#/definitions/TaxonomyFixture"},definitions:schema.definitions})(cases)).toBe(true);});
 test.each(cases)("$id",row=>{
  const answer=judged(row);
  for(const[problems,wanted]of [[answer.red,row.red],[answer.elsewhere,row.elsewhere]] as const){
   expect(problems.length).toBe(wanted.length);
   for(const[at,finding]of (wanted as readonly Readonly<{kind:string;folder:string;neighbour?:string}>[]).entries()){
    const reason=problems[at]!.reason;
    expect(reason).toContain(finding.folder);
    expect(reason).toContain(finding.neighbour??"does not list");
    expect(reason).toContain(" / ");
   }
  }
  for(const problem of answer.red)expect(row.members).toContain(problem.path);
  expect(answer.unread!==undefined).toBe(row.unread);
 });
 test("the Python oracle agrees with every vector",()=>{
  const ran=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️fixtures","🔣️.json"),GATE_TAXONOMY_V1],{encoding:"utf8"});
  expect([ran.stderr,JSON.parse(ran.stdout)]).toEqual(["",{cases:cases.length,failures:[]}]);
 });
 test("only the taxonomy and mutation folders concern it",()=>{
  expect([gateTaxonomyConcernsV1(["a/b.rs"]),gateTaxonomyConcernsV1([GATE_TAXONOMY_V1]),gateTaxonomyConcernsV1(["a/🧬️mutations/x/y.rs"])]).toEqual([false,true,true]);
 });
 test("an unreadable taxonomy leaves as unchecked with its reason, a new problem is red",async()=>{
  const state={members:["a.md"],checks:[],results:{},green:{},causes:{},changed:[],expired:false,local:{elsewhere:[],unread:"broken"}};
  const verdict=gateVerdictV1(state)!;
  expect([verdict.kind,verdict.reason,compileHowV1(compileStateV1(verdict))?.how]).toEqual(["unchecked","uncheckedTaxonomy","unchecked"]);
  const ports:GatePortsV1={now:()=>0,sleep:(_,signal)=>new Promise((_resolve,reject)=>signal?.addEventListener("abort",()=>reject(signal.reason),{once:true})),hash:()=>"h",plan:async()=>({importers:{},owners:{},crates:[]}),run:async()=>({kind:"done",errors:[],blocked:[]}),greenBefore:async()=>({kind:"done",green:[]}),taxonomy:async()=>({red:[],elsewhere:[],unread:"broken"})};
  expect(await runGateV1({group:"g",members:["a.md"]},ports,new AbortController().signal)).toMatchObject({kind:"unchecked",reason:"uncheckedTaxonomy",detail:"broken"});
  expect(await runGateV1({group:"g",members:["a.md"]},{...ports,taxonomy:async()=>({red:[{path:"a.md",reason:"r"}],elsewhere:[]})},new AbortController().signal)).toMatchObject({kind:"red",reason:"taxonomy"});
 });
});

