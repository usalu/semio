import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,writeFileSync,readFileSync,symlinkSync,mkdtempSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {spawn} from "node:child_process";
import {createReceiver} from "./nx-lifecycle-receiver.cjs";

test("bounded receiver reports overflow, malformed input, and missing terminal",()=>{
 const event='{"invocation":"a","kind":"start","task":"x"}\n';
 for(const [chunks,terminal] of [[[event,event],true],[['not-json\n'],true],[[event],true]] as const){
  const receiver=createReceiver("a",1,1024);for(const chunk of chunks)receiver.push(chunk);if(terminal)receiver.finish();expect(receiver.result().loss).toBe(true);
 }
 const clean=createReceiver("a",2,1024);clean.push(event+'{"invocation":"a","kind":"complete","loss":false}\n');clean.finish();expect(clean.result().loss).toBe(false);
});
test("Bun-launched pinned Nx sends lifecycle events to its parent before its process closes",async()=>{
 const ticket=import.meta.dir,packageDir=resolve(ticket,"🗑️generated/nx/node_modules"),nx=join(packageDir,"nx"),root=mkdtempSync(join(ticket,"🗑️generated/nx-ipc-")),marker=join(root,"marker");
 const db=new Database(":memory:");
 try{
  expect(JSON.parse(readFileSync(join(nx,"package.json"),"utf8")).version).toBe("23.2.0");
  symlinkSync(packageDir,join(root,"node_modules"),"junction");writeFileSync(join(root,"package.json"),'{"name":"nx-ipc","private":true}');writeFileSync(join(root,"nx.json"),'{"analytics":false}');writeFileSync(marker,"");
  const body=join(root,"task.cjs");writeFileSync(body,'const fs=require("node:fs");fs.appendFileSync(process.env.TASK_MARKERS,process.argv[2]+"\\n");');
  for(const name of ["core","util","app"]){
   mkdirSync(join(root,name));const dep=name==="core"?undefined:name==="util"?"core":"util";
   writeFileSync(join(root,name,"project.json"),JSON.stringify({name,projectType:"library",root:name,targets:{build:{executor:"nx:run-commands",cache:true,inputs:[],outputs:[],options:{command:'node "'+body+'" '+name+":build"},...(dep?{dependsOn:[{target:"build",projects:[dep]}]}:{})}}}));
  }
  const env={...process.env,NX_DAEMON:"false",NX_NO_CLOUD:"true",NX_TUI:"false",NX_ISOLATE_PLUGINS:"false",NX_CACHE_DIRECTORY:join(root,"cache"),NX_WORKSPACE_DATA_DIRECTORY:join(root,"data"),TASK_MARKERS:marker,LIFECYCLE_MODULE:join(nx,"dist/src/tasks-runner/life-cycle.js"),LIFECYCLE_INVOCATION:"probe-one"};
  delete env.NX_SELF_HOSTED_REMOTE_CACHE_SERVER;delete env.NX_SELF_HOSTED_REMOTE_CACHE_ACCESS_TOKEN;
  const child=spawn(process.execPath,["--preload",join(ticket,"nx-lifecycle-pipe-preload.cjs"),join(nx,"dist/bin/nx.js"),"run","app:build","--outputStyle=static","--parallel=1"],{cwd:root,env,stdio:["ignore","pipe","pipe","pipe"]});
  let output="";child.stdout!.on("data",chunk=>output+=chunk);child.stderr!.on("data",chunk=>output+=chunk);
  const receiver=createReceiver("probe-one",16,4096);let beforeExit=0;
  child.stdio[3]!.on("data",chunk=>{receiver.push(chunk.toString("utf8"));beforeExit++;});
  const result=await new Promise<number|null>((accept,reject)=>{const timer=setTimeout(()=>{child.kill();reject(Error("Nx timeout"));},60000);child.once("error",reject);child.once("close",code=>{clearTimeout(timer);accept(code);});});
  receiver.finish();expect(result,output).toBe(0);expect(beforeExit).toBeGreaterThan(0);expect(receiver.result().loss).toBe(false);
  db.exec("create table event(kind text,task text,status text);create table marker(task text);");
  for(const event of receiver.result().events)db.query("insert into event values (?,?,?)").run(event.kind,event.task,event.status??null);
  for(const task of readFileSync(marker,"utf8").trim().split("\n"))db.query("insert into marker values (?)").run(task);
  expect(db.query("select m.task from marker m left join event s on s.task=m.task and s.kind='start' left join event e on e.task=m.task and e.kind='end' and e.status='success' group by m.task having count(distinct s.rowid)=1 and count(distinct e.rowid)=1 order by m.task").all()).toEqual(["app:build","core:build","util:build"].map(task=>({task})));
  expect(receiver.result().events.length).toBe(6);
  writeFileSync(marker,"");
  const disconnected=spawn(process.execPath,["--preload",join(ticket,"nx-lifecycle-pipe-preload.cjs"),join(nx,"dist/bin/nx.js"),"run","app:build","--skip-nx-cache","--outputStyle=static","--parallel=1"],{cwd:root,env,stdio:["ignore","pipe","pipe","pipe"]});
  let disconnectedOutput="";disconnected.stdout!.on("data",chunk=>disconnectedOutput+=chunk);disconnected.stderr!.on("data",chunk=>disconnectedOutput+=chunk);const absent=createReceiver("probe-one",16,4096);disconnected.stdio[3]!.on("data",chunk=>absent.push(chunk.toString("utf8")));disconnected.stdio[3]!.destroy();
  const disconnectedResult=await new Promise<number|null>((accept,reject)=>{const timer=setTimeout(()=>{disconnected.kill();reject(Error("Nx timeout"));},60000);disconnected.once("error",reject);disconnected.once("close",code=>{clearTimeout(timer);accept(code);});});
  expect(disconnectedResult,disconnectedOutput).toBe(0);
  expect(readFileSync(marker,"utf8").trim().split("\n").sort()).toEqual(["app:build","core:build","util:build"]);
  absent.finish();expect(absent.result().loss).toBe(true);
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
},90000);
