/** 📏️ Contract: a whole graph read is bounded by the memory the host really has: the pool width follows the free memory and the largest worker measured in the read (never a fixed number), the swap lines narrow and hold it, waiting foreground work and the parent bound narrow it too, no verdict ever restarts the read, a short host gets the typed refusal, and all of it applies to a read that still makes progress (the old rule judged only a silent read).
 * @see ../../../🕸️graph/🔭️read/📏️bound/🟦️.ts */
import Ajv from"ajv";
import{expect,test}from"bun:test";
import{existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync,chmodSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{HOST_WARDEN_POLICY_V1}from"../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import{testPythonV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{PLAN_STAGE_POLICY_V1}from"../../../../../🧠️memory/🪜️plan-stage/🟨️.mjs";
import{readWidthV1}from"../../../../../🕸️graph/🕰️generations/🧭️steering/🟨️.mjs";
import{wantedServerPolicyV1}from"../../../../../🪪️graph-state/🙋️wanted/🛠️server/🟦️.ts";
import schema from"../../../🕸️graph/🔭️read/📏️bound/🧬️schema/🔣️.json"with{type:"json"};
import wantedSchema from"../../../../../🪪️graph-state/🙋️wanted/🧬️schema/🔣️.json"with{type:"json"};
import{GRAPH_READ_BOUND_POLICY_V1,GRAPH_READ_BOUND_TEXTS_V1,createGraphReadBoundV1,graphReadBoundLineV1,graphReadBoundTextV1,graphReadBoundV1,type GraphReadBoundInputV1}from"../../../🕸️graph/🔭️read/📏️bound/🟦️.ts";
import{GRAPH_READ_FILES_V1,inferGraphReadV1}from"../../../🕸️graph/🔭️read/🟦️.ts";
import type{ReadMemorySampleV1}from"../../../🕸️graph/🔬️stall/🌳️tree/🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),python=testPythonV1(),policy=GRAPH_READ_BOUND_POLICY_V1;
type Row=(typeof fixture.rows)[number];
const inputOf=(row:Row):GraphReadBoundInputV1=>({sample:{parentGrantMegabytes:undefined,...row.sample} as unknown as ReadMemorySampleV1,workerPeakMegabytes:row.workerPeakMegabytes??undefined,cores:row.cores,currentWidth:row.currentWidth??undefined});
const model=(doc:object)=>{
 expect(python,"python3 is required for the independent model").toBeTruthy();
 const file=join(mkdtempSync(join(tmpdir(),"graph-bound-")),"rows.json");writeFileSync(file,JSON.stringify(doc));
 try{const ran=Bun.spawnSync([python!,"-I",join(here,"🐍️.py"),file]);expect(ran.exitCode,ran.stderr.toString()).toBe(0);return JSON.parse(ran.stdout.toString()) as Record<string,unknown>[];}finally{rmSync(dirname(file),{recursive:true,force:true});}
};

test("the declared policy is the one the fixture was written for, and its lines are the warden lines and the floor of the plan stages",()=>{
 expect(fixture.policy).toEqual(policy);
 expect(policy.swapGuardBasisPoints).toBe(HOST_WARDEN_POLICY_V1.swapUsedGuardBasisPoints);
 expect(policy.swapDangerBasisPoints).toBe(HOST_WARDEN_POLICY_V1.swapUsedDangerBasisPoints);
 expect(policy.swapActiveMegabytesPerSecond).toBe(HOST_WARDEN_POLICY_V1.swapActiveMegabytesPerSecond);
 expect(policy.floorMegabytes).toBe(PLAN_STAGE_POLICY_V1.availableFloorMegabytes);
 expect(policy.decisionMilliseconds).toBe(wantedServerPolicyV1.memorySampleMilliseconds);
});

test("every row of the table is judged as the fixture says and as the independent model says",()=>{
 const python3=model(fixture);expect(python3.length).toBe(fixture.rows.length);
 fixture.rows.forEach((row,index)=>{expect(graphReadBoundV1(inputOf(row)),row.name).toEqual(row.expected as never);expect(python3[index],row.name).toEqual(row.expected as never);});
 expect(new Set(fixture.rows.map(row=>row.expected.code)).size,"every code of the bound is covered").toBe(schema.definitions.Verdict.properties.code.enum.length);
 expect(new Set(fixture.rows.map(row=>row.expected.action))).toEqual(new Set(schema.definitions.Verdict.properties.action.enum));
});

test("a seeded table of 300 samples is judged the same by the code and by the model, and every verdict keeps the schema",()=>{
 let seed=20261201;const next=(count:number)=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return Math.floor(seed/4294967296*count);};
 const rows=Array.from({length:300},(_,at):Row=>{
  const children=Array.from({length:next(4)===0?next(2):next(12)},(_,pid)=>({pid:100+pid,megabytes:200+next(1800)}));
  const total=next(5)===0?undefined:[8192,16384,32768,65536][next(4)]!;
  const sample={pressure:"normal",availableMegabytes:next(3)===0?next(1500):next(30000),parentMegabytes:500+next(7000),grantedMegabytes:0,children,...total===undefined?{}:{totalMegabytes:total,swapUsedMegabytes:next(total),swapOutMegabytesPerSecond:next(3)===0?next(200):null},...next(4)===0?{foregroundWaiting:1+next(3)}:{}};
  return{name:"seeded "+at,sample,workerPeakMegabytes:next(3)===0?null:200+next(1800),cores:1+next(16),currentWidth:next(3)===0?null:1+next(9),expected:undefined as never} as Row;
 });
 const python3=model({policy,rows}),valid=new Ajv({strict:false}).compile(schema.definitions.Verdict);
 rows.forEach((row,index)=>{const own=graphReadBoundV1(inputOf(row));expect(own,row.name).toEqual(python3[index] as never);expect(valid(own),row.name+" "+JSON.stringify(valid.errors)).toBe(true);});
 expect(new Set(rows.map((row,index)=>String(python3[index]!.action))).size,"the seeded table reaches every action").toBe(schema.definitions.Verdict.properties.action.enum.length);
});

test("the pool width is not a fixed number: the same host carries more workers of 600 MB than of 1800 MB",()=>{
 const sample={pressure:"normal",availableMegabytes:9000,parentMegabytes:2000,parentGrantMegabytes:undefined,grantedMegabytes:0,children:[],totalMegabytes:32768,swapUsedMegabytes:0,swapOutMegabytesPerSecond:null};
 const wide=(peak:number)=>graphReadBoundV1({sample,workerPeakMegabytes:peak,cores:12,currentWidth:9}).headroomWorkers;
 expect(wide(600)).toBe(Math.floor((9000-4096)/600));expect(wide(1800)).toBe(Math.floor((9000-4096)/1800));expect(wide(600)).toBeGreaterThan(wide(1800));
});

const sampleOf=(over:Partial<ReadMemorySampleV1>):ReadMemorySampleV1=>({pressure:"normal",availableMegabytes:20000,parentMegabytes:2000,parentGrantMegabytes:undefined,grantedMegabytes:0,children:[],totalMegabytes:32768,swapUsedMegabytes:100,swapOutMegabytesPerSecond:null,...over});
const kids=(count:number,megabytes:number)=>Array.from({length:count},(_,at)=>({pid:200+at,megabytes}));
const harness=(language:"en"|"de"="en")=>{
 let at=1_000_000;const published:{workers:number;hold:boolean;code:string}[]=[],shed:number[][]=[],lines:string[]=[],stops:{en:string;de:string}[]=[];
 const bound=createGraphReadBoundV1({language,cores:12,now:()=>at,ports:{publish:width=>published.push(width),shed:pids=>shed.push([...pids]),say:line=>lines.push(line),stop:reason=>stops.push(reason)}});
 return{bound,published,shed,lines,stops,advance:(milliseconds:number)=>{at+=milliseconds;}};
};

test("the tracker ramps a calm read one worker per decision, learns the largest worker of the read and says a line only when the verdict changes or the report time has passed",()=>{
 const h=harness();
 for(let step=0;step<3;step++)h.bound.step(sampleOf({}),{done:step,total:5151});
 expect(h.published.map(row=>row.workers)).toEqual([2,3,4]);
 expect(h.lines.length,"the width changes at each step, so each step speaks").toBe(3);
 const again=harness();
 again.bound.step(sampleOf({children:kids(2,1500),availableMegabytes:6000}),{done:0,total:5151});
 const verdict=again.bound.step(sampleOf({children:kids(2,900),availableMegabytes:6000}),{done:0,total:5151})!;
 expect(verdict.headroomWorkers,"the peak of 1500 MB measured before still counts").toBe(Math.floor((6000+1800-4096)/1500));
 const quiet=harness();quiet.bound.step(sampleOf({}),undefined);quiet.bound.step(sampleOf({}),undefined);quiet.bound.step(sampleOf({}),undefined);
 quiet.advance(policy.reportMilliseconds);quiet.bound.step(sampleOf({}),undefined);
 expect(quiet.lines.length).toBeGreaterThanOrEqual(3);
});

test("the incident: nine workers, swap at 75 percent, 600 MB free, a read that still progresses: one worker, no further job, the largest children shed, then the typed refusal when one is left",()=>{
 const h=harness("de");
 const first=h.bound.step(sampleOf({availableMegabytes:600,parentMegabytes:3800,children:kids(9,400),swapUsedMegabytes:24600}),{done:3000,total:5151})!;
 expect(first).toMatchObject({action:"narrow",code:"swap-danger",width:1,hold:true});
 expect(h.published.at(-1)).toEqual({workers:1,hold:true,code:"swap-danger"});expect(h.shed).toEqual([[200,201,202,203,204,205,206,207]]);
 expect(h.lines.at(-1)).toContain("swap-danger");expect(h.lines.at(-1)).toContain("keine weitere Aufgabe");
 const last=h.bound.step(sampleOf({availableMegabytes:700,parentMegabytes:3800,children:kids(1,400),swapUsedMegabytes:24600}),{done:3010,total:5151})!;
 expect(last).toMatchObject({action:"refuse",code:"host-short"});
 expect(h.stops.length).toBe(1);expect(h.stops[0]!.en).toBe(graphReadBoundTextV1("refusal",{available:700,swap:24600,total:32768,done:3010,owners:5151},"en"));expect(h.stops[0]!.de).toContain("700 MB frei");
 expect(h.bound.step(sampleOf({}),undefined),"a decision that ended the read is taken once").toBeUndefined();expect(h.stops.length).toBe(1);
});

test("a parent above its bound is held at the minimum width for as long as it stays there, and no decision ever ends the read for it",()=>{
 const h=harness();const heavy=sampleOf({parentMegabytes:6200});
 for(let step=0;step<20;step++){h.advance(policy.reportMilliseconds*10);h.bound.step(heavy,{done:100+step*500,total:5151});}
 expect(h.stops.length,"the heap is cut at its retainer, never by ending the read").toBe(0);
 expect(h.published.every(row=>row.workers===1&&row.code==="heap-bound")).toBe(true);
 expect(schema.definitions.Verdict.properties.action.enum).toEqual(["none","narrow","refuse"]);
 expect(Object.keys(policy).filter(key=>/restart/iu.test(key))).toEqual([]);expect(Object.keys(GRAPH_READ_BOUND_TEXTS_V1.en)).not.toContain("restart");
});

test("the incident of 12/02: a parent that keeps growing to 14 GB while owners finish is ended after three decisions in a row past the hard budget with the typed bilingual reason, a dip below the budget resets the count, and it is decided once",()=>{
 const h=harness("de"),over=sampleOf({parentMegabytes:14336,swapUsedMegabytes:5000,totalMegabytes:8192});
 expect(policy.parentHardMegabytes).toBeGreaterThan(policy.parentBoundMaximumMegabytes);
 h.bound.step(over,{done:2000,total:5170});h.bound.step(over,{done:2001,total:5170});h.bound.step(sampleOf({parentMegabytes:3000}),{done:2002,total:5170});
 expect(h.stops.length,"two in a row then a dip: no end").toBe(0);
 for(let step=0;step<3;step++)h.bound.step(over,{done:2090,total:5170});
 expect(h.stops.length).toBe(1);
 const fields={parent:14336,bound:policy.parentBoundMaximumMegabytes,hard:policy.parentHardMegabytes,decisions:3,available:20000,swap:5000,total:8192,done:2090,owners:5170};
 expect(h.stops[0]!.en).toBe(graphReadBoundTextV1("heapRefusal",fields,"en"));expect(h.stops[0]!.de).toBe(graphReadBoundTextV1("heapRefusal",fields,"de"));
 expect(h.stops[0]!.de).toContain("14336 MB");expect(h.stops[0]!.en).toContain("hard budget of 9216 MB");
 expect(h.bound.step(over,undefined),"decided once").toBeUndefined();expect(h.stops.length).toBe(1);
});

test("the texts: every code has a reason in both languages, the lines carry the same fields in both, and no text is a default",()=>{
 const{en,de}=GRAPH_READ_BOUND_TEXTS_V1,codes=schema.definitions.Verdict.properties.code.enum;
 expect(Object.keys(en.why).sort()).toEqual([...codes].sort());expect(Object.keys(de.why).sort()).toEqual([...codes].sort());
 for(const key of["line","refusal","heapRefusal"]as const)expect([...en[key].matchAll(/\{([a-z]+)\}/gu)].map(hit=>hit[1]).sort(),key).toEqual([...de[key].matchAll(/\{([a-z]+)\}/gu)].map(hit=>hit[1]).sort());
 const verdict=graphReadBoundV1({sample:sampleOf({}),workerPeakMegabytes:undefined,cores:12,currentWidth:undefined});
 const facts={peakMegabytes:1118,sample:sampleOf({}),done:1,owners:2};
 expect(graphReadBoundLineV1(verdict,facts,"en")).not.toBe(graphReadBoundLineV1(verdict,facts,"de"));expect(graphReadBoundLineV1(verdict,facts,"en")).not.toMatch(/\{[a-z]+\}/u);expect(graphReadBoundLineV1(verdict,facts,"de")).not.toMatch(/\{[a-z]+\}/u);
 expect(wantedSchema.definitions.Server.const.watchMilliseconds).toBeLessThanOrEqual(policy.decisionMilliseconds);
});

const fakeRepo=(script:string)=>{const dir=mkdtempSync(join(tmpdir(),"graph-bound-repo-")),path=join(dir,"repo");writeFileSync(path,"#!/bin/sh\n"+script+"\n");chmodSync(path,0o755);return{dir,path};};
const progressing='n=0\nwhile :; do n=$((n+1)); echo "[owners] owners $n of 5151 done: 0 present, 0 fetched from the fleet, $n inferred here (27 running), 0 wanted from the fleet, 0 stale in the fleet" >&2; sleep 0.05; done';
const fast={...wantedServerPolicyV1,inferStallMilliseconds:20_000,watchMilliseconds:30,memorySampleMilliseconds:30,memoryOverrunMilliseconds:600_000,stallDumpMilliseconds:600_000};
const small={...policy,decisionMilliseconds:40};

test("a read that makes progress every 50 ms is narrowed, shed and its width published although the old rule (silent for minutes) never looked at it",async()=>{
 const{dir,path}=fakeRepo(progressing),steer=mkdtempSync(join(tmpdir(),"graph-bound-steer-")),read=mkdtempSync(join(tmpdir(),"graph-bound-dir-")),shed:number[][]=[],lines:string[]=[];
 try{
  const run=await inferGraphReadV1({command:path,cwd:tmpdir(),environment:{},reason:"refresh",signal:AbortSignal.timeout(1500),language:"en",policy:fast,directory:read,steerDirectory:steer,boundPolicy:small,cores:12,say:line=>lines.push(line),shed:pids=>shed.push([...pids]),
   measure:async()=>sampleOf({availableMegabytes:600,parentMegabytes:3800,children:kids(9,400),swapUsedMegabytes:24600})});
  expect(run.detail).toBe("detached");
  expect(shed.length).toBeGreaterThanOrEqual(1);expect(shed[0]).toEqual([200,201,202,203,204,205,206,207]);
  const width=readWidthV1({SEMIO_GRAPH_STEER_DIRECTORY:steer});expect(width).toMatchObject({workers:1,hold:true,code:"swap-danger"});
  expect(lines.some(line=>line.startsWith("graph read bound: swap-danger: 1 worker(s), no further job"))).toBe(true);
  expect(existsSync(join(read,GRAPH_READ_FILES_V1.stop))).toBe(false);
 }finally{rmSync(dir,{recursive:true,force:true});rmSync(steer,{recursive:true,force:true});rmSync(read,{recursive:true,force:true});}
},30000);

test("a short host at the minimum width ends the read with the typed refusal, one stop record in both languages, and no width file is left behind",async()=>{
 const{dir,path}=fakeRepo(progressing),steer=mkdtempSync(join(tmpdir(),"graph-bound-steer-")),read=mkdtempSync(join(tmpdir(),"graph-bound-dir-"));
 try{
  const run=await inferGraphReadV1({command:path,cwd:tmpdir(),environment:{},reason:"refresh",signal:undefined,language:"de",policy:fast,directory:read,steerDirectory:steer,boundPolicy:small,cores:12,senderPid:4242,
   measure:async()=>sampleOf({availableMegabytes:700,parentMegabytes:3800,children:kids(1,400),swapUsedMegabytes:24600})});
  expect(run.ok).toBe(false);expect(run.detail).toContain("700 MB frei");
  const row=JSON.parse(readFileSync(join(read,GRAPH_READ_FILES_V1.stop),"utf8"));
  expect(new Ajv({strict:false}).compile(wantedSchema.definitions.ReadStop)(row)).toBe(true);
  expect(row).toMatchObject({verdict:"memory-overrun",sender:{rule:"overrun-rule",pid:4242}});expect(row.reason.en).toContain("700 MB free");expect(row.reason.de).toBe(run.detail);
  expect(readWidthV1({SEMIO_GRAPH_STEER_DIRECTORY:steer})).toBeUndefined();
 }finally{rmSync(dir,{recursive:true,force:true});rmSync(steer,{recursive:true,force:true});rmSync(read,{recursive:true,force:true});}
},30000);
