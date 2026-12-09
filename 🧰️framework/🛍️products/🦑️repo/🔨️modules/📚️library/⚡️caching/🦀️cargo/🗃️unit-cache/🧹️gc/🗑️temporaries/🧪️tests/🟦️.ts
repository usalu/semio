/** 🧪️ Tests for the compiler temporaries collector: the plan against an independent Python/SQLite model and the authored vectors, and a throwaway cache root with stale, young, held and cancelled collections. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import {lanePathsV1} from "../../../🧵️lane/🟦️.ts";
import {TEMPORARIES_POLICY_V1 as policy,collectTemporariesV1,planTemporariesV1,temporariesTextV1,type TemporaryFileV1} from "../🟦️.ts";

const hour=3600000,here=dirname(fileURLToPath(import.meta.url)),schemaPath=join(here,"..","🧬️schema","🔣️.json");
const oracle=(states:readonly unknown[]):unknown=>{const run=spawnSync("python3",["-I",join(here,"🐍️.py"),schemaPath],{input:JSON.stringify(states),encoding:"utf8",maxBuffer:1<<28});if(run.status!==0)throw Error("Python temporaries oracle failed: "+run.stderr);return JSON.parse(run.stdout);};

test("every vector validates against the schema and matches the planner and the independent Python/SQLite oracle",()=>{
 for(const row of fixture.vectors)expect(validateJsonSchemaSubset({definitions:schema.definitions,$ref:"#/definitions/Vector"},row),row.name).toEqual([]);
 fixture.vectors.forEach(row=>expect(planTemporariesV1(row.input as Parameters<typeof planTemporariesV1>[0]).map(file=>file.path),row.name).toEqual(row.remove));
 expect(oracle(fixture.vectors.map(row=>row.input))).toEqual(fixture.vectors.map(row=>row.remove));
});

test("200 seeded random states give the same plan from the planner and the independent oracle",()=>{
 let seed=20261208;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return seed%limit;},now=2000*hour,states=Array.from({length:200},()=>({pressure:next(2)===0,nowMs:now,files:Array.from({length:next(12)},(_,at):TemporaryFileV1=>({path:`/r/l/a/z/${at}`,lane:"a",bytes:next(50)*4096,lastUsedMs:now-next(60)*hour/4-next(3)*30000}))}));
 expect(oracle(states)).toEqual(states.map(state=>planTemporariesV1(state).map(file=>file.path)));
});

function scratch(root:string,lane:string,name:string,ageMs:number,bytes=65536):string{
 const paths=lanePathsV1(root,lane),file=join(paths.temporaries,name),directory=dirname(file);mkdirSync(directory,{recursive:true});writeFileSync(file,Buffer.alloc(bytes,7));
 const when=(Date.now()-ageMs)/1000;utimesSync(file,when,when);return file;
}

test("without pressure only files untouched for the stale age go, under pressure every file older than the minimum age; young files and held lanes stay, a dry run removes nothing and both languages exist",async()=>{
 const base=mkdtempSync(join(realpathSync(tmpdir()),"temporaries-")),root=join(base,"u");
 try{
  const old=scratch(root,"a","rustc-1/codegen.o",30*hour),mid=scratch(root,"a","mid.o",5*hour),young=scratch(root,"a","young.o",5000),busy=scratch(root,"b","busy.o",30*hour),lines:string[]=[],report={language:"en" as const,write:(line:string)=>{lines.push(line);}},compilerActive=(lane:string)=>lane==="b";
  const dry=await collectTemporariesV1(root,{dryRun:true,pressure:true,compilerActive,report});
  expect(dry.removedFiles).toBe(2);expect(dry.held).toBe(1);expect(dry.freedBytes).toBeGreaterThan(0);expect(existsSync(old)&&existsSync(mid)).toBe(true);
  expect(lines.some(line=>line.includes("would remove 2 temporary files of lane a"))).toBe(true);
  const plenty=await collectTemporariesV1(root,{dryRun:false,pressure:false,compilerActive});
  expect(plenty.removedFiles).toBe(1);expect(existsSync(old)).toBe(false);expect(existsSync(dirname(old))).toBe(false);expect(existsSync(mid)&&existsSync(young)&&existsSync(busy)).toBe(true);
  const pressed=await collectTemporariesV1(root,{dryRun:false,pressure:true,compilerActive,report:{language:"de",write:line=>lines.push(line)}});
  expect(pressed.removedFiles).toBe(1);expect(existsSync(mid)).toBe(false);expect(existsSync(young)&&existsSync(busy)).toBe(true);
  expect(lines.some(line=>line.includes("Temporärdateien")&&line.includes("entfernt"))).toBe(true);
  const after=await collectTemporariesV1(root,{dryRun:false,pressure:true});expect(after.removedFiles).toBe(1);expect(existsSync(busy)).toBe(false);expect(existsSync(young)).toBe(true);
  for(const key of["scan","would","removed","held","summaryPlan","summaryApply"] as const)expect(temporariesTextV1(key,"de",{lane:"a"})).not.toBe(temporariesTextV1(key,"en",{lane:"a"}));
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the collection stops as soon as the need is met, honours cancellation and reports progress",async()=>{
 const base=mkdtempSync(join(realpathSync(tmpdir()),"temporaries-")),root=join(base,"u");
 try{
  const files=[1,2,3].map(index=>scratch(root,"a",`f${index}.o`,(30+index)*hour));
  let removed=0;const first=await collectTemporariesV1(root,{dryRun:false,pressure:true,satisfied:()=>removed>=1,remove:async path=>{removed++;rmSync(path,{force:true});}});
  expect(first.removedFiles).toBe(1);expect(files.filter(existsSync).length).toBe(2);
  const controller=new AbortController();controller.abort();
  await expect(collectTemporariesV1(root,{dryRun:false,pressure:true,signal:controller.signal})).rejects.toThrow();expect(files.filter(existsSync).length).toBe(2);
  const calls:string[]=[];await collectTemporariesV1(root,{dryRun:true,pressure:true,progress:(_done,_total,phase)=>{calls.push(phase);}});expect(calls).toContain("remove");
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a file a compiler writes between measuring and removing stays",async()=>{
 const base=mkdtempSync(join(realpathSync(tmpdir()),"temporaries-")),root=join(base,"u");
 try{
  const file=scratch(root,"a","late.o",30*hour);
  const result=await collectTemporariesV1(root,{dryRun:false,pressure:true,compilerActive:()=>{const now=new Date();utimesSync(file,now,now);return false;}});
  expect(result.removedFiles).toBe(0);expect(existsSync(file)).toBe(true);expect(policy.minimumAgeMilliseconds).toBeGreaterThan(0);
 }finally{rmSync(base,{recursive:true,force:true});}
});
