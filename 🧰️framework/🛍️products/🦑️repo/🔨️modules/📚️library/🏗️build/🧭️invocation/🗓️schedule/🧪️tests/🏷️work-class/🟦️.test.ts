/** 🏷️ Contract: what a scheduled job runs decides its class and reservation: a closure of compiler-free repo scripts is a script job with a script-sized reservation, and a cargo command books what its package closure was measured to need. */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createHash,randomUUID} from "node:crypto";
import {readFileSync,writeFileSync} from "node:fs";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {openHostSchedulerStoreV1} from "../../../../🗓️scheduler/📈️learn/🟦️.ts";
import {runScheduledV1} from "../../../../🗓️scheduler/🎟️ticket/🟦️.ts";
import {neutralBuildTargetV1} from "../../../../🕸️graph/📜️contract/🟦️.ts";
import {executingTasksV1,plannedWorkV1} from "../../../🏃️run/🟦️.ts";
import {cargoClosureSizeV1,runScheduledInvocationV1,scheduledCargoWorkV1} from "../../🟦️.ts";
import {cargoCommandIsLightV1,cargoEstimateClassV1,cargoLightScheduledEstimateV1,cargoScheduledEstimateV1,cargoSubcommandV1,scriptScheduledEstimateV1,workKindOfTasksV1,WORK_CLASS_POLICY_V1} from "../../🏷️work-class/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import targetWorkSchema from "../../../../🏃️execution/🧬️schema/⚖️work.json" with {type:"json"};
import schema from "../../🏷️work-class/🧬️schema/🔣️.json" with {type:"json"};

const oracle=():{classes:string[];buckets:(string|null)[];cargo:(number|null)[];subcommands:[string|null,boolean][]}=>{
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
  const projects:Record<string,{targets:Record<string,unknown>}>={};
  for(const [id,target] of Object.entries(row.tasks)){const at=id.lastIndexOf(":"),project=id.slice(0,at);if(target!==null)(projects[project]??={targets:{}}).targets[id.slice(at+1)]=target;}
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

test("a cargo subcommand that never compiles is light and the rest keep the compile reservation",async()=>{
 const expected=oracle().subcommands;
 fixture.subcommands.forEach((row,index)=>{
  expect(cargoSubcommandV1(row.arguments)??null,row.arguments.join(" ")).toBe(row.subcommand);
  expect(cargoCommandIsLightV1(row.arguments),row.arguments.join(" ")).toBe(row.light);
  expect([row.subcommand,row.light]).toEqual(expected[index]!);
 });
 const environment={...process.env,SEMIO_SCHEDULER_DIRECTORY:join(base,"light-scheduler"),SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"light-capacity")} as Record<string,string>;
 const light=await cargoLightScheduledEstimateV1(environment);
 expect(light.class).toBe(WORK_CLASS_POLICY_V1.cargoLightClass);
 expect(light.limitMegabytes).toBe(WORK_CLASS_POLICY_V1.cargoLightFloorMegabytes);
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

test("the scheduler receives class script and the light reservation for a light cargo command, compile for the rest",async()=>{
 const environment={...process.env,SEMIO_SCHEDULER_DIRECTORY:join(base,"end-to-end-scheduler"),SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"end-to-end-capacity"),SEMIO_LANGUAGE:"en"} as Record<string,string>;
 const store=openHostSchedulerStoreV1(environment),seen:{args:string[];class:string;reserveMegabytes:number}[]=[];
 for(const args of [["cargo","--store=shared","--configuration=prototype","--","metadata","--format-version","1","--offline","--manifest-path","🌎️hub/Cargo.toml"],["cargo","--store=shared","--","check","-p","semio-framework-x"]]){
  const work=await scheduledCargoWorkV1(base,base,args,environment);
  await runScheduledInvocationV1({args,fingerprint:randomUUID(),workspace:base,environment,write:()=>undefined,store,...work,work:async()=>{const running=(await store.snapshot()).running.at(-1)!;seen.push({args,class:running.class,reserveMegabytes:running.reserveMegabytes});}});
 }
 expect(seen.map(row=>[row.class,row.reserveMegabytes])).toEqual([["script",WORK_CLASS_POLICY_V1.cargoLightFloorMegabytes],["compile",seen[1]!.reserveMegabytes]]);
 expect(seen[1]!.reserveMegabytes).toBe((await cargoScheduledEstimateV1(undefined,environment)).limitMegabytes);
},60000);

test("the real journeys target of project.json is a script, and a run books class script with the script reservation unless a stale dependency compiles",async()=>{
 const project=JSON.parse(readFileSync(join(import.meta.dir,"../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json"),"utf8")),name="@semio-tech/framework-os-dev";
 const journeys=neutralBuildTargetV1(project.targets.journeys,name+":journeys"),wasm=neutralBuildTargetV1({executor:"repo:script",options:{command:"repo cargo --store=shared -- build -p framework-editor-rs"}},name+"-editor:wasm");
 const graph={version:1,projects:{[name]:{name,root:".",targets:{journeys}},[name+"-editor"]:{name:name+"-editor",root:"e",targets:{wasm}}},dependencies:[]};
 const slice=JSON.stringify({graph}),path=join(base,"slice.json");writeFileSync(path,slice);
 const handoff={path,hash:createHash("sha256").update(slice).digest("hex"),size:Buffer.byteLength(slice)},scope={targets:[{project:name,target:"journeys"}]};
 const environment={...process.env,SEMIO_SCHEDULER_DIRECTORY:join(base,"real-scheduler"),SEMIO_HOST_CAPACITY_DIRECTORY:join(base,"real-capacity"),SEMIO_LANGUAGE:"en"} as Record<string,string>;
 expect(executingTasksV1({stale:[],scoped:{scope}})).toEqual([{project:name,target:"journeys"}]);
 const upToDate=await plannedWorkV1({handoff,stale:[],scoped:{scope}},environment),stale=await plannedWorkV1({handoff,stale:[name+"-editor:wasm"],scoped:{scope}},environment);
 expect(upToDate).toMatchObject({class:"script",estimate:{class:WORK_CLASS_POLICY_V1.scriptClass,limitMegabytes:WORK_CLASS_POLICY_V1.scriptFloorMegabytes}});
 expect(stale).toEqual({});
 const store=openHostSchedulerStoreV1(environment);let seen:{class:string;reserveMegabytes:number}|undefined;
 await runScheduledInvocationV1({args:["run",name+":journeys","--output=stream","--"],fingerprint:randomUUID(),workspace:base,environment,write:()=>undefined,store,...upToDate,work:async()=>{const running=(await store.snapshot()).running.at(-1)!;seen={class:running.class,reserveMegabytes:running.reserveMegabytes};}});
 expect(seen).toEqual({class:"script",reserveMegabytes:WORK_CLASS_POLICY_V1.scriptFloorMegabytes});
},60000);

test("the project.json work declaration is schema-validated: only version 1 with class script is admitted",()=>{
 const validate=new Ajv({strict:false}).compile(targetWorkSchema);
 expect(validate({version:1,class:"script"})).toBe(true);
 for(const bad of [{version:1,class:"compile"},{version:2,class:"script"},{version:1},{class:"script"},{version:1,class:"script",extra:true},"script",null])expect(validate(bad),JSON.stringify(bad)).toBe(false);
 for(const file of ["🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json","✏️s/🧑‍💻dev/📋️project.json"]){
  const targets=JSON.parse(readFileSync(join(import.meta.dir,"../../../../../../../../../../",file),"utf8")).targets as Record<string,{metadata?:{semio?:{work?:unknown}}}>;
  for(const [name,target] of Object.entries(targets))if(target.metadata?.semio?.work!==undefined)expect(validate(target.metadata.semio.work),file+" "+name).toBe(true);
 }
});
