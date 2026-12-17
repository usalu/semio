/** 🪣️ Contract: the runtime cache budget and eviction decisions equal the language-agnostic fixture and the independent Python oracle; writing evicts the oldest entries first, never an entry in use, and removes empty directories of dead generations.
 * @see ../../🏛️service/🌐️host/🧹️retention/🪣️runtime/🟨️.mjs */
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {HERE} from "../🟦️.ts";
import {failureRefusalV1} from "../../🏛️service/🧯️failure/🟨️.mjs";
import {volumeMountOfV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🆓️free-space/💽️disk-full/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {RUNTIME_CACHE_POLICY_V1,enforceRuntimeCacheV1,runtimeBudgetBytesV1,runtimeEvictionV1} from "../../🏛️service/🌐️host/🧹️retention/🪣️runtime/🟨️.mjs";
import {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";

const fixture=JSON.parse(readFileSync(join(HERE,"🧫️fixtures/🪣️runtime-cache-eviction.json"),"utf8"));
const directories:string[]=[];
afterAll(()=>{for(const path of directories)rmSync(path,{recursive:true,force:true});});

test("budgets and evictions equal the fixture and the independent Python oracle",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const python=JSON.parse(run.stdout) as {budgets:number[];cases:string[][]};
 fixture.budgets.forEach((row:{name:string;input:never;budget:number},at:number)=>{expect(runtimeBudgetBytesV1(row.input),row.name).toBe(row.budget);expect(python.budgets[at],row.name).toBe(row.budget);});
 fixture.cases.forEach((row:{name:string;input:never;evict:string[]},at:number)=>{expect(runtimeEvictionV1(row.input),row.name).toEqual(row.evict);expect(python.cases[at],row.name).toEqual(row.evict);});
});

test("the declared policy is the schema's and bounds the cache to a quarter of the volume",()=>{
 expect(RUNTIME_CACHE_POLICY_V1).toEqual(HOST_POLICY_V1.runtimeCache);
 expect(RUNTIME_CACHE_POLICY_V1.maximumBasisPoints).toBeLessThanOrEqual(2500);
});

test("a write evicts the oldest entries within the budget, spares the entry in use and removes an empty dead generation",()=>{
 const root=mkdtempSync(join(tmpdir(),"runtime-cache-"));directories.push(root);
 const plans=join(root,"plans-aaaa"),dead=join(root,"plans-dead0"),seals=join(root,"seals-bbbb");
 for(const directory of[plans,dead,seals])mkdirSync(directory);
 const at=(path:string,hoursAgo:number)=>{const date=new Date(Date.now()-hoursAgo*3600000);utimesSync(path,date,date);};
 const put=(directory:string,name:string,hoursAgo:number)=>{writeFileSync(join(directory,name),"x".repeat(100));at(join(directory,name),hoursAgo);};
 put(plans,"old.json",5);put(plans,"mid.json",3);put(plans,"keep.json",9);put(seals,"seal.json",4);put(plans,"new.json",0);at(dead,5);
 const policy={...RUNTIME_CACHE_POLICY_V1,keepNewestPerDirectory:8};
 const evicted=enforceRuntimeCacheV1({runtimeDirectory:root,current:"plans-aaaa",keep:"keep.json",incomingBytes:100,policy,free:()=>({availableBytes:10000,totalBytes:1000})as never});
 expect(evicted).toEqual(["plans-aaaa/old.json","seals-bbbb/seal.json","plans-aaaa/mid.json"]);
 expect(readdirSync(plans).includes("keep.json")).toBe(true);
 expect(readdirSync(plans).includes("new.json")).toBe(true);
 expect(existsSync(dead)).toBe(false);
});

const own=process.platform==="linux"&&existsSync("/dev/shm")&&volumeMountOfV1("/dev/shm")!==volumeMountOfV1(process.cwd());
test.skipIf(!own)("an ENOSPC without a path names the runtime directory and its own volume in English and German, not the working directory's partition",()=>{
 const runtime=mkdtempSync(join("/dev/shm","runtime-full-"));directories.push(runtime);
 const error=Object.assign(new Error("ENOSPC: no space left on device, write"),{code:"ENOSPC"});
 const refusal=failureRefusalV1(error,{log:()=>undefined,logPath:"/log",root:process.cwd(),runtimeDirectory:runtime,fullImage:()=>undefined});
 const oracle=spawnSync(requireTestToolV1("python"),["-I","-c","import os,sys\np=os.path.realpath(sys.argv[1])\nd=os.stat(p).st_dev\nwhile os.stat(os.path.dirname(p)).st_dev==d and os.path.dirname(p)!=p: p=os.path.dirname(p)\nprint(p)",runtime],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(refusal).toMatchObject({code:"disk",key:"disk-full-runtime",fields:{directory:runtime,partition:oracle.stdout.trim()}});
 expect(refusal.fields.partition).not.toBe(volumeMountOfV1(process.cwd()));
 expect(refusal.fields.free).toMatch(/^[0-9.]+ (B|KiB|MiB|GiB|TiB)$/u);
 const messages=schema.definitions.Policy.const.messages as unknown as Record<string,Record<string,string>>;
 for(const language of["en","de"]){
  const text=Object.entries(refusal.fields).reduce((line,[key,value])=>line.replaceAll("{"+key+"}",String(value)),messages[language]!["disk-full-runtime"]!);
  expect(text).toContain(runtime);expect(text).toContain(refusal.fields.partition);expect(text).toContain(refusal.fields.free);expect(text).not.toContain("{");
 }
 expect(messages.en!["disk-full-runtime"]).not.toBe(messages.de!["disk-full-runtime"]);
});
