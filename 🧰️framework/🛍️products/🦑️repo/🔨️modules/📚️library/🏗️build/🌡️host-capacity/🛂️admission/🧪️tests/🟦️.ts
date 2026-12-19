import {TEST_WARDEN_DOORS_V1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🎛️policy/🟦️.ts";
/** 🛂️ Contract: every repo command that may spawn heavy work runs under a machine-wide capacity grant before it starts, chosen from one authored table beside the operations of the policy, so the warden finds every worker below a granted process; light commands stay ungated. The table is read like an independent Python implementation reads it, covers every catalogue command exactly once (a policy operation, a table row, a light door command or an ungated command with a reason), and a real command run under its admission holds a grant that the warden sees as the ancestor of the child it spawns.
 * @see ../🔣️.json
 * @see ./🐍️oracle/🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {mkdtempSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {requirePinnedTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {classifyWardenSubjectsV1,unadmittedWardenRootsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import {defaultHostWardenPortsV1,readHostWardenGrantsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,sizeHostRequestV1,type HostSampleV1,type HostWaiterV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import catalog from "../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import doorPolicy from "../../../🚪️door/🔣️.json" with {type:"json"};
import {BUILD_HOST_CAPACITY_POLICY_V1,buildCapacityAskV1,withBuildCapacityV1} from "../../🟦️.ts";
import {buildCommandAdmissionV1,type BuildCommandAdmissionTableV1} from "../🟦️.ts";
import table from "../🔣️.json" with {type:"json"};
import tableSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./🧫️fixtures/🔣️.json";
import corpusSchema from "./🧬️schema/🔣️.json";

const python=requirePinnedTestToolV1("python"),oracle=join(import.meta.dir,"./🐍️oracle/🐍️.py"),rows=table as BuildCommandAdmissionTableV1;
const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"adm-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const fast=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const strip=(args:readonly string[])=>args;

test("the table and the corpus are closed by their schemas",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate(tableSchema,table),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate(corpusSchema,corpus),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate(tableSchema,{...table,rows:[{command:"cache",operation:"command"}]})).toBe(false);
 expect(ajv.validate(corpusSchema,{...corpus,rows:[{name:"x",args:[],expect:{operation:"command"}}]})).toBe(false);
});

test("every row is read like the independent Python implementation and holds its authored expectation",()=>{
 const run=spawnSync(python,["-I",oracle],{input:JSON.stringify({table,rows:corpus.rows.map(row=>row.args)}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const answers=JSON.parse(run.stdout) as unknown[];
 expect(corpus.rows.length).toBeGreaterThan(40);
 for(const [index,row] of corpus.rows.entries()){
  expect(buildCommandAdmissionV1(row.args)??null,row.name).toEqual(answers[index] as never);
  expect(answers[index],`authored expectation of ${row.name}`).toEqual(row.expect);
 }
});

test("Law: the table names real catalogue commands and subcommands, only operations of the policy, and disjoint command routes",()=>{
 const operations=new Map(catalog.operations.map(row=>[row.name,row] as const)),names=new Set(BUILD_HOST_CAPACITY_POLICY_V1.operations.map(row=>row.name)),light=new Set(doorPolicy.light.map(row=>row.operation));
 for(const [index,row] of rows.rows.entries()){
  const overlapping=rows.rows.slice(index+1).some(other=>other.command===row.command&&(row.subcommands===undefined||other.subcommands===undefined||row.subcommands.some(name=>other.subcommands!.includes(name))));
  expect(overlapping,`one admission per route of ${row.command}`).toBe(false);
 }
 for(const row of rows.rows){
  expect(names.has(row.operation),`${row.command} reserves the estimate of a policy operation`).toBe(true);
  if(row.command!=="preflight"){
   const entry=operations.get(row.command) as {subcommands?:readonly {name:string}[]}|undefined;
   expect(entry,`${row.command} is a catalogue command`).toBeDefined();
   for(const subcommand of row.subcommands??[])expect(entry!.subcommands?.some(candidate=>candidate.name===subcommand),`${row.command} ${subcommand}`).toBe(true);
  }
  expect(names.has(row.command),`${row.command} is admitted by its own operation, not by the table`).toBe(false);
  expect(light.has(row.command),`${row.command} is a light door command with its own reservation`).toBe(false);
 }
});

test("Law: every catalogue command is gated by the policy, gated by the table, a light door command that reserves for itself, or ungated with a stated reason, and nothing is two of them",()=>{
 const names=new Set(BUILD_HOST_CAPACITY_POLICY_V1.operations.map(row=>row.name)),tabled=new Set(rows.rows.map(row=>row.command)),light=new Set(doorPolicy.light.map(row=>row.operation)),ungated=new Set(corpus.ungated.map(row=>row.command));
 for(const row of catalog.operations){
  expect([names.has(row.name)||light.has(row.name),tabled.has(row.name),ungated.has(row.name)].filter(Boolean).length,`${row.name} is classified exactly once`).toBe(1);
 }
 for(const name of ungated)expect(catalog.operations.some(row=>row.name===name),`${name} is a catalogue command`).toBe(true);
});

test("a maintenance command is a tiny prerequisite grant: admitted with memory short, held by critical pressure and active swap",()=>{
 const operation=fast.operations.find(row=>row.name==="maintenance")!;
 expect(operation).toMatchObject({shape:"fixed",prerequisite:true,priority:"interactive"});
 expect(operation.fixedMegabytes,"tiny beside the 2048 MB command class").toBeLessThan(fast.operations.find(row=>row.name==="command")!.fixedMegabytes);expect(operation.minimumMegabytes,"covers the 468 MB peak measured for a collection").toBeGreaterThanOrEqual(512);
 const request=sizeHostRequestV1(fast,{id:"maintenance1",operation:"maintenance",host:{totalMegabytes:16384}})!,waiter={request,arrivedAtMs:1000,pid:4242} as HostWaiterV1,verdict=(sample:HostSampleV1)=>evaluateHostCapacityV1(fast,sample,[],[waiter],2000).decisions[0]!;
 expect(request.prerequisite).toBe(true);
 expect(verdict({...host(),totalMegabytes:16384,availableMegabytes:fast.memory.floorMinimumMegabytes-1})).toMatchObject({verdict:"admit",reason:"override"});
 expect(verdict({...host(),totalMegabytes:16384,availableMegabytes:fast.memory.floorMinimumMegabytes-1,pressure:"critical"})).toMatchObject({verdict:"wait"});
 expect(verdict({...host(),totalMegabytes:16384,availableMegabytes:20000,swapOutMegabytesPerSecond:500})).toMatchObject({verdict:"wait"});
 const ordinary=sizeHostRequestV1(fast,{id:"ordinary001",operation:"command",host:{totalMegabytes:16384}})!;
 const short={...host(),totalMegabytes:16384,availableMegabytes:fast.memory.floorMinimumMegabytes-1};
 expect(evaluateHostCapacityV1(fast,short,[],[{...waiter,request:ordinary}],2000).decisions[0]).toMatchObject({verdict:"admit",reason:"light-lane",reservedMegabytes:ordinary.minimumMegabytes});
 expect(evaluateHostCapacityV1(fast,short,[],[{...waiter,request:{...ordinary,minimumMegabytes:ordinary.fixedMegabytes}}],2000).decisions[0]).toMatchObject({verdict:"wait"});
});

test("the capacity ask of a tabled command reserves the estimate of its operation, a light subcommand asks for nothing and the help of a heavy one neither",()=>{
 for(const row of corpus.rows){
  const ask=buildCapacityAskV1(row.args,{});
  if(row.expect!==null)expect(ask?.operation,row.name).toBe(row.expect.operation);
  else if(row.args[0]==="cache"||row.args[0]==="tools"||row.args[0]==="bench")expect(ask,row.name).toBeUndefined();
 }
 expect(buildCapacityAskV1(["cache","gc","--help"],{})).toBeUndefined();
});

test("a tabled command runs under a grant that its environment carries and its disk admission follows the table",async()=>{
 const directory=join(fresh(),"gate"),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"},sample=async()=>({host:host(),swappedOutMegabytes:0});
 for(const [args,reservedMegabytes,fixedMegabytes] of [[["cache","gc","--reclaim=40GiB"],768,768],[["remote-cache","gc"],768,768],[["bench","run"],1024,2048],[["remote-cache","rotate"],1024,2048]] as const)await withBuildCapacityV1(args,environment,async granted=>{
  expect(granted.handle,args.join(" ")).toMatchObject({reservedMegabytes,inherited:false,plan:{fixedMegabytes}});
  expect(environment.SEMIO_HOST_CAPACITY_GRANT,"the grant id is carried in the environment of every child").toBe(granted.handle!.id);
 },{directory,policy:fast,strip,sample,write:()=>undefined});
 for(const args of [["cache","status"],["tools","list"]])await withBuildCapacityV1(args,environment,async granted=>{expect(granted,args.join(" ")).toMatchObject({handle:undefined});},{directory,policy:fast,strip,sample});
});

test("MOUNTED: the worker a repo command spawns is admitted by the grant of that command, and the same worker without the grant is the root of an unadmitted tree",async()=>{
 const directory=join(fresh(),"gate"),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"},sample=async()=>({host:host(),swappedOutMegabytes:0}),ports=defaultHostWardenPortsV1({hostPolicy:fast,directory:join(directory,"warden"),observe:true});
 const seen:{admitted:number[];bare:number[];held:string[]}={admitted:[],bare:[],held:[]};
 const worker=()=>spawn(process.execPath,["--eval","setTimeout(()=>{},20000)"],{stdio:"ignore",env:{...process.env,...environment}});
 const roots_=async(children:readonly number[],grants:ReturnType<typeof readHostWardenGrantsV1>)=>{
  const table=await ports.table(),subjects=classifyWardenSubjectsV1(table).filter(subject=>children.includes(subject.pid));
  expect(subjects.map(subject=>subject.kind),"the worker is a bun-eval subject the warden may cancel").toEqual(["bun-eval"]);
  return unadmittedWardenRootsV1(table,subjects,grants,undefined,TEST_WARDEN_DOORS_V1).map(subject=>subject.pid);
 };
 const bare=worker();
 try{
  await Bun.sleep(300);
  seen.bare=await roots_([bare.pid!],[]);
 }finally{bare.kill("SIGKILL");}
 await withBuildCapacityV1(["cache","gc","--reclaim=40GiB"],environment,async granted=>{
  const child=worker();
  try{
   await Bun.sleep(300);
   const grants=readHostWardenGrantsV1(join(directory,"warden"));
   seen.held=grants.map(grant=>grant.id);
   expect(grants.find(grant=>grant.id===granted.handle!.id)?.pid,"the repo command holds the grant").toBe(process.pid);
   seen.admitted=await roots_([child.pid!],grants);
  }finally{child.kill("SIGKILL");}
 },{directory,policy:fast,strip,sample,write:()=>undefined});
 expect(seen.bare,"without a grant the worker is unadmitted").toHaveLength(1);
 expect(seen.held).toHaveLength(1);
 expect(seen.admitted,"below the repo command that holds a grant it is admitted").toEqual([]);
 expect(readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json"))).toEqual([]);
},30000);
