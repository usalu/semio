/** 🧷️ Contract: an Nx process that exited while a descendant it started holds its output open ends the run after the grace, with the real exit status and a bilingual line; one whose pipes close in time is not touched.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {closeLingeringNxPipesV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";

const runtime=process.execPath;
const lingering=`const {spawn}=require("node:child_process");const child=spawn(process.execPath,["-e","setTimeout(()=>{},6000)"],{stdio:["ignore","inherit","inherit"],detached:true});console.log("grandchild "+child.pid);process.exit(7);`;

const finish=(child:ReturnType<typeof spawn>):Promise<{code:number|null;milliseconds:number;output:string}>=>new Promise((accept,reject)=>{
 const started=Date.now();let output="";child.stdout!.on("data",chunk=>{output+=String(chunk);});
 child.once("error",reject);child.once("close",code=>accept({code,milliseconds:Date.now()-started,output}));
});

test("a descendant that holds the pipe open no longer holds the run: close arrives after the grace with the exit status of the process",async()=>{
 const lines:string[]=[],child=spawn(runtime,["-e",lingering],{stdio:["ignore","pipe","pipe"],windowsHide:true});
 closeLingeringNxPipesV1(child,{graceMilliseconds:300,write:line=>lines.push(line)});
 const done=await finish(child),grandchild=Number(/grandchild (\d+)/u.exec(done.output)?.[1]);
 try{
  expect(done.code).toBe(7);
  expect(done.milliseconds,"well before the grandchild ends").toBeLessThan(4000);
  expect(done.milliseconds).toBeGreaterThanOrEqual(250);
  expect(lines).toHaveLength(1);
  expect(lines[0]).toContain("Nx process ended 0s ago");
  expect(lines[0]).toContain("vor 0 s beendet");
 }finally{try{process.kill(grandchild);}catch{}}
},15000);

test("a process whose pipes close with it is not touched and says nothing",async()=>{
 const lines:string[]=[],child=spawn(runtime,["-e","console.log('hello');process.exit(3)"],{stdio:["ignore","pipe","pipe"],windowsHide:true});
 closeLingeringNxPipesV1(child,{graceMilliseconds:100,write:line=>lines.push(line)});
 const done=await finish(child);
 await new Promise(accept=>setTimeout(accept,250));
 expect(done.code).toBe(3);expect(done.output).toContain("hello");expect(lines).toEqual([]);
});

test("the shipped grace is bounded and both texts carry the placeholder",()=>{
 expect(schema.definitions.Policy.const.graceMilliseconds).toBeGreaterThanOrEqual(1000);
 expect(schema.definitions.Policy.const.graceMilliseconds).toBeLessThanOrEqual(60000);
 for(const text of Object.values(schema.definitions.Messages.const))expect(text).toContain("{seconds}");
});
