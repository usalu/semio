import assert from "node:assert/strict";
import {createTwoFilesPatch} from "diff";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import {resolve,dirname,join} from "node:path";
import {pathToFileURL} from "node:url";
import {mkdtemp,mkdir,writeFile,rm} from "node:fs/promises";
const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🟦️.ts";
const sha=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");
const original=await Bun.file(path).text();
assert.equal(sha(original),"431cab24e87bcebfa969fe6a41f668159f4f326b93300b8b913c87d5f244497f");
const replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"changed anchor "+a);return s.replace(a,b)};
let candidate=replace(original,
"export type SemioPortsV1=Readonly<{workspace:string;store:SemioStoreV1;remote?:SemioRemoteV1;",
"export type SemioPortsV1=Readonly<({store:SemioStoreV1;observeOutputs?:never}|{store?:never;observeOutputs:(workspace:string,task:string,key:string,patterns:readonly string[],signal?:AbortSignal)=>Promise<{entry:SemioEntryV1;missing:string[]}>})&{workspace:string;remote?:SemioRemoteV1;");
candidate=replace(candidate,
" const ids=Object.keys(plan.tasks).sort(order),total=ids.length,prerequisites=new Set(ids.flatMap(id=>plan.tasks[id]!.dependencies));",
` const ids=Object.keys(plan.tasks).sort(order),total=ids.length,prerequisites=new Set(ids.flatMap(id=>plan.tasks[id]!.dependencies));
 if(!ports.store){
  if(typeof ports.observeOutputs!=="function"||ids.length===0||plan.selected.length===0||plan.selected.some(id=>!Object.hasOwn(plan.tasks,id))||ids.some(id=>{const task=plan.tasks[id]!;return task.id!==id||task.definition.cache!==false||task.definition.continuous===true||buildCacheDecisionV1(task,false).cache||task.dependencies.some(dependency=>!Object.hasOwn(plan.tasks,dependency));}))throw Error("A complete explicitly non-cacheable plan is required");
 }
 const cacheStore=():SemioStoreV1=>{if(!ports.store)throw Error("A cache store is required");return ports.store;};`);
candidate=replace(candidate,
"   signal.throwIfAborted();\n   await emit({kind:\"start\",task:task.id});",
"   signal.throwIfAborted();\n   if(!ports.store&&(task.definition.cache!==false||task.definition.continuous===true||buildCacheDecisionV1(task,false).cache))throw Error(\"A complete explicitly non-cacheable plan is required\");\n   await emit({kind:\"start\",task:task.id});");
candidate=candidate.replaceAll("ports.store.","cacheStore().");
candidate=replace(candidate,
"    const captured=await cacheStore().capture(ports.workspace,task.id,key??\"0\".repeat(64),outputs,key!==undefined,held);",
"    const captured=ports.store?await ports.store.capture(ports.workspace,task.id,key??\"0\".repeat(64),outputs,key!==undefined,held):await ports.observeOutputs(ports.workspace,task.id,key??\"0\".repeat(64),outputs,held);");
await Bun.write(new URL("./🗑️generated/noncache-scheduler.patch",import.meta.url),createTwoFilesPatch(path,path,original,candidate,"baseline","candidate"));
const abs=resolve(path),linked=candidate.replace(/from\s+(["'])(\.{1,2}\/[^"']+)\1/g,(_all,quote,specifier)=>"from "+quote+pathToFileURL(resolve(dirname(abs),specifier)).href+quote);
const compiled=new Bun.Transpiler({loader:"ts"}).transformSync(linked);
const staged=await import("data:text/javascript;base64,"+Buffer.from(compiled).toString("base64"));
const baseline=await import(pathToFileURL(abs).href);
const storePath=resolve(dirname(abs),"../🗄️store/🟦️.ts");
const storeModule=await import(pathToFileURL(storePath).href);
const observerStage=await import("./noncache-observer-stage.ts");
const observerLinked=observerStage.candidate.replace(/from\s+(["'])(\.{1,2}\/[^"']+)\1/g,(_all,quote,specifier)=>"from "+quote+pathToFileURL(resolve(dirname(storePath),specifier)).href+quote);
const observerCompiled=new Bun.Transpiler({loader:"ts"}).transformSync(observerLinked);
const observedModule=await import("data:text/javascript;base64,"+Buffer.from(observerCompiled).toString("base64"));
const graph={projects:{},externalNodes:{}};
const task=(id:string,deps:string[],cache:boolean)=>({id,project:id[0],target:"build",root:id[0],args:[],dependencies:deps,definition:{cache,execution:{kind:"command",command:id},outputs:["{projectRoot}/result.txt"]}});
const plan={selected:["b:build"],tasks:{"a:build":task("a:build",[],false),"b:build":task("b:build",["a:build"],false)}};
const schema={type:"object",required:["selected","tasks"],properties:{selected:{type:"array",minItems:1},tasks:{type:"object",required:["a:build","b:build"]}}};
assert(new Ajv2020().compile(schema)(plan));
const dir=await mkdtemp(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/sch-"));
try {
 let executions:string[]=[];
 const portsBase={workspace:dir,inventory:async()=>[],execute:async(t:any)=>{executions.push(t.id);await mkdir(join(dir,t.root),{recursive:true});await writeFile(join(dir,t.root,"result.txt"),t.id);return {exitCode:0}},environment:{},now:()=>1,write:()=>{}};
 const baselineStore=new storeModule.SemioStoreV1(join(dir,"store"));
 const events1:any[]=[],events2:any[]=[];
 const hooks=(events:any[])=>({signal:new AbortController().signal,onEvent:(event:any)=>events.push(event)});
 const a=await baseline.runPlannedSemioTasksV1(graph,{},plan,{...portsBase,store:baselineStore},hooks(events1));
 executions=[];let observes=0;
 const observer=async(...args:any[])=>{observes++;return observedModule.observeSemioOutputsV1(args[0],args[1],args[2],args[3],args[4])};
 const b=await staged.runPlannedSemioTasksV1(graph,{},plan,{...portsBase,observeOutputs:observer},hooks(events2));
 assert.deepEqual(b,a);assert.deepEqual(events2,events1);assert.deepEqual(executions,["a:build","b:build"]);assert.equal(observes,2);
 const db=new Database(":memory:");db.exec("CREATE TABLE task(id TEXT, executed INT, ord INT)");
 for(const [ord,id] of executions.entries())db.run("INSERT INTO task VALUES (?,1,?)",[id,ord]);
 assert.deepEqual(db.query("SELECT id FROM task WHERE executed=1 ORDER BY ord").all().map((r:any)=>r.id),["a:build","b:build"]);
 for(const altered of [
  {...plan,tasks:{...plan.tasks,"b:build":task("b:build",["a:build"],true)}},
  {...plan,tasks:{...plan.tasks,"b:build":{...plan.tasks["b:build"],dependencies:["missing"]}}},
  {...plan,tasks:{...plan.tasks,"b:build":{...plan.tasks["b:build"],definition:{...plan.tasks["b:build"].definition,continuous:true}}}}
 ]){
  executions=[];await assert.rejects(()=>staged.runPlannedSemioTasksV1(graph,{},altered,{...portsBase,observeOutputs:observer},hooks([])),/non-cacheable plan/);assert.deepEqual(executions,[]);
 }
 const mutating={selected:["b:build"],tasks:{"a:build":task("a:build",[],false),"b:build":task("b:build",["a:build"],false)}};
 executions=[];
 const alteredPorts={...portsBase,observeOutputs:observer,execute:async(t:any)=>{executions.push(t.id);if(t.id==="a:build")mutating.tasks["b:build"].definition.cache=true;return {exitCode:0}}};
 const changed=await staged.runPlannedSemioTasksV1(graph,{},mutating,alteredPorts,hooks([]));
 assert.deepEqual(executions,["a:build"]);assert.notEqual(changed.exitCode,0);
 console.log(JSON.stringify({base:sha(original),candidate:sha(candidate),status:"passed",tests:"actual scheduler baseline equivalence, events, full plan fail-closed; SQLite and AJV",caveat:"candidate observer and scheduler composed in memory; no startup, native typecheck or managed invocation"}));
}finally{await rm(dir,{recursive:true,force:true})}
