/** 🌳️ Contract: the restart closure of the scheduler and the cache is the set of files their entry loads at run time. A thread that a role starts by path is one of its declared loads. The roles that are narrowed and the modules each role loads equal the vectors and a Python model of the schema; an imported module that contributes nothing to the bundle never changes the closure digest while a used one and one with a top-level effect do; the closure of the real scheduler holds no module of the idle compaction (it never runs it), the cache and the agent hold it, every edit of a module the real bundler keeps is a restart of the role, and the whole static closure is watched again when the bundler cannot build.
 * @see ../../🧬️schema/🔣️.json `runtime`
 * @see ../../🧮️closure/🌳️runtime/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {closureEntrySitesV1} from "../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts";
import {spawnSync} from "node:child_process";
import {mkdirSync,existsSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative,resolve} from "node:path";
import {createSidecarClosureWatchV1} from "../../🧮️closure/🟦️.ts";
import {sidecarRuntimeFilesV1,sidecarRuntimeKeepV1,sidecarRuntimeKeptV1} from "../../🧮️closure/🌳️runtime/🟦️.ts";
import {remoteExecutionSidecarEntriesV1,remoteExecutionSidecarRuntimeWatchV1,remoteExecutionSidecarWatchV1,sidecarRoleLoadsV1,sidecarRuntimeNarrowedV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const here=import.meta.dir,schemaFile=join(here,"..","..","🧬️schema","🔣️.json"),build=join(here,"..","..","..","..");
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const world=(files:Readonly<Record<string,string>>)=>{const root=realpathSync(mkdtempSync(join(tmpdir(),"sidecar-runtime-")));scratch.push(root);for(const [name,text] of Object.entries(files)){const path=join(root,name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);}return root;};
const oracle=():{role:string;narrowed?:boolean;loads?:string[];threads?:string[]}[]=>{const run=spawnSync("python3",["-I",join(here,"🐍️.py"),schemaFile,join(here,"🔣️.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};

test("the narrowed roles and the modules each role loads equal the vectors and the Python model of the schema",()=>{
 const expected=oracle();
 vectors.loads.forEach((row,index)=>{
  expect(expected[index],row.role).toEqual({role:row.role,narrowed:row.narrowed,loads:row.loads});
  expect(sidecarRuntimeNarrowedV1(row.role),row.role).toBe(row.narrowed);
  expect(sidecarRoleLoadsV1(row.role).map(path=>relative(build,path).replaceAll("\\","/")),row.role).toEqual(row.loads);
 });
});

for(const row of vectors.spawned)test(`every thread that the feature of ${row.entry} starts is declared to the ${row.role} role and watched by it`,async()=>{
 const slash=(path:string)=>relative(build,path).replaceAll("\\","/"),closure=(entry:string)=>[...createSidecarClosureWatchV1([entry],[],build).closure().files.keys()].map(String);
 const spawned=new Set<string>();
 for(const file of closure(join(build,row.entry))){
  if(!/\.[cm]?[jt]sx?$/.test(file)||!row.folders.some(folder=>slash(file).startsWith(`${folder}/`)))continue;
  for(const {specifier} of closureEntrySitesV1(file,readFileSync(file,"utf8")))if(specifier!==null&&existsSync(resolve(dirname(file),specifier)))spawned.add(resolve(dirname(file),specifier));
 }
 expect([...spawned].map(slash).sort()).toEqual(row.threads);
 const watched=new Set([...(await remoteExecutionSidecarRuntimeWatchV1(row.role as never)).closure().files.keys()].map(path=>slash(String(path))));
 expect([...spawned].flatMap(closure).map(slash).filter(path=>!watched.has(path))).toEqual([]);
 expect(oracle().slice(vectors.loads.length)).toContainEqual({role:row.role,threads:row.threads});
},120_000);

for(const item of vectors.worlds)test(`the bundler keeps what runs and the watch restarts for it only: ${item.name}`,async()=>{
 const root=world(item.files as Record<string,string>),main=join(root,"main.ts"),roleOther=join(root,"role-other.ts");
 const found=await sidecarRuntimeFilesV1({entries:[main],external:(importer,path,dynamic)=>dynamic&&path===roleOther,timeoutMilliseconds:60_000});
 expect("problem" in found,"problem" in found?found.problem:"").toBe(false);
 if("problem" in found)return;
 const names=[...found.files].filter(path=>path.startsWith(root)).map(path=>relative(root,path)).sort();
 expect(names).toEqual([...item.runs].sort());
 for(const name of item.idle)expect(names,name).not.toContain(name);
 const watch=createSidecarClosureWatchV1([main],[],root,undefined,{runtime:found.files}),whole=createSidecarClosureWatchV1([main],[],root);
 expect(watch.closure().files.size).toBeLessThan(whole.closure().files.size);
 for(const edit of item.edits){
  const path=join(root,edit.file),before=readFileSync(path,"utf8");
  writeFileSync(path,edit.text);
  expect(watch.changed(),`${edit.file} restarts the role: ${edit.restarts}`).toBe(edit.restarts);
  expect(watch.changes().includes(edit.file),edit.file).toBe(edit.restarts);
  writeFileSync(path,before);
  expect(watch.changed(),`${edit.file} reverted`).toBe(false);
 }
});

test("a bundler that cannot build gives a problem, and the kept record is used only while every file of it has its bytes",async()=>{
 const root=world({"main.ts":"export const run=(\n"}),main=join(root,"main.ts");
 const broken=await sidecarRuntimeFilesV1({entries:[main],external:()=>false,timeoutMilliseconds:60_000});
 expect("problem" in broken).toBe(true);
 writeFileSync(main,"import {a} from \"./a.ts\";\nexport const run=a;\n");writeFileSync(join(root,"a.ts"),"export const a=1;\n");
 const found=await sidecarRuntimeFilesV1({entries:[main],external:()=>false,timeoutMilliseconds:60_000});
 expect("files" in found).toBe(true);
 if(!("files" in found))return;
 const keep=join(root,"state","runtime.json");
 sidecarRuntimeKeepV1(keep,found.files);
 expect(sidecarRuntimeKeptV1(keep,[main])).toEqual(found.files);
 writeFileSync(join(root,"a.ts"),"export const a=2;\n");
 expect(sidecarRuntimeKeptV1(keep,[main]),"an edited file of the set is a new build").toBeUndefined();
 writeFileSync(join(root,"a.ts"),"export const a=1;\n");writeFileSync(keep,"{");
 expect(sidecarRuntimeKeptV1(keep,[main]),"a damaged record is no record").toBeUndefined();
 expect(sidecarRuntimeKeptV1(join(root,"none.json"),[main])).toBeUndefined();
});

test("the real scheduler does not hold the idle compaction it never runs, the cache and the agent do; the narrowed set is a subset of the files that the bundler keeps and holds the own code of the role",async()=>{
 const idle=(files:Iterable<string>):string[]=>[...files].filter(path=>path.replaceAll("\\","/").includes("/🧹️cache-gc/🛌️idle/⏲️loop/"));
 expect(idle(remoteExecutionSidecarWatchV1("scheduler").closure().files.keys())).toEqual([]);
 expect(idle(remoteExecutionSidecarWatchV1("cache").closure().files.keys()).length).toBeGreaterThan(0);
 expect(idle(remoteExecutionSidecarWatchV1("agent").closure().files.keys()).length).toBeGreaterThan(0);
 const said:string[]=[],narrow=await remoteExecutionSidecarRuntimeWatchV1("scheduler",{say:line=>said.push(line)}),whole=remoteExecutionSidecarWatchV1("scheduler");
 expect(said.some(line=>line.includes("scheduler: the restart closure holds the")),said.join("\n")).toBe(true);
 const files=[...narrow.closure().files.keys()].map(path=>path.replaceAll("\\","/"));
 expect(files.length).toBeLessThanOrEqual(whole.closure().files.size);
 expect(files.some(path=>path.includes("/🌐️remote-execution/🗓️scheduler/🟦️.ts"))).toBe(true);
 expect(files.some(path=>path.includes("/🛰️sidecar/🗓️scheduler/🟦️.ts"))).toBe(true);
 expect(idle(narrow.closure().files.keys())).toEqual([]);
 const {entries}=remoteExecutionSidecarEntriesV1("scheduler");
 const bundled=await sidecarRuntimeFilesV1({entries:[entries[0]!,entries[1]!],external:(importer,path,dynamic)=>importer===entries[0]&&dynamic&&path!==entries[1],timeoutMilliseconds:120_000});
 expect("files" in bundled).toBe(true);
 if("files" in bundled)for(const path of narrow.closure().files.keys())expect(bundled.files.has(path)||entries.includes(path),path).toBe(true);
},180_000);

test("a role that is not narrowed watches the whole static closure",async()=>{
 const said:string[]=[],agent=await remoteExecutionSidecarRuntimeWatchV1("agent",{say:line=>said.push(line)});
 expect(said).toEqual([]);
 expect([...agent.closure().files.keys()].sort()).toEqual([...remoteExecutionSidecarWatchV1("agent").closure().files.keys()].sort());
});
