/** 🏷️ Contract: what a scheduled job runs decides its class and reservation: a closure of compiler-free repo scripts is a script job with a script-sized reservation, and a cargo command books what its package closure was measured to need. */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {randomUUID} from "node:crypto";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {openHostSchedulerStoreV1} from "../../../../🗓️scheduler/📈️learn/🟦️.ts";
import {runScheduledV1} from "../../../../🗓️scheduler/🎟️ticket/🟦️.ts";
import {cargoClosureSizeV1} from "../../🟦️.ts";
import {cargoEstimateClassV1,cargoScheduledEstimateV1,scriptScheduledEstimateV1,workKindOfTasksV1,WORK_CLASS_POLICY_V1} from "../../🏷️work-class/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../../🏷️work-class/🧬️schema/🔣️.json" with {type:"json"};

const oracle=():{classes:string[];buckets:(string|null)[];cargo:(number|null)[]}=>{
 const result=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 return JSON.parse(result.stdout);
};
const graphOf=(row:(typeof fixture.cargo)[number])=>({directories:new Map(row.directories.map(name=>[name,name] as const)),dependencies:new Map(Object.entries(row.dependencies))});
const base=mkdtempSync(join(tmpdir(),"semio-work-class-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));

test("the vectors satisfy the schema",()=>{
 const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Vectors"});
 expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
});

test("a closure of compiler-free scripts is a script and anything that may compile is a compile",()=>{
 const expected=oracle().classes;
 fixture.classes.forEach((row,index)=>{
  const tasks=Object.keys(row.tasks).map(id=>({project:id.slice(0,id.lastIndexOf(":")),target:id.slice(id.lastIndexOf(":")+1)}));
  const projects:Record<string,{targets:Record<string,{execution?:unknown}>}>={};
  for(const [id,execution] of Object.entries(row.tasks)){const at=id.lastIndexOf(":"),project=id.slice(0,at);if(execution!==null)(projects[project]??={targets:{}}).targets[id.slice(at+1)]={execution};}
  expect(workKindOfTasksV1({projects},tasks),row.name).toBe(row.expected);
  expect(row.expected,row.name).toBe(expected[index]!);
 });
});

test("a closure bucket names the estimate class of a cargo command",()=>{
 const expected=oracle().buckets;
 fixture.buckets.forEach((row,index)=>{expect(cargoEstimateClassV1(row.closure??undefined)??null).toBe(row.estimateClass);expect(row.estimateClass).toBe(expected[index]!);});
});

test("the package closure of a cargo command line follows the dependency graph",()=>{
 const expected=oracle().cargo;
 fixture.cargo.forEach((row,index)=>{
  expect(cargoClosureSizeV1(row.arguments,graphOf(row),()=>row.owner??undefined)??null,row.name).toBe(row.expectedClosure);
  expect(row.expectedClosure,row.name).toBe(expected[index]!);
 });
});

test("a script reserves its own learned amount, a cargo bucket books the flat compile reservation until it has measured its own",async()=>{
 const environment={...process.env,SEMIO_SCHEDULER_DIRECTORY:join(base,"scheduler"),SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"capacity")} as Record<string,string>;
 const policy=WORK_CLASS_POLICY_V1,store=openHostSchedulerStoreV1(environment);
 const request=(className:string,peak:number)=>({id:randomUUID(),agent:"agent-1",workspace:"w",class:"compile" as const,priority:"agent" as const,depth:0,key:randomUUID(),estimate:{class:className,floorMegabytes:0,limitMegabytes:256},peak});
 const teach=async(className:string,peak:number)=>{for(let index=0;index<12;index++){const {peak:observed,...job}=request(className,peak);await runScheduledV1(store,job,async()=>({exit:"ok",observedPeakMegabytes:observed}));}};
 const settle=async(until:()=>Promise<boolean>)=>{for(let attempt=0;attempt<100&&!await until();attempt++)await new Promise(resolve=>setTimeout(resolve,50));};
 expect((await scriptScheduledEstimateV1(environment)).limitMegabytes).toBe(policy.scriptFloorMegabytes);
 expect((await scriptScheduledEstimateV1(environment)).class).toBe(policy.scriptClass);
 await teach(policy.compileClass,7500);
 await settle(async()=>(await cargoScheduledEstimateV1(undefined,environment)).learnedPeakMegabytes!==undefined);
 const flat=await cargoScheduledEstimateV1(undefined,environment),unmeasured=await cargoScheduledEstimateV1(2,environment);
 expect(flat.limitMegabytes).toBeGreaterThanOrEqual(Math.round(7500*1.25));
 expect(unmeasured.class).toBe("phase:cargo:le4");
 expect(unmeasured.limitMegabytes).toBe(flat.limitMegabytes);
 await teach("phase:cargo:le4",900);
 await settle(async()=>(await cargoScheduledEstimateV1(2,environment)).learnedPeakMegabytes!==undefined&&(await cargoScheduledEstimateV1(2,environment)).limitMegabytes<flat.limitMegabytes);
 const scaled=await cargoScheduledEstimateV1(2,environment);
 expect(scaled.class).toBe("phase:cargo:le4");
 expect(scaled.limitMegabytes).toBeGreaterThanOrEqual(Math.round(900*1.25));
 expect(scaled.limitMegabytes).toBeLessThan(flat.limitMegabytes);
 expect((await cargoScheduledEstimateV1(undefined,environment)).limitMegabytes).toBe(flat.limitMegabytes);
},60000);
