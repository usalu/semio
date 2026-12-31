/** 🚑️ Contract: the three rules of the early repair equal their vectors and an independent Python reading, and what a waiting worker says is a reason the published schema of ready.json accepts.
 * @see ../🟦️.ts @see ../🧪️vectors.json */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import published from "./🧫️status-schema.json" with {type:"json"};
import {readyEarlyRepairV1,readyShownWaitV1,readyUnconfirmedProbesV1,type ReadyRepairWaitV1} from "../🟦️.ts";

const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const run=spawnSync("python3",["-I",here("../🐍️.py"),here("../../🧬️schema/🔣️.json"),here("../🧪️vectors.json")],{encoding:"utf8"});
const model=()=>{expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as {decisions:{waiting:ReadyRepairWaitV1|null;due:boolean}[];unconfirmed:string[][];shown:({code:string;en:string;de:string}|null)[]};};

test("the wait of a repair equals the Python reading",()=>{
 const want=model().decisions;
 vectors.decisions.forEach((row,index)=>{
  const got=readyEarlyRepairV1({stage:row.stage,probes:(row.probes??undefined) as never,backlog:row.backlog,waiting:row.waiting??undefined,failures:row.failures,now:row.now});
  expect({waiting:got.waiting??null,due:got.due},row.name).toEqual(want[index]!);
 });
 expect(want.filter(row=>row.due).length).toBe(6);
});

test("the probes of an unconfirmed early run equal the Python reading",()=>{
 const want=model().unconfirmed;
 vectors.unconfirmed.forEach((row,index)=>{
  const got=readyUnconfirmedProbesV1({probes:(row.probes??undefined) as never,early:row.early??undefined,stale:row.stale});
  const missing=Object.entries(got??{}).filter(([,fault])=>typeof fault==="string").map(([name])=>name);
  expect(missing,row.name).toEqual(row.missing);expect(want[index],row.name).toEqual(row.missing);
 });
});

test("what a waiting worker says equals the Python reading, keeps a code of the published schema and stays bounded",()=>{
 const want=model().shown,validate=new Ajv({strict:false}).compile({definitions:published.definitions,$ref:"#/definitions/Reason"});
 vectors.shown.forEach((row,index)=>{
  const shown={ready:row.ready,degraded:row.degraded?{}:null,...row.had===null?{}:{reason:row.had}};
  const got=readyShownWaitV1({state:row.state,refusal:row.refusal} as Record<string,unknown> as never,shown as never,{fallback:vectors.fallback,files:row.files,untilMs:row.untilMs??undefined}) as {reason?:{code:string;en:string;de:string}};
  const reason=got.reason===row.had?undefined:got.reason;
  expect(reason??null,row.name).toEqual(want[index]!);expect(reason!==undefined,row.name).toBe(row.said);
  if(reason!==undefined){expect(validate(reason),row.name).toBe(true);expect(reason.en.length).toBeLessThanOrEqual(schema.definitions.Policy.const.tailCharacters);}
 });
 expect(want[6]!.en).toBe("Inputs changed.; it waits for 156 files of the sync, at most until 00:52 UTC");
});
