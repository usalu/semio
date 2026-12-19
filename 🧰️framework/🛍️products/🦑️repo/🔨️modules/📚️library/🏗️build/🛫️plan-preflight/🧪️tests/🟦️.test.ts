/** 🛫️ Contract: a plan is refused before any task starts only when a declared need is structurally impossible (a lane beyond every reclaim, a missing artifact no earlier task produces, a task beyond the machine budget); everything else passes with one summary line. The JSON corpus is language-agnostic and an independent Python oracle reproduces every verdict and closure.
 * @see ../🟦️.ts */
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json" with {type:"json"};
import {describePreflightV1,planPlanPreflightV1,PlanPreflightRefusedV1,type PreflightInputV1,type PreflightReclaimPortV1} from "../🟦️.ts";
import {planPreflightClosureV1,type PreflightGraphV1} from "../🟦️closure.ts";
import {derivedImageRootV1,derivedReclaimPortV1} from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/♻️derived/🟦️.ts";
import {gatherPreflightInputV1,runPlanPreflightV1} from "../🟦️gather.ts";
import {recordForecastV1} from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️forecast.ts";
import {crateKeyV1,laneAffinityV1,workspaceKeyV1} from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";

const ajv=new Ajv({strict:true});ajv.addSchema(schema);
const validator=(name:string)=>ajv.getSchema(`${schema.$id}#/definitions/${name}`)!,GIB=1024**3;
const oracle=JSON.parse(spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({cases:corpus.cases.map(row=>row.input),closures:corpus.closures}),encoding:"utf8"}).stdout) as {verdicts:unknown[];closures:unknown[]};

test("every case of the corpus is valid and the verdicts equal the stored ones and the Python oracle",async()=>{
 for(const [index,row] of corpus.cases.entries()){
  expect(validator("Case")(row),row.name).toBe(true);
  const verdict=await planPlanPreflightV1(row.input as PreflightInputV1);
  expect(JSON.parse(JSON.stringify(verdict)),row.name).toEqual(row.verdict);
  expect(oracle.verdicts[index],"python "+row.name).toEqual(row.verdict);
 }
});

test("the dependency closures equal the stored ones and the Python oracle",()=>{
 for(const [index,row] of corpus.closures.entries()){
  expect(validator("ClosureCase")(row),row.name).toBe(true);
  const graph={projects:Object.fromEntries(Object.entries(row.projects).map(([name,targets])=>[name,{targets:Object.fromEntries(Object.entries(targets).map(([target,dependsOn])=>[target,{dependsOn}]))}])),dependencies:row.dependencies} as PreflightGraphV1,closure=planPreflightClosureV1(graph,row.roots);
  expect(Object.fromEntries(row.roots.map(root=>{const id=root.split(":").slice(0,2).join(":");return[id,closure.get(id)?.after??null];})),row.name).toEqual(row.after);
  expect(oracle.closures[index],"python "+row.name).toEqual(row.after);
 }
});

test("the reclaim dry-run is asked once per image, with the largest shortfall, and only when a lane is short",async()=>{
 const asked:[string,number][]=[],port:PreflightReclaimPortV1=async(image,demand)=>{asked.push([image,demand]);return 8*GIB;},base=corpus.cases[0]!.input as unknown as PreflightInputV1;
 const fitting=await planPlanPreflightV1(base,{reclaim:port});
 expect([fitting.ok,asked.length]).toEqual([true,0]);
 const source=corpus.cases[8]!.input as unknown as PreflightInputV1,short={...source,images:Object.fromEntries(Object.entries(source.images).map(([name,image])=>[name,{...image,derivedBytes:null}]))},verdict=await planPlanPreflightV1(short,{reclaim:port});
 expect([verdict.ok,verdict.reclaiming,asked.length,asked[0]![1]]).toEqual([true,1,1,6066641306]);
});

test("a cancelled preflight rejects before it asks anything",async()=>{
 const controller=new AbortController();controller.abort(new DOMException("cancelled","AbortError"));
 await expect(planPlanPreflightV1(corpus.cases[4]!.input as unknown as PreflightInputV1,{reclaim:async()=>{throw Error("asked");},signal:controller.signal})).rejects.toThrow();
});

test("a refusal names the task, the resource, the need, what is available and the remedy in both languages",async()=>{
 const lane=await planPlanPreflightV1(corpus.cases[4]!.input as unknown as PreflightInputV1),artifact=await planPlanPreflightV1(corpus.cases[11]!.input as unknown as PreflightInputV1),host=await planPlanPreflightV1(corpus.cases[16]!.input as unknown as PreflightInputV1);
 const [,laneEn]=describePreflightV1(lane,"en"),[,laneDe]=describePreflightV1(lane,"de"),[,artifactEn]=describePreflightV1(artifact,"en"),[,hostDe]=describePreflightV1(host,"de");
 for(const text of [laneEn!,laneDe!])for(const part of ["hub:test","ws/abc","/cache/r/m/u","12.7","GiB"])expect(text).toContain(part);
 expect(laneEn).toContain("raise the rust partition");expect(laneDe).toContain("Rust-Partition");
 expect(artifactEn).toContain("hub:cad");expect(artifactEn).toContain(".semio-artifact.json");expect(artifactEn).toContain("dependsOn");
 expect(hostDe).toContain("hub:release");expect(hostDe).toContain("24000");
 expect(describePreflightV1(await planPlanPreflightV1(corpus.cases[0]!.input as unknown as PreflightInputV1),"en")).toHaveLength(1);
});

test("the gathering reads the ledgers and declarations, runs the dry-run only when short, and refuses or prints one line",async()=>{
 const root=mkdtempSync(join(tmpdir(),"preflight-")),image=join(root,"image"),cacheRoot=join(image,"u"),crates=["hub","cad"],affinity=laneAffinityV1(workspaceKeyV1(root),crateKeyV1(crates))!;
 try{
  recordForecastV1(cacheRoot,affinity,{bytes:Math.floor(11.5*GIB),incrementalBytes:0},true);
  const graph={projects:{hub:{targets:{test:{dependsOn:["fonts:fonts"],resources:{lanes:[{workspace:".",crates}],requires:[".cache/font.json"]}}}},fonts:{targets:{fonts:{dependsOn:[],resources:{produces:[".cache/font.json"]}}}}},dependencies:[]},asked:number[]=[];
  const ports=(freed:number)=>({image:()=>image,measure:()=>({volumeBytes:30*GIB,freeBytes:8*GIB}),exists:()=>false,reserved:()=>0,reclaim:()=>async(_image:string,demand:number)=>{asked.push(demand);return freed;}});
  const input=await gatherPreflightInputV1({root,graph,tasks:["hub:test"],ports:ports(0)});
  expect(input.tasks.map(task=>[task.id,task.after])).toEqual([["fonts:fonts",[]],["hub:test",["fonts:fonts"]]]);
  expect(input.images[cacheRoot]).toMatchObject({volumeBytes:30*GIB,freeBytes:8*GIB,derivedBytes:null});
  expect(asked).toEqual([]);
  const lines:string[]=[],ok=await runPlanPreflightV1({root,graph,tasks:["hub:test"],language:"en",write:line=>lines.push(line),ports:ports(9*GIB)});
  expect([ok.ok,ok.reclaiming,ok.artifacts,asked.length,lines.length]).toEqual([true,1,1,1,1]);
  expect(lines[0]).toContain("2 tasks");
  const refused=await runPlanPreflightV1({root,graph,tasks:["hub:test"],language:"de",write:()=>{},ports:ports(1*GIB)}).catch(error=>error);
  expect(refused).toBeInstanceOf(PlanPreflightRefusedV1);expect(refused.code).toBe("EPREFLIGHT");expect(refused.message).toContain("hub:test");
  const missing={projects:{hub:{targets:{test:{dependsOn:[],resources:{requires:[".cache/font.json"]}}}}},dependencies:[]},error=await runPlanPreflightV1({root,graph:missing,tasks:["hub:test"],language:"en",write:()=>{},ports:ports(0)}).catch(failure=>failure);
  expect(error.verdict.refusals).toEqual([{kind:"artifact",task:"hub:test",path:".cache/font.json"}]);
  const silent:string[]=[];await runPlanPreflightV1({root,graph:{projects:{a:{targets:{t:{}}}},dependencies:[]},tasks:["a:t"],language:"en",write:line=>silent.push(line),ports:ports(0)});expect(silent).toEqual([]);
  await expect(gatherPreflightInputV1({root,graph:{projects:{a:{targets:{t:{resources:{lanes:"x"}}}}},dependencies:[]},tasks:["a:t"],ports:ports(0)})).rejects.toThrow("ungültige Ressourcendeklaration");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("repo run plans the preflight right after the task set is known and before the backend starts a task",()=>{
 const backend=readFileSync(join(import.meta.dir,"../../🔧️tools/🧶️nx/🔌️backend/🟦️.ts"),"utf8");
 expect(backend.indexOf("runPlanPreflightV1(")).toBeGreaterThan(backend.indexOf("selection.selectBuildTasksV1("));
 expect(backend.indexOf("runPlanPreflightV1(")).toBeLessThan(backend.indexOf("withStoreReceiptsV1({"));
});

test("the derived reclaim port plans only (`--dry-run`) when asked to and removes nothing",async()=>{
 const workspace=join(import.meta.dir,"../../../../../../../.."),image=derivedImageRootV1(workspace);
 if(image===null)return;
 const seen:string[][]=[],run=async(request:{args:readonly string[];onOutput:(line:string)=>void})=>{seen.push([...request.args]);request.onOutput(JSON.stringify({plans:[{id:"compile-cache-rust",removals:[{bytes:5*GIB}],kept:[]}]}));return{code:0};};
 const dry=await derivedReclaimPortV1(join(image,"u"),{workspace,run:run as never,dryRun:true})({demandBytes:GIB}),live=await derivedReclaimPortV1(join(image,"u"),{workspace,run:run as never})({demandBytes:GIB});
 expect([seen[0]!.includes("--dry-run"),seen[1]!.includes("--dry-run"),dry.freedBytes,live.freedBytes]).toEqual([true,false,5*GIB,5*GIB]);
});
