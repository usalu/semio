/** 🚪️ Contract: the sealed front door enters the kernel the trampoline pinned for the command under one declared role and holds nothing of the command families itself (`door` of the kernel schema). The vectors are language-agnostic; a third-party validator checks the shape of the declaration.
 * @see ../../🚪️entry/🚀️kernel/🟦️.ts the door side, ../../../🚪️door/🎭️kernel/🟦️.ts the kernel side, ./🔣️.json the vectors */
import Ajv from "ajv";
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {partitionRootOfV1} from "../../🔀️partition/📌️retention/🟦️.ts";
import selection from "../../../⌨️command/🧭️selection/🧬️schema/🔣️.json" with {type:"json"};
import doorPolicy from "../../../🚪️door/🔣️.json" with {type:"json"};
import {doorKernelRoleArgumentsV1,doorKernelRoleV1} from "../../../🚪️door/🎭️kernel/🟦️.ts";
import {doorKernelEntryV1,runDoorKernelV1} from "../../🚪️entry/🚀️kernel/🟦️.ts";
import sealedPolicy from "../../🔣️.json" with {type:"json"};
import {repositoryCommandKernelV1,repositoryCommandPartitionPlanV1} from "../../../⌨️command/🧭️selection/🟦️.ts";
import {trampolineKernelEntriesV1} from "../../🚦️trampoline/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const root=join(import.meta.dir,"../".repeat(9));

test("the role arguments of a kernel are the command line behind the declared role, and nothing else",()=>{
 expect(doorKernelRoleV1).toBe(vectors.role);
 expect(selection.properties.door.const.role).toBe(vectors.role);
 for(const row of vectors.roleArguments)expect({args:row.args,command:doorKernelRoleArgumentsV1(row.args)??null}).toEqual({args:row.args,command:row.command});
});

test("the kernel the door enters is the one the trampoline named, else the declared default kernel that exists",()=>{
 const rule=selection.properties.door.const;
 for(const row of vectors.kernelEntries){
  const entry=doorKernelEntryV1(row.environment),named=row.entry;
  if(named!==undefined)expect(entry).toBe(named);
  else{
   expect(entry.endsWith("⌨️command/"+selection.properties.kernels.const[rule.defaultKernel as keyof typeof selection.properties.kernels.const])).toBe(true);
   expect(existsSync(join(root,entry))).toBe(true);
  }
 }
});

test("the declaration of the door role is closed against a third-party validator",()=>{
 const validate=new Ajv({strict:true}).compile({type:"object",additionalProperties:false,required:["role","kernelVariable","defaultKernel","hosts"],properties:{hosts:{type:"object",propertyNames:{enum:Object.keys(selection.properties.kernels.const)},additionalProperties:{enum:Object.keys(selection.properties.kernels.const)}},role:{type:"string",pattern:"^--semio-role=[a-z-]+$"},kernelVariable:{type:"string",pattern:"^SEMIO_[A-Z_]+$"},defaultKernel:{enum:Object.keys(selection.properties.kernels.const)}}});
 expect(validate(selection.properties.door.const),JSON.stringify(validate.errors)).toBe(true);
 expect(validate({...selection.properties.door.const,defaultKernel:"missing"})).toBe(false);
});

test("the live entry script a restart starts again is named as data and exists beside the policy",()=>{
 expect(existsSync(join(import.meta.dir,"../../../🚪️door/"+doorPolicy.script))).toBe(true);
 const role=readFileSync(join(import.meta.dir,"../../../🚪️door/🎭️kernel/🟦️.ts"),"utf8");
 expect(role).not.toContain("📜️script.ts");
});

test("every verb kernel but the pinned graph reader serves the door role through the one entry they share",()=>{
 const shared=readFileSync(join(import.meta.dir,"../../../⌨️command/📥️entry/🟦️.ts"),"utf8"),original=readFileSync(join(import.meta.dir,"../../../⌨️command/📥️entry/🪪️original/🟦️.ts"),"utf8");
 expect(shared).toContain("doorKernelRoleArgumentsV1(args)");
 expect(original).not.toContain("🚪️door/🎭️kernel");
 expect(Object.keys(selection.properties.door.const.hosts)).toEqual(vectors.hosts.map(row=>row.kernel));
});

test("a command whose kernel must not hold the door body is served through the host kernel its group holds as well",()=>{
 for(const row of vectors.hosts){
  const plan=repositoryCommandPartitionPlanV1(row.arguments,row.environment),host=selection.properties.door.const.hosts[row.kernel as keyof typeof selection.properties.door.const.hosts];
  expect<unknown>({arguments:row.arguments,kernel:repositoryCommandKernelV1(row.arguments,row.environment).kind,host:plan.hostEntry?.endsWith(selection.properties.kernels.const[host as keyof typeof selection.properties.kernels.const])}).toEqual({arguments:row.arguments,kernel:row.kernel,host:true});
  expect(trampolineKernelEntriesV1(row.arguments,row.environment).length).toBe(2);
 }
 expect(repositoryCommandPartitionPlanV1(["cache","status"],{}).hostEntry).toBeUndefined();
 expect(trampolineKernelEntriesV1(["cache","status"],{}).length).toBe(1);
});

test("a door without a pin and without a store refuses in both languages and starts nothing",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"door-kernel-"));
 try{await expect(runDoorKernelV1(directory,["capacity","status"],{PATH:process.env.PATH??""})).rejects.toThrow();}
 finally{rmSync(directory,{recursive:true,force:true});}
});

test("the promotion probe of a candidate door proves its kernel and never starts the probed command, which needs the invocation of an original parent process",async()=>{
 expect(sealedPolicy.check.selfCheckVariable).toBe(vectors.selfCheck.variable);
 expect(sealedPolicy.check.commands).toEqual(vectors.selfCheck.commands);
 const validate=new Ajv({strict:true}).compile({type:"object",required:["selfCheckVariable","commands"],properties:{selfCheckVariable:{type:"string",pattern:"^SEMIO_[A-Z_]+$"},commands:{type:"array",minItems:1,items:{type:"array",minItems:1,items:{type:"string"}}}}});
 expect(validate(sealedPolicy.check),JSON.stringify(validate.errors)).toBe(true);
 const promotion=readFileSync(join(import.meta.dir,"../../📤️promotion/🟦️.ts"),"utf8"),spawned=promotion.slice(promotion.indexOf("function runSelfCheckV1"),promotion.indexOf("function runCanaryV1"));
 expect(spawned).toContain("[policy.check.selfCheckVariable]:\"1\"");
 for(const row of vectors.selfCheck.answers){
  const directory=mkdtempSync(join(tmpdir(),"door-probe-")),environment:Record<string,string>={PATH:process.env.PATH??"",...row.environmentValue===null?{}:{[vectors.selfCheck.variable]:row.environmentValue}};
  try{
   const answer=runDoorKernelV1(directory,["leases","status"],environment);
   if(row.startsCommand===false)expect<unknown>(await answer).toBe(row.emptyStoreStatus);
   else await expect(answer).rejects.toThrow();
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});

test("the sealed kernel loads from its pinned partition and runs against the separate workspace",()=>{
 const launch=readFileSync(join(import.meta.dir,"../../🚪️entry/🚀️kernel/🟦️.ts"),"utf8");
 using sqlite=new Database(":memory:");
 const choose=sqlite.query<{root:string},[string,string|null]>("select coalesce(?2, ?1) root");
 for(const row of vectors.partitionRoots){
  const workspace=join(tmpdir(),row.workspace),environment=row.pinRoot===null?{}:{SEMIO_SEALED_PARTITION_ROOT:join(tmpdir(),row.pinRoot)};
  expect(choose.get(row.workspace,row.pinRoot)?.root).toBe(row.kernelRoot);
  expect(partitionRootOfV1(workspace,environment)).toBe(join(tmpdir(),row.kernelRoot));
 }
 expect(launch).toContain("kernelStore=sealedEntryOfV1(store,entry,policy)");
 expect(launch).toContain("root:workspace,environment:pinned");
});
