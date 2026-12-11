/** 🚰️ Contract: the drain of the cache images queues the exclusive turn of every born image with a drain bound, in the order of the rule, answers one bilingual line per image, and stops when cancelled.
 * @see ../🧬️schema/🔣️.json
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import Ajv from "ajv";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {driveImageDrainV1,imageDrainPlanV1,type ImageDrainStepV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",control=(signal:AbortSignal)=>({signal}) as unknown as ResourceLeaseControl;

test("the corpus validates against the schema",()=>{
 const validate=new Ajv({strict:false}).compile({...schema,...{$ref:"#/definitions/Corpus"}});
 expect(validate(cases),JSON.stringify(validate.errors)).toBe(true);
});

test("the plan equals the independent Python model on every case",()=>{
 const run=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout);
 cases.forEach((row,index)=>{expect(imageDrainPlanV1(row.images),row.name).toEqual(row.plan);expect(row.plan,row.name).toEqual(model[index]);});
});

for(const row of cases)test(`the drive queues the plan and says it: ${row.name}`,async()=>{
 const queued:ImageDrainStepV1[]=[],line=await driveImageDrainV1("/w",control(new AbortController().signal),{images:()=>row.images,queue:async step=>{queued.push(step);return row.images.find(image=>image.partition===step.partition)!.outcome as "drained"|"busy";}});
 expect(queued).toEqual(row.plan);
 expect(line.split("\n")).toEqual(row.lines);
});

test("a cancelled drive queues nothing more",async()=>{
 const abort=new AbortController(),queued:string[]=[];
 const run=driveImageDrainV1("/w",control(abort.signal),{images:()=>cases[2]!.images,queue:async step=>{queued.push(step.partition);abort.abort();return "drained";}});
 await expect(run).rejects.toBeDefined();
 expect(queued).toEqual(["rust"]);
});
