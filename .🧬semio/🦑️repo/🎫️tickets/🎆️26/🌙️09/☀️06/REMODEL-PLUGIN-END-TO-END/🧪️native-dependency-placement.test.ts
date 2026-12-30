import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import { loadProductFunctionsV1 } from "@semio-tech/process/testing/extracted-function";
import fixture from "./🧫️native-dependency-placement.json";

const library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const provision=resolve(library,"🎛️commands/🗂️registry/🥾️provision/🟦️.ts");

test("readiness launches only the compiler placement of the actual parent request",async()=>{
 const real=await import(provision);
 const placement=await import(resolve(library,"⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️placement/🟦️.ts"));
 const db=new Database(":memory:");
 try{
  const oracle=db.query<{child:string|null},[string,string]>("SELECT CASE WHEN ?1 = ?2 THEN ?2 END AS child");
  for(const vector of fixture){
   const actual={control:{signal:new AbortController().signal}};
   const calls:string[][]=[];
   const api=await loadProductFunctionsV1(provision,["dependencyGateV1"],{
    process,dependencyProvisionPortsV1:{},
    rootCommandRequirementV1:()=>"dependencies",buildOwnedInvocationV1:()=>true,
    advanceScriptInvocation:async()=>{},
    compilerPlacementFromArgumentsV1:placement.compilerPlacementFromArgumentsV1,
    issuedCompilerPlacementV1:async(workspace:string,invocation:unknown)=>{
     expect(workspace).toBe(process.cwd());expect(invocation).toBe(actual);return vector.parent;
    },
    ensureRootDependenciesV1:async(_root:unknown,_registry:unknown,_command:unknown,_signal:unknown,_environment:unknown,_ports:unknown,_locale:unknown,child="registered")=>{
     calls.push([...real.provisionCommandLineV1(process.cwd(),child)]);
    },
   });
   const expected=oracle.get(placement.compilerPlacementFromArgumentsV1(vector.sent),vector.parent)?.child;
   expect(expected).toBe(vector.child);
   const send=()=>api.dependencyGateV1(process.cwd(),{}, {}, {available:()=>false})({id:"dev"},vector.sent,actual);
   if(expected){
    await send();
    expect(calls.map(call=>call.slice(-2-(expected==="repository"?1:0)))).toEqual([
     ["dependencies","ensure",...(expected==="repository"?["--compiler-placement=repository"]:[])],
    ]);
   }else{
    await expect(send()).rejects.toThrow("Original Repo compiler placement required");
    expect(calls).toEqual([]);
   }
  }
 }finally{db.close()}
});


test("identical placements share one dependency flight and distinct placements issue separately",async()=>{
 const real=await import(provision);
 const {rootCommandRegistryV1}=await import(resolve(library,"🎛️commands/🗂️registry/🟦️.ts"));
 const {dirname,join}=await import("node:path");
 const {mkdir,mkdtemp,writeFile,rm}=await import("node:fs/promises");
 const workspace=await mkdtemp(join(import.meta.dir,"🗑️generated/dp-"));
 try{
  const path=join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json");
  await mkdir(dirname(path),{recursive:true});
  await Promise.all([
   writeFile(path,JSON.stringify({implementation:{entries:{build:{script:"door.ts",prefix:["repo"]}}}})),
   writeFile(join(workspace,"pyproject.toml"),""),
   writeFile(join(workspace,"uv.lock"),""),
  ]);
  const registry=rootCommandRegistryV1(),calls:string[][]=[];
  const ports={
   available:()=>false, write:()=>{}, now:()=>0,
   run:async(_tool:string,args:readonly string[])=>{calls.push(args.slice(2));},
   stamp:{key:()=>({source:"a".repeat(64),key:"b".repeat(64)}),sealed:()=>undefined,seal:()=>{}},
  };
  const ensure=(placement:"registered"|"repository")=>real.ensureRootDependenciesV1(
   workspace,registry,"dev",new AbortController().signal,{SEMIO_LANGUAGE:"en"},ports,undefined,placement,
  );
  await Promise.all([ensure("registered"),ensure("repository"),ensure("repository")]);
  expect(calls.map(row=>row.join(" ")).sort()).toEqual([
   "dependencies ensure","dependencies ensure --compiler-placement=repository",
  ]);
 }finally{await rm(workspace,{recursive:true,force:true})}
});


test("the browser site releases use a current sealed implementation and retain the same child kernel",async()=>{
 const { sealedCurrentCommandV1 }=await import(resolve(library,"🏗️build/🏛️sealed/🟦️.ts"));
 const { repositoryCommandPartitionPlanV1 }=await import(resolve(library,"🏗️build/⌨️command/🧭️selection/🟦️.ts"));
 const flag="--compiler-placement=repository";
 const release=["repo","dev","browser-site","remodel","release"];
 expect(sealedCurrentCommandV1(release)).toBe(true);
 expect(sealedCurrentCommandV1([...release,flag])).toBe(true);
 expect(sealedCurrentCommandV1(["repo","dev","browser-tools","surface"])).toBe(false);
 expect(repositoryCommandPartitionPlanV1(["dependencies","ensure",flag])).toEqual(repositoryCommandPartitionPlanV1(["dependencies","ensure"]));
});


test("an issued browser-site Original carries its explicit placement into the dependency launch",async()=>{
 const real=await import(provision);
 const {rootCommandRegistryV1}=await import(resolve(library,"🎛️commands/🗂️registry/🟦️.ts"));
 const {privateRepositoryWorkspaceV1}=await import(resolve(library,"🧪️testing/🧫️private-repository/🟦️.ts"));
 const {dirname,join}=await import("node:path"),{mkdir,writeFile}=await import("node:fs/promises");
 const repository=await privateRepositoryWorkspaceV1();
 const path=join(repository.root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json");
 await mkdir(dirname(path),{recursive:true});
 await writeFile(path,JSON.stringify({implementation:{entries:{build:{script:"door.ts",prefix:["repo"]}}}}));
 const registry=rootCommandRegistryV1(), command=registry.commands.find(row=>row.id==="dev");
 if(!command)throw Error("Development command required");
 const flags=["browser-site","remodel","release","--compiler-placement=repository"], calls:string[][]=[];
 const ports={
  available:()=>false,write:()=>{},now:()=>0,
  run:async(_tool:string,args:readonly string[])=>{calls.push(args.slice(2));},
 };
 const restore=process.env.SEMIO_BUILD_MODE;
 process.env.SEMIO_BUILD_MODE="release";
 try{
  await repository.invoke(async invocation=>{
   const gate=real.dependencyGateV1(repository.root,registry,{SEMIO_LANGUAGE:"en"},ports);
   await gate(command,flags,invocation);
  },{arguments:["dev",...flags]});
 }finally{
  if(restore===undefined)delete process.env.SEMIO_BUILD_MODE;
  else process.env.SEMIO_BUILD_MODE=restore;
 }
 expect(calls).toEqual([["dependencies","ensure","--compiler-placement=repository"]]);
},30000);
