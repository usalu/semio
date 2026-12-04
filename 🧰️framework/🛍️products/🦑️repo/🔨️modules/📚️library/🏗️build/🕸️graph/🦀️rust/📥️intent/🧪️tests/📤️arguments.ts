import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import {selectedRustCompilationsV1} from "../../🟦️.ts";
import type {BuildProjectV1} from "../../../📋️model/🟦️.ts";
import fixture from "./📤️arguments.json" with {type:"json"};

test("selected Rust compiler arguments follow task edges and effective configurations",()=>{
 const db=new Database(":memory:"),projects:Record<string,BuildProjectV1>={};
 try{
  db.exec("create table owners(task text primary key, cargo text, defaults text, enabled integer); create table edges(parent text, child text, forward integer)");
  for(const[id,row]of Object.entries(fixture.targets)){
   const[project,target]=id.split(":")!,cargo="cargo"in row?row.cargo:undefined,defaults="defaults"in row?row.defaults:[],enabled=!("forwardAllArgs"in row)||row.forwardAllArgs!==false,dependencies="dependencies"in row?row.dependencies:[];
   db.run("insert into owners values(?,?,?,?)",[id,cargo??null,JSON.stringify(defaults),Number(enabled)]);
   for(const dep of dependencies)db.run("insert into edges values(?,?,?)",[id,dep.task,Number(dep.forward)]);
   projects[project!]={name:project!,root:project!,targets:{[target!]:{
    execution:cargo?{kind:"command",command:"repo ./📜️script.ts build",forwardAllArgs:enabled}:{kind:"noop"},
    dependsOn:dependencies.map(dep=>dep.forward?{target:dep.task,params:"forward"}:dep.task),
    ...(cargo?{configurations:{release:{execution:{args:defaults}}},defaultConfiguration:"release",
     metadata:{semio:{rustBuildIntent:{version:1,manifest:cargo+"/Cargo.toml",package:cargo,scope:"library"}}}}:{})
   }}};
  }
  const graph={version:1 as const,projects,dependencies:[]},workspace=process.cwd();
  for(const row of fixture.cases){
   const roots=row.tasks.map(id=>id.replace(/:release$/u,"")),excludeDependencies="excludeDependencies"in row&&row.excludeDependencies===true;
   const facts=db.query(`with recursive walk(task, forwarded) as (
     select value,1 from json_each(?1)
     union select child,walk.forwarded and edges.forward from walk join edges on edges.parent=walk.task where not ?2
    ) select owners.cargo, owners.defaults, owners.enabled, max(walk.forwarded) forwarded
    from walk join owners using(task) where owners.cargo is not null group by owners.cargo`).all(JSON.stringify(roots),Number(excludeDependencies)) as {cargo:string;defaults:string;enabled:number;forwarded:number}[];
   const oracle=Object.fromEntries(facts.map(fact=>[fact.cargo,fact.enabled?[...JSON.parse(fact.defaults),...(fact.forwarded?fixture.caller:[])]:[]]));
   expect(oracle).toEqual(row.expected);
   const actual=selectedRustCompilationsV1(workspace,graph,{tasks:row.tasks,args:fixture.caller,excludeDependencies},"release");
   for(const compilation of actual){
    expect(compilation.configuration).toBe("release");
    expect(compilation.arguments.slice(0,7)).toEqual(["build","--locked","--manifest-path",resolve(workspace,compilation.project,"Cargo.toml"),"-p",compilation.project,"--lib"]);
   }
   expect(Object.fromEntries(actual.map(compilation=>[compilation.project,compilation.arguments.slice(7)]))).toEqual(oracle);
  }
 }finally{db.close();}
});

test("developer client CLI flags stay on the tracked client through its noop build target",async()=>{
 const {readFileSync}=await import("node:fs"),{neutralBuildTargetV1,readBuildGraphV1}=await import("../../../🟦️.ts"),{selectBuildTasksV1}=await import("../../../../🧭️selection/🟦️.ts"),{planBuildTasksV1}=await import("../../../../🧮️task-model/🟦️.ts"),{withScriptProcessEnvelope,createScriptProcessEnvelope}=await import("@semio-tech/process/routing");
 const product="🧰️framework/🛍️products/🦑️repo/🔨️modules",paths=[
  ["💻️client/⌨️cli/📦️packages/🟦️typescript",["dev","build"]],
  ["⌨️cli/📦️packages/🦀️rust",["build-cli"]],
 ] as const;
 const projects=Object.fromEntries(paths.map(([path,names])=>{
  const root=product+"/"+path,raw=JSON.parse(readFileSync(root+"/📋️project.json","utf8"));
  return [raw.name,{name:raw.name,root,targets:Object.fromEntries(names.map(name=>[name,neutralBuildTargetV1(raw.targets[name],raw.name+":"+name)]))}];
 }));
 const graph=readBuildGraphV1({version:1,projects,dependencies:[]}),workspace=process.cwd();
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"client-arguments-fixture",maximumElapsedMilliseconds:10000},{},Date.now()),async original=>{
  const client=["--version"];
  const selection=await selectBuildTasksV1(workspace,graph,["run","@semio-tech/repo-client:dev","--",...client],original);
  const plan=planBuildTasksV1(graph,{...selection,authority:"prototype"});
  expect(plan.tasks[plan.selected[0]!]!.args).toEqual(client);
  const rows=selectedRustCompilationsV1(workspace,graph,selection,"prototype");
  expect(rows.map(row=>[row.project,row.target])).toEqual([["@semio-tech/repo-cli-rs","build-cli"]]);
  expect(rows[0]!.arguments.slice(4)).toEqual(["-p","semio-framework-repo-cli","--bin","repo"]);
  expect(()=>selectedRustCompilationsV1(workspace,graph,selection,"prototype",()=>{throw Error("Original settled");})).toThrow("Original settled");
 });
});
