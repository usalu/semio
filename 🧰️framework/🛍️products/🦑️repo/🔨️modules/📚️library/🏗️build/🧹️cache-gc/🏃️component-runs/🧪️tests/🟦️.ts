/** 🏃️ Contract: a component run is retired only when its owner record says nothing writes there any more (ended or dead, never live), nothing wrote below it for the declared age, and a run that ended keeps its report for the retention; the verdict equals the fixture and an independent Python model, and the collection removes dead runs on disk while a live run (the calling process) and a run written meanwhile stay untouched.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {endRunV1,writeRunOwnerV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🏃️run-owner/🟦️.ts";
import runOwnerSchema from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🏃️run-owner/🧬️schema/🔣️.json" with {type:"json"};
import {retireComponentRunsV1,retiredComponentRunsV1,type ComponentRunFactV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

type Case=Readonly<{name:string;facts:Readonly<{present:readonly ComponentRunFactV1[]}>;expected:Readonly<{retire:readonly string[];trim:readonly string[];keep:Readonly<Record<string,string>>}>}>;
const cases=fixture.cases as readonly Case[],policy=schema.properties.policy.properties,python=testPythonV1()??"python3",HOUR=3_600_000,DAY=24*HOUR;
const verdict=(facts:Case["facts"])=>{const {retire,trim,keep}=retiredComponentRunsV1(facts);return {retire:[...retire],trim:[...trim],keep:{...keep}};};

test("every fixture case has its declared verdict",()=>{for(const row of cases)expect({name:row.name,...verdict(row.facts)}).toEqual({name:row.name,...row.expected});});

test("the verdicts equal an independent Python model",()=>{
 const result=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),String(policy.minimumAgeMilliseconds.const),String(policy.retentionMilliseconds.const),String(policy.maximumHandledPerRun.const),runOwnerSchema.properties.policy.properties.runPattern.const],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(result.status).toBe(0);
 expect(JSON.parse(result.stdout)).toEqual(cases.map(row=>verdict(row.facts)));
});

function run(runs:string,name:string,options:Readonly<{ageMs:number;owner:"live"|"dead"|"ended"|"none"|"remote";work?:boolean}>):string{
 const path=join(runs,name),now=Date.now();
 mkdirSync(join(path,"r"),{recursive:true});writeFileSync(join(path,"r","report.md"),"report");
 if(options.work!==false){mkdirSync(join(path,"w","k"),{recursive:true});writeFileSync(join(path,"w","k","component.wasm"),"x".repeat(4096));mkdirSync(join(path,"l"));writeFileSync(join(path,"l","cargo.log"),"log");}
 if(options.owner==="live")writeRunOwnerV1(path);
 if(options.owner==="dead"){const child=spawnSync(process.execPath,["-e",""]);writeRunOwnerV1(path,{pid:child.pid??2147483646,startMs:now-DAY});}
 if(options.owner==="ended"){writeRunOwnerV1(path);endRunV1(path,now);}
 if(options.owner==="remote")writeFileSync(join(path,"owner.json"),JSON.stringify({version:1,pid:process.pid,startMs:1,host:"another-host-"+now}));
 const past=(now-options.ageMs)/1000;
 for(const entry of [join(path,"w","k","component.wasm"),join(path,"w","k"),join(path,"w"),join(path,"l","cargo.log"),join(path,"l"),join(path,"r","report.md"),join(path,"r"),join(path,"owner.json"),path])if(existsSync(entry))utimesSync(entry,past,past);
 return path;
}

test("the collection retires dead and expired runs on disk and never touches a live run or a run written meanwhile",async()=>{
 const store=mkdtempSync(join(tmpdir(),"semio-runs-")),runs=join(store,policy.directory.const),signal=new AbortController().signal;
 try{
  const live=run(runs,"wLive01",{ageMs:3*DAY,owner:"live"}),dead=run(runs,"wDead01",{ageMs:HOUR,owner:"dead"}),youngDead=run(runs,"wDead02",{ageMs:1000,owner:"dead"}),
   ended=run(runs,"wEnded1",{ageMs:HOUR,owner:"ended",work:false}),endedOld=run(runs,"wEnded2",{ageMs:2*DAY,owner:"ended",work:false}),
   free=run(runs,"wFree01",{ageMs:2*DAY,owner:"none"}),freeYoung=run(runs,"wFree02",{ageMs:HOUR,owner:"none"}),remote=run(runs,"wRemot1",{ageMs:HOUR,owner:"remote"});
  mkdirSync(join(runs,"notes"));
  const planned=await retireComponentRunsV1(store,true,"en",signal);
  expect(planned).toContain("Would retire 3 component runs");
  expect(existsSync(dead)&&existsSync(join(dead,"w"))).toBe(true);
  const done=await retireComponentRunsV1(store,false,"en",signal);
  expect(done).toContain("Retired 3 component runs");expect(done).toContain("1 trimmed");expect(done).toContain("1 running");
  expect(existsSync(join(live,"w","k","component.wasm"))).toBe(true);
  expect(existsSync(join(dead,"w"))).toBe(false);expect(existsSync(join(dead,"l"))).toBe(false);expect(existsSync(join(dead,"r","report.md"))).toBe(true);expect(existsSync(join(dead,"owner.json"))).toBe(true);
  expect(existsSync(join(youngDead,"w"))).toBe(true);
  expect(existsSync(ended)).toBe(true);expect(existsSync(endedOld)).toBe(false);
  expect(existsSync(free)).toBe(false);expect(existsSync(freeYoung)).toBe(true);expect(existsSync(remote)).toBe(true);expect(existsSync(join(runs,"notes"))).toBe(true);
  expect(await retireComponentRunsV1(store,false,"de",signal)).toBe(schema.properties.policy.properties.messages.properties.none.properties.de.const);
 }finally{rmSync(store,{recursive:true,force:true});}
});

test("a store without runs and a cancelled collection decide nothing",async()=>{
 const store=mkdtempSync(join(tmpdir(),"semio-runs-")),runs=join(store,policy.directory.const);
 try{
  expect(await retireComponentRunsV1(store,false,"en",new AbortController().signal)).toContain("No component runs");
  const dead=run(runs,"wDead01",{ageMs:2*DAY,owner:"dead"}),stop=new AbortController();stop.abort();
  await expect(retireComponentRunsV1(store,false,"en",stop.signal)).rejects.toThrow();
  expect(existsSync(dead)).toBe(true);
 }finally{rmSync(store,{recursive:true,force:true});}
});
