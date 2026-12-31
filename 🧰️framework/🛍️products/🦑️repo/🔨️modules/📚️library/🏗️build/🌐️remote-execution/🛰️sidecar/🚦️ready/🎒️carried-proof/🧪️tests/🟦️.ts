/** 🎒️ Contract: what a restarted readiness role may carry from its predecessor equals the shared vectors and an independent Python model, and every record it reads satisfies the schema, judged by Ajv as well.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {fileURLToPath} from "node:url";
import {readyCarriedProbesV1,readyCarriedStatusV1,readyProofPublishedV1,readyProofReadV1,readyProofRoundV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import status from "../../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};

const carried=vectors.carried as any[],published=vectors.published as any[],rounds=vectors.round as any[];
const mine={status:carried.map(row=>readyCarriedStatusV1(row.input)),probes:carried.map(row=>readyCarriedProbesV1(row.input)??null),published:published.map(row=>readyProofPublishedV1(row.input)),round:rounds.map(row=>readyProofRoundV1(row.input.proof,row.input.round??undefined))};

test("the shared vectors",()=>{
 carried.forEach((row,index)=>{expect(mine.status[index],row.name).toEqual(row.status);expect(mine.probes[index],row.name).toEqual(row.probes);});
 published.forEach((row,index)=>expect(mine.published[index],row.name).toEqual(row.expected));
 rounds.forEach((row,index)=>expect(mine.round[index],row.name).toEqual(row.expected));
});

test("the independent Python model reads the vectors the same way",()=>{
 const path=(relative:string)=>fileURLToPath(new URL(relative,import.meta.url));
 const run=Bun.spawnSync([process.platform==="win32"?"python":"python3","-I",path("../🐍️.py"),path("../🧬️schema/🔣️.json"),path("../🧪️vectors.json")]);
 expect(run.exitCode,run.stderr.toString()).toBe(0);
 expect(mine as unknown).toEqual(JSON.parse(run.stdout.toString()));
});

test("only a record of the schema is read, as Ajv judges it",()=>{
 const validate=new Ajv({strict:false}).compile({...schema.definitions.Proof,definitions:schema.definitions});
 for(const row of vectors.read as any[]){
  expect(validate(row.value),row.name).toBe(row.valid);
  expect(readyProofReadV1(row.value),row.name).toEqual(row.valid?row.value:null);
 }
});

test("the carried record repeats the capabilities, needs and degraded record of ready.json",()=>{
 const policy=status.definitions.DegradedPolicy.const,degraded=status.definitions.Degraded;
 expect(schema.definitions.Capability.enum).toEqual(policy.capabilities);
 expect(schema.definitions.Need.enum).toEqual(Object.keys(policy.needs));
 expect(schema.definitions.Degraded.required).toEqual(degraded.required);
 expect(Object.keys(schema.definitions.Degraded.properties)).toEqual(Object.keys(degraded.properties));
});
