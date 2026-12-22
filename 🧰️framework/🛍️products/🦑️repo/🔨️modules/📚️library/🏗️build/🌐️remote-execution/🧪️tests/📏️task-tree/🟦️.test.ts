/** 📏️ Contract: the worker meter reads the footprint of the whole process tree of a task by the observer of the host capacity gate: a grandchild that left the process group and holds 200 MB (python: its heap is dirty anonymous memory; the allocation of a bun Buffer of the same size reads a footprint of 8 MB beside an RSS of 231 MB) is counted with its task, the current and peak values follow an independent Python bookkeeping, a task the observer cannot read has no value, and an observer that throws never stops the meter.
 * @see ../../👷️worker/📏️task-memory/🟦️.ts */
import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {createRemoteExecutionMeterV1,remoteExecutionTreeFootprintV1} from "../../👷️worker/📏️task-memory/🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url));
const wait=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));

test("the footprint of a task includes a detached grandchild that holds 200 MB (python: its heap is dirty anonymous memory; the allocation of a bun Buffer of the same size reads a footprint of 8 MB beside an RSS of 231 MB)",async()=>{
 if(process.platform==="win32")return;
 const holder="import os,sys,time\nb=os.urandom(200*1048576)\nprint('ready')\nsys.stdout.flush()\ntime.sleep(120)";
 const parent=`const {spawn}=require('node:child_process');const c=spawn('python3',['-c',${JSON.stringify(holder)}],{detached:true,stdio:['ignore','pipe','inherit']});c.stdout.on('data',()=>{console.log('ready');});setInterval(()=>{},1000);`;
 const root=spawn(process.execPath,["-e",parent],{stdio:["ignore","pipe","inherit"],detached:true});
 try{
  await new Promise<void>(done=>root.stdout!.once("data",()=>done()));
  await wait(300);
  const megabytes=await remoteExecutionTreeFootprintV1(root.pid!);
  expect(megabytes).not.toBeNull();
  expect(megabytes!).toBeGreaterThanOrEqual(180);
  expect(megabytes!).toBeLessThan(1200);
 }finally{try{process.kill(-root.pid!,"SIGKILL");}catch{}try{root.kill("SIGKILL");}catch{}}
});

test("the meter keeps the current and peak footprint per task as an independent Python bookkeeping does",async()=>{
 const cases=[
  {tasks:["a","b"],live:["a","b"],steps:[{a:100,b:null},{a:300,b:50},{a:200,b:null},{a:null,b:70}]},
  {tasks:["a"],live:["a"],steps:[{a:null},{a:null}]},
 ];
 const run=spawnSync("python3",["-I",join(here,"🐍️.py")],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const want=JSON.parse(run.stdout) as {usage:Record<string,number>;peak:Record<string,number|null>}[];
 for(const [index,row] of cases.entries()){
  const calls={a:0,b:0};
  const meter=createRemoteExecutionMeterV1(async pid=>{const name=pid===1?"a":"b",at=calls[name]++,step=row.steps[at];return step===undefined?null:(step as Record<string,number|null>)[name]??null;},4);
  for(const task of row.tasks)meter.attach(task,task==="a"?1:2);
  for(let waited=0;(calls.a<row.steps.length||(row.tasks.includes("b")&&calls.b<row.steps.length))&&waited<2000;waited+=2)await wait(2);
  await wait(10);
  expect(Object.fromEntries(meter.usage().map(item=>[item.task,item.megabytes]))).toEqual(want[index]!.usage);
  expect(Object.fromEntries(row.tasks.map(task=>[task,meter.finish(task)??null]))).toEqual(Object.fromEntries(row.tasks.map(task=>[task,want[index]!.peak[task]??null])));
  meter.close();
 }
});

test("an observer that throws or answers null leaves the task without a value and the meter alive",async()=>{
 let mode:"throw"|"null"|"value"="throw";
 const meter=createRemoteExecutionMeterV1(async()=>{if(mode==="throw")throw Error("gone");return mode==="null"?null:42;},3600_000);
 meter.attach("a",1);await wait(10);expect(meter.usage()).toEqual([]);
 mode="null";meter.attach("a",1);await wait(10);expect(meter.usage()).toEqual([]);
 mode="value";meter.attach("a",1);await wait(10);expect(meter.usage()).toEqual([{task:"a",megabytes:42}]);
 expect(meter.finish("a")).toBe(42);expect(meter.finish("a")).toBeUndefined();meter.close();
});
