import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,writeFileSync,readFileSync,symlinkSync,mkdtempSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {spawnSync} from "node:child_process";

test("pinned Nx emits genuine lifecycle callbacks for a cold dependency chain and a warm cache",()=>{
 const ticket=import.meta.dir,packageDir=resolve(ticket,"🗑️generated/nx/node_modules"),nx=join(packageDir,"nx"),version=JSON.parse(readFileSync(join(nx,"package.json"),"utf8")).version;
 expect(version).toBe("23.2.0");
 const root=mkdtempSync(join(ticket,"🗑️generated/nx-life-"));
 symlinkSync(packageDir,join(root,"node_modules"),"junction");
 writeFileSync(join(root,"package.json"),JSON.stringify({name:"nx-lifecycle-probe",private:true}));
 writeFileSync(join(root,"nx.json"),JSON.stringify({analytics:false}));
 const marker=join(root,"markers.jsonl"),events=join(root,"events.jsonl"),body=join(root,"task.cjs");
 writeFileSync(body,'const fs=require("node:fs");fs.appendFileSync(process.env.TASK_MARKERS,JSON.stringify({kind:"body",task:process.argv[2]})+"\\n");');
 for(const name of ["core","util","app"]){
  const dir=join(root,name);mkdirSync(dir);
  const dependency=name==="core"?undefined:name==="util"?"core":"util";
  writeFileSync(join(dir,"project.json"),JSON.stringify({name,projectType:"library",root:name,targets:{build:{executor:"nx:run-commands",cache:true,inputs:[],outputs:[],options:{command:'node "'+body+'" '+name+":build"},...(dependency?{dependsOn:[{target:"build",projects:[dependency]}]}:{})}}}));
 }
 const db=new Database(":memory:");
 db.exec("create table event(run integer, seq integer, kind text, task text, status text);create table marker(run integer,task text);");
 const run=(number:number)=>{
  writeFileSync(marker,"");writeFileSync(events,"");
  const env={...process.env,NX_DAEMON:"false",NX_NO_CLOUD:"true",NX_TUI:"false",NX_ISOLATE_PLUGINS:"false",NX_CACHE_DIRECTORY:join(root,"cache"),NX_WORKSPACE_DATA_DIRECTORY:join(root,"data"),TASK_MARKERS:marker,LIFECYCLE_LOG:events,LIFECYCLE_MODULE:join(nx,"dist/src/tasks-runner/life-cycle.js")};
  delete env.NX_SELF_HOSTED_REMOTE_CACHE_SERVER;delete env.NX_SELF_HOSTED_REMOTE_CACHE_ACCESS_TOKEN;
  const r=spawnSync("node",["--require",join(ticket,"nx-lifecycle-preload.cjs"),join(nx,"dist/bin/nx.js"),"run","app:build","--outputStyle=static","--parallel=1"],{cwd:root,env,encoding:"utf8",timeout:60000});
  expect(r.status,r.stderr+"\\n"+r.stdout).toBe(0);
  const rows=readFileSync(events,"utf8").trim().split("\n").filter(Boolean).map(line=>JSON.parse(line));
  for(const [i,row] of rows.entries())db.query("insert into event values (?,?,?,?,?)").run(number,i,row.kind,row.task,row.status??null);
  for(const line of readFileSync(marker,"utf8").trim().split("\n").filter(Boolean))db.query("insert into marker values (?,?)").run(number,JSON.parse(line).task);
 };
 try{
  run(1);run(2);
  const rows=db.query("select run,task,sum(kind=\'start\') starts,sum(kind=\'end\') ends,max(status) status from event group by run,task order by run,task").all();
  expect(rows).toEqual(["app:build","core:build","util:build"].flatMap(()=>[]).concat([1,2].flatMap(run=>["app:build","core:build","util:build"].map(task=>({run,task,starts:1,ends:1,status:run===1?"success":"local-cache-kept-existing"})))));
  expect(db.query("select task from marker where run=1 order by task").all()).toEqual(["app:build","core:build","util:build"].map(task=>({task})));
  expect(db.query("select count(*) n from marker where run=2").get()).toEqual({n:0});
  console.log(JSON.stringify({version,rows,coldMarkers:db.query("select task from marker where run=1 order by task").all()}));
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
},150000);
