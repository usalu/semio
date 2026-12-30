/** 🧠️ Contract: the time a worker is behind since survives a restart, the same in TypeScript, in an independent Python model and in Ajv; a memory that cannot be read or written never stops the worker.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {IMPLEMENTATION_BEHIND_POLICY_V1,implementationBehindMemoryV1,implementationBehindOfV1,implementationBehindSinceV1,type ImplementationBehindMemoryV1} from "../🟦️.ts";
import {createImplementationFlightV1,implementationPromotionDueV1} from "../../🟦️.ts";

const here=join(import.meta.dir,".."),roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const temporary=():string=>{const root=mkdtempSync(join(tmpdir(),"behind-memory-"));roots.push(root);return root;};
const valid=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Behind"});

test("the vectors give the same answers in TypeScript and Python, and Ajv accepts every record that is read",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🧬️schema","🔣️.json"),join(here,"🧪️vectors.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as {since:number[];stored:(number|null)[]};
 vectors.since.forEach((row,index)=>{
  expect(implementationBehindSinceV1(row.remembered??undefined,vectors.nowMs),row.name).toBe(row.expected);
  expect(model.since[index],row.name).toBe(row.expected);
 });
 vectors.stored.forEach((row,index)=>{
  expect(implementationBehindOfV1(row.text)??null,row.name).toBe(row.expected);
  expect(model.stored[index],row.name).toBe(row.expected);
  if(row.expected!==null)expect(valid(JSON.parse(row.text)),row.name).toBe(true);
 });
});

test("the memory is one small file below the checkout's cache, replaced and removed, with no leftover",()=>{
 const root=temporary(),memory=implementationBehindMemoryV1(root),file=join(root,...IMPLEMENTATION_BEHIND_POLICY_V1.file.split("/"));
 expect(memory.read()).toBeUndefined();
 memory.write(5);memory.write(7);
 expect(memory.read()).toBe(7);
 expect(valid(JSON.parse(readFileSync(file,"utf8")))).toBe(true);
 expect(readdirSync(dirname(file))).toEqual(["behind.json"]);
 memory.write(undefined);memory.write(undefined);
 expect(existsSync(file)).toBe(false);
});

test("a memory that cannot be written or read is silent",()=>{
 const root=temporary();writeFileSync(join(root,".cache"),"a file where the folder belongs");
 const memory=implementationBehindMemoryV1(root);
 memory.write(5);memory.write(undefined);
 expect(memory.read()).toBeUndefined();
 const blocked=temporary();mkdirSync(join(blocked,...IMPLEMENTATION_BEHIND_POLICY_V1.file.split("/")),{recursive:true});
 implementationBehindMemoryV1(blocked).write(5);implementationBehindMemoryV1(blocked).write(undefined);
 expect(implementationBehindMemoryV1(blocked).read()).toBeUndefined();
});

const debounce={quietMilliseconds:1000,maximumMilliseconds:5000,offsetMilliseconds:0};
/** 🧪️ A worker started at `startMs` on the memory of its checkout, whose tree is not proven until `renew`. */
const worker=(memory:ImplementationBehindMemoryV1|undefined,startMs:number)=>{
 let now=startMs,exact=false,promotions=0;
 const port=createImplementationFlightV1({now:()=>now,debounce,inputs:()=>String(now),memory,prove:async()=>exact?{exact:true}:{exact:false,reason:"source",detail:"a.ts"},promote:async()=>{promotions++;return{ready:false,detail:"blocked"};}});
 return{port,promotions:()=>promotions,ask:(patient:boolean)=>port.promote("c",new AbortController().signal,false,patient),at:(ms:number)=>{now=ms;},renew:()=>{exact=true;}};
};

test("a restarted worker keeps the time it fell behind, is due at once through the maximum, and forgets it when the newest version runs",async()=>{
 const memory=implementationBehindMemoryV1(temporary());
 const first=worker(memory,1000);
 expect((await first.ask(true)).deferred).toBe(true);
 expect(memory.read()).toBe(1000);
 const second=worker(memory,26_000_000);
 expect(second.port.behind!()).toBeUndefined();
 expect((await second.ask(true)).deferred).toBeUndefined();
 expect(second.promotions()).toBe(1);
 expect(second.port.behind!()!.sinceMs).toBe(1000);
 expect(implementationPromotionDueV1({sinceMs:1000,changedMs:26_000_000},26_000_000,debounce)).toBe(true);
 second.renew();
 expect((await second.ask(true)).ready).toBe(true);
 expect(memory.read()).toBeUndefined();
 expect(second.port.behind!()).toBeUndefined();
});

test("a proven start forgets what an earlier process remembered",async()=>{
 const memory=implementationBehindMemoryV1(temporary());memory.write(5);
 const started=worker(memory,9000);started.renew();
 await started.ask(false);
 expect(memory.read()).toBeUndefined();
});

test("without the port the count starts with the process",async()=>{
 const started=worker(undefined,26_000_000);
 expect((await started.ask(true)).deferred).toBe(true);
 expect(started.port.behind!()!.sinceMs).toBe(26_000_000);
});
