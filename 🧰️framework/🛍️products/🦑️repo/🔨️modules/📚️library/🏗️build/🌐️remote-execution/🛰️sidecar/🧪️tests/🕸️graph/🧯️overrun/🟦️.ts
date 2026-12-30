/** 🧯️ Contract: a running whole-graph read is judged against its own plan: a machine that is not short never touches it, the farm children are shed before anything is stopped, and only a read without children whose own memory is twice its grant is stopped, with one typed bilingual record that names the sender, the reason and how far the read was. The table of rows is decided by `readMemoryActionV1` and by the independent Python model; the read of 41605 (stopped at 08:20 by the former rule with 8693 MB free) is the first row.
 * @see ../../../🕸️graph/🔬️stall/🌳️tree/🟦️.ts */
import Ajv from"ajv";
import{expect,test}from"bun:test";
import{chmodSync,existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{wantedServerPolicyV1}from"../../../../../🪪️graph-state/🙋️wanted/🛠️server/🟦️.ts";
import{wantedTextV1}from"../../../../../🪪️graph-state/🙋️wanted/🟦️.ts";
import schema from"../../../../../🪪️graph-state/🙋️wanted/🧬️schema/🔣️.json"with{type:"json"};
import{inferGraphReadV1,GRAPH_READ_FILES_V1}from"../../../🕸️graph/🔭️read/🟦️.ts";
import{parseProcessTableV1,readMemoryActionV1,readMemorySampleV1,readTreeRowsV1,summarizeReadTreeV1,type ReadMemoryActionV1,type ReadMemorySampleV1}from"../../../🕸️graph/🔬️stall/🌳️tree/🟦️.ts";
import{testPythonV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};
import{Database}from"bun:sqlite";
import{graphReadBoundV1}from"../../../🕸️graph/🔭️read/📏️bound/🟦️.ts";

type Decision={action:ReadMemoryActionV1["action"];why:ReadMemoryActionV1["why"];pids:number[]};
const here=dirname(fileURLToPath(import.meta.url)),policy=wantedServerPolicyV1;
const sampleOf=(row:(typeof fixture.rows)[number]):ReadMemorySampleV1=>({pressure:row.pressure,availableMegabytes:row.availableMegabytes,parentMegabytes:row.parentMegabytes,parentGrantMegabytes:row.parentGrantMegabytes??undefined,grantedMegabytes:row.grantedMegabytes,children:row.children});
const decide=(row:(typeof fixture.rows)[number])=>readMemoryActionV1({sample:sampleOf(row),silentMilliseconds:row.silentMilliseconds,shedAgeMilliseconds:row.shedAgeMilliseconds??undefined,policy});

test("the declared policy is the one the fixture was written for",()=>{
 expect({memoryOverrunFactor:policy.memoryOverrunFactor,memoryOverrunMilliseconds:policy.memoryOverrunMilliseconds,memoryShortMegabytes:policy.memoryShortMegabytes,memoryShedSettleMilliseconds:policy.memoryShedSettleMilliseconds}).toEqual(fixture.policy);
});

test("every row of the table is decided as the fixture says and as the independent model says",()=>{
 const python=testPythonV1();expect(python,"python3 is required for the independent model").toBeTruthy();
 const ran=Bun.spawnSync([python!,"-I",join(here,"🐍️.py"),join(here,"🔣️.json")]);expect(ran.exitCode,ran.stderr.toString()).toBe(0);
 const model=JSON.parse(ran.stdout.toString()) as {action:string;why:string;pids:number[];oldRuleStops:boolean}[];
 expect(model.length).toBe(fixture.rows.length);
 fixture.rows.forEach((row,index)=>{
  const own=decide(row);
  const expected=row.expected as Decision;
  expect({action:own.action,why:own.why,pids:own.pids},row.name).toEqual(expected);
  expect({action:model[index]!.action,why:model[index]!.why,pids:model[index]!.pids},row.name).toEqual(expected);
  expect(model[index]!.oldRuleStops,row.name).toBe(row.oldRuleStops);
 });
 expect(fixture.rows.some(row=>row.oldRuleStops&&decide(row).action!=="stop")).toBe(true);
});

test("the plan budget is the parent as it is plus the children as the gate funded them, and the footprint is what the tree holds",()=>{
 const row=fixture.rows[3]!,own=decide(row);
 expect(own.footprintMegabytes).toBe(3500+1400+1300+500);expect(own.budgetMegabytes).toBe(3500+1500);
});

test("the sample of a tree names the reader, its children, the grant of the read and every grant of the tree, and nothing else",()=>{
 const lines=fixture.sample.table.map(([pid,parent,,command])=>`${pid} ${parent} 10:00 1.0 0 S ${command}`),rows=parseProcessTableV1(lines.join("\n")),footprints=new Map(fixture.sample.table.map(([pid,,megabytes])=>[pid as number,megabytes as number]));
 const tree=summarizeReadTreeV1(readTreeRowsV1(rows,100),footprints);
 const view={host:{pressure:"warn",availableMegabytes:8693},grants:fixture.sample.grants};
 expect(readMemorySampleV1(tree,100,view)).toEqual({pressure:"warn",availableMegabytes:8693,parentMegabytes:3201,parentGrantMegabytes:3072,grantedMegabytes:4272,children:[{pid:102,megabytes:1400},{pid:103,megabytes:1300}]});
 expect(readMemorySampleV1(tree,100,undefined)).toMatchObject({pressure:"normal",parentGrantMegabytes:undefined,grantedMegabytes:0});
});

for(const row of fixture.moments)test("the swap guard ends only surplus helpers of the graph: "+row.name,()=>{
 const rows=parseProcessTableV1(row.table.map(([pid,parent,,command])=>`${pid} ${parent} 10:00 1.0 0 S ${command}`).join("\n")),footprints=new Map(row.table.map(([pid,,megabytes])=>[pid as number,megabytes as number]));
 expect(rows).toHaveLength(row.table.length);
 const sample=readMemorySampleV1(summarizeReadTreeV1(readTreeRowsV1(rows,100),footprints),100,{host:{pressure:"warn",availableMegabytes:8627,totalMegabytes:32768,swapUsedMegabytes:14456,swapOutMegabytesPerSecond:0},grants:[]});
 const verdict=graphReadBoundV1({sample,workerPeakMegabytes:undefined,cores:10,currentWidth:1}),db=new Database(":memory:");
 try{
  const surplus=db.query("SELECT json_extract(value,'$[0]') AS pid FROM json_each(?1) WHERE json_extract(value,'$[3]') LIKE '%--semio-role=graph-farm-worker%' OR json_extract(value,'$[3]') LIKE '%project-farm/%worker/%' OR json_extract(value,'$[3]') LIKE '%walk-farm/%child/%' ORDER BY json_extract(value,'$[2]') DESC LIMIT max(0,(SELECT count(*) FROM json_each(?1) WHERE json_extract(value,'$[3]') LIKE '%--semio-role=graph-farm-worker%' OR json_extract(value,'$[3]') LIKE '%-farm/%')-?2)").all(JSON.stringify(row.table),verdict.width) as {pid:number}[];
  expect([...verdict.shed]).toEqual(row.ended);expect(surplus.map(found=>found.pid)).toEqual(row.ended);
 }finally{db.close();}
});

const fakeRepo=(script:string)=>{const dir=mkdtempSync(join(tmpdir(),"graph-overrun-")),path=join(dir,"repo");writeFileSync(path,"#!/bin/sh\n"+script+"\n");chmodSync(path,0o755);return{dir,path};};
const small={...policy,inferStallMilliseconds:20_000,watchMilliseconds:30,memorySampleMilliseconds:30,memoryOverrunMilliseconds:200,memoryShedSettleMilliseconds:60,stallDumpMilliseconds:600_000};
const short=(children:ReadMemorySampleV1["children"],parent=7000):ReadMemorySampleV1=>({pressure:"critical",availableMegabytes:300,parentMegabytes:parent,parentGrantMegabytes:3072,grantedMegabytes:3072,children});

test("a short machine sheds the children first and stops the read only when none is left, with one record that names the sender, the reason and the progress",async()=>{
 const{dir,path}=fakeRepo('echo "[repo] still working" >&2\nexec sleep 30'),steer=mkdtempSync(join(tmpdir(),"graph-overrun-steer-")),shed:number[][]=[],lines:string[]=[];
 let children:ReadMemorySampleV1["children"]=[{pid:41,megabytes:1400},{pid:42,megabytes:900}];
 try{
  const over=await inferGraphReadV1({command:path,cwd:tmpdir(),environment:{},reason:"request",signal:undefined,language:"de",policy:small,directory:steer,senderPid:4242,say:line=>lines.push(line),shed:pids=>{shed.push([...pids]);children=[];},measure:async()=>short(children)});
  expect(shed).toEqual([[41,42]]);
  expect(over.ok).toBe(false);expect(over.detail).toBe(wantedTextV1("memoryOverrun","de",{footprint:7000,times:"2.3",grant:3072,available:300,minutes:"0.0"}));
  const row=JSON.parse(readFileSync(join(steer,GRAPH_READ_FILES_V1.stop),"utf8"));
  expect(new Ajv({strict:false}).compile(schema.definitions.ReadStop)(row)).toBe(true);
  expect(row).toMatchObject({verdict:"memory-overrun",sender:{rule:"overrun-rule",pid:4242},reason:{en:wantedTextV1("memoryOverrun","en",{footprint:7000,times:"2.3",grant:3072,available:300,minutes:"0.0"}),de:over.detail}});
  expect(lines.some(line=>line.includes("4242")&&line.includes("overrun-rule"))).toBe(true);
  expect(lines.some(line=>line===wantedTextV1("memoryShed","de",{available:300,pressure:"critical",footprint:9300,budget:7000,pids:"41, 42"}))).toBe(true);
 }finally{rmSync(dir,{recursive:true,force:true});rmSync(steer,{recursive:true,force:true});}
},30000);

test("children that are shed again and again never end the read: it runs on while the machine is short and a child is left",async()=>{
 const{dir,path}=fakeRepo('echo "[repo] still working" >&2\nexec sleep 30'),steer=mkdtempSync(join(tmpdir(),"graph-overrun-steer-")),shed:number[][]=[];
 try{
  const run=await inferGraphReadV1({command:path,cwd:tmpdir(),environment:{},reason:"request",signal:AbortSignal.timeout(1200),language:"en",policy:small,directory:steer,shed:pids=>{shed.push([...pids]);},measure:async()=>short([{pid:41,megabytes:1400}])});
  expect(run.detail).toBe("detached");expect(shed.length).toBeGreaterThanOrEqual(2);expect(existsSync(join(steer,GRAPH_READ_FILES_V1.stop))).toBe(false);
 }finally{rmSync(dir,{recursive:true,force:true});rmSync(steer,{recursive:true,force:true});}
},30000);
