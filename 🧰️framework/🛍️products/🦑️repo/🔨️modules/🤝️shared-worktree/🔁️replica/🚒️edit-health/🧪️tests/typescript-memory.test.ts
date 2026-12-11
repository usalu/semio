import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import {readFileSync} from "node:fs";
import fixture from "./typescript-memory.json" with {type:"json"};
import {createEditHealthCompilerObservationV1} from "../📡️compiler-memory/🟦️.ts";

test("health observes only the identity-bound compiler and releases it",async()=>{
 const schema={type:"object",required:["cases","unknown"],additionalProperties:false,properties:{cases:{type:"array",minItems:2,items:{type:"object",required:["id","start","megabytes"],additionalProperties:false,properties:{id:{type:"integer"},start:{type:"integer"},megabytes:{type:"integer"}}}},unknown:{type:"integer"}}};expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{db.exec("create table identities(pid integer primary key, start integer, memory integer)");for(const row of fixture.cases)db.query("insert into identities values(?,?,?)").run(row.id,row.start,row.megabytes);
 let current=fixture.cases[0]!,killed=0;const tracker=createEditHealthCompilerObservationV1({owner:99,identity:pid=>pid===current.id?{pid,startMs:current.start}:undefined,observe:async pid=>pid===current.id?current.megabytes:null});
 expect(await tracker.observe(99)).toBe(0);const release=tracker.register(current.id,()=>killed++);
 expect(await tracker.observe(99)).toBe((db.query("select memory from identities where pid=?").get(current.id) as {memory:number}).memory);expect(await tracker.observe(11)).toBeNull();
 expect(()=>tracker.register(12,()=>killed++)).toThrow();expect(killed).toBe(1);current={...current,start:999};expect(await tracker.observe(99)).toBeNull();release();expect(await tracker.observe(99)).toBe(0);expect(()=>tracker.register(fixture.unknown,()=>killed++)).toThrow();expect(killed).toBe(2);
 }finally{db.close();}
});

test("health refuses a grant smaller than the selected compiler floor",async()=>{
 const source=readFileSync(new URL("../🔌️adapters/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("adapter.ts",source,ts.ScriptTarget.ESNext,true),node=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="runEditHealthGrantV1");if(!node)throw Error("grant owner absent");
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const editHealthTypescriptBudgetV1=()=>({megabytes:4608,heapMegabytes:4096}),followAbort=()=>()=>{},policy={admissionMilliseconds:1000};
 const runEditHealthGrantV1=new Function("editHealthTypescriptBudgetV1","followAbort","policy","createEditHealthCompilerObservationV1",code+";return runEditHealthGrantV1;")(editHealthTypescriptBudgetV1,followAbort,policy,()=>({observe:async()=>0}));
 let ran=false,released=false,requested=0;
 const reserve=(input:{megabytes?:number})=>{requested=input.megabytes??0;return{granted:Promise.resolve({jobs:1,megabytes:requested-1}),release:()=>{released=true;},ended:async()=>{}};};
 await expect(runEditHealthGrantV1("edit-health typescript",async()=>{ran=true;},new AbortController().signal,reserve)).rejects.toThrow("below its compiler floor");
 expect(requested).toBe(editHealthTypescriptBudgetV1().megabytes);expect(ran).toBe(false);expect(released).toBe(true);
});

test("real owned child is observed and released without including the supervisor",async()=>{
 const {spawn}=await import("node:child_process"),child=spawn(process.execPath,["-e","setTimeout(()=>{},30000)"],{stdio:"ignore"});
 if(!child.pid)throw Error("child did not spawn");
 const tracker=createEditHealthCompilerObservationV1(),release=tracker.register(child.pid,()=>child.kill());
 try{expect(await tracker.observe(process.pid)).not.toBeNull();}finally{const closed=new Promise<void>(done=>child.once("close",()=>done()));child.kill();await closed;release();}
 expect(await tracker.observe(process.pid)).toBe(0);
},10000);

test("health learning records only unpressured completed compiler peaks",async()=>{
 const source=readFileSync(new URL("../🔌️adapters/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("adapter.ts",source,ts.ScriptTarget.ESNext,true),node=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="learnEditHealthTypescriptV1");if(!node)throw Error("learning owner absent");
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const policy={gates:{typecheck:{megabytes:2048}}},bindings={updateHostEstimateStoreV1:async()=>true,totalmem:()=>16*1024*1024*1024,learnableHostRunV1:(status:string,flags:{pressured:boolean})=>status==="ok"&&!flags.pressured,BUILD_HOST_CAPACITY_POLICY_V1:policy,hostCapacityDirectoryV1:()=>"/capacity",hostFloorMegabytesV1:()=>1024,recordHostOutcomeV1:(_p:unknown,store:unknown,_lineage:unknown,row:unknown)=>({store,row}),hostGateLineageV1:()=>["gate-typecheck"],hostLearnCeilingV1:()=>10000};
 const learn=new Function(...Object.keys(bindings),code+";return learnEditHealthTypescriptV1;")(...Object.values(bindings));let saved:unknown[]=[];const write=async(_d:unknown,_p:unknown,update:(value:unknown)=>unknown)=>{saved.push(update({}));return true;},row={status:"ok",jobs:1,peakMegabytes:5567,activeMilliseconds:1000,peakAtMilliseconds:900,endedAtMs:2000};
 await learn(row,write,3000,16000);await learn({...row,status:"cancelled"},write,3000,16000);await learn({...row,pressured:true},write,3000,16000);expect(saved).toHaveLength(1);expect(saved[0]).toMatchObject({row:{peakMegabytes:5567,defaultMegabytes:2048,keepPeak:true}});
});

test("both TypeScript compiler implementations expose their owned child to health",()=>{
 const regular=readFileSync(new URL("../../../../📚️library/🏗️build/🔬️typecheck/🟦️.ts",import.meta.url),"utf8"),native=readFileSync(new URL("../../../../📚️library/🏗️build/🔬️typecheck/⚙️compiler/🟦️.ts",import.meta.url),"utf8");
 expect(regular).toContain("request.onSpawn(child.pid");expect(regular).toContain("release?.()");expect(native).toContain("{onSpawn:request.onSpawn}");
});

test("health heap limit overrides an inherited larger heap without discarding other options",()=>{
 const source=readFileSync(new URL("../🔌️adapters/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("adapter.ts",source,ts.ScriptTarget.ESNext,true),node=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="editHealthCompilerEnvironmentV1");if(!node)throw Error("heap owner absent");
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,env=new Function(code+";return editHealthCompilerEnvironmentV1;")()({NODE_OPTIONS:"--trace-warnings --max-old-space-size=24000"},4096);
 expect(env.NODE_OPTIONS).toBe("--trace-warnings --max-old-space-size=4096");
});

test("health uses the larger of learned demand and declared heap plus headroom",()=>{
 const source=readFileSync(new URL("../🔌️adapters/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("adapter.ts",source,ts.ScriptTarget.ESNext,true),node=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="editHealthTypescriptBudgetV1");if(!node)throw Error("sizing owner absent");
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,policy={memory:{childStartMegabytes:512},gates:{typecheck:{megabytes:2048}}};
 const bindings={Date,totalmem:()=>16000*1048576,BUILD_HOST_CAPACITY_POLICY_V1:policy,hostFloorMegabytesV1:()=>1024,typecheckHeapMegabytesV1:()=>9830,typecheckPolicy:{compiler:{heap:{minimumMegabytes:4096}}},readHostEstimateStoreV1:()=>({}),hostCapacityDirectoryV1:()=>"/capacity",newHostCapacityIdV1:()=>"test",sizeGateRequestV1:(_p:unknown,store:{estimate:number})=>({fixedMegabytes:store.estimate})};
 const size=new Function(...Object.keys(bindings),code+";return editHealthTypescriptBudgetV1;")(...Object.values(bindings)),db=new Database(":memory:");try{for(const row of fixture.cases){const expected=db.query("select max(?1,?2+?3) value").get(row.megabytes,4096,512) as {value:number};const actual=size(0,{estimate:row.megabytes},16000);expect(actual.megabytes).toBe(expected.value);expect(actual.heapMegabytes).toBe(Math.max(4096,Math.min(9830,row.megabytes-512)));}}finally{db.close();}
});

test("health memory integration remains valid TypeScript syntax",()=>{
 for(const path of ["../🔌️adapters/🟦️.ts","../📡️compiler-memory/🟦️.ts","../../../../📚️library/🏗️build/🔬️typecheck/🟦️.ts","../../../../📚️library/🏗️build/🔬️typecheck/⚙️compiler/🟦️.ts"]){const source=readFileSync(new URL(path,import.meta.url),"utf8"),result=ts.transpileModule(source,{reportDiagnostics:true,compilerOptions:{target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext}});expect(result.diagnostics??[],path).toEqual([]);}
});

test("16 GiB cold health budget uses the declared minimum heap",async()=>{
 const source=readFileSync(new URL("../🔌️adapters/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("adapter.ts",source,ts.ScriptTarget.ESNext,true),node=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="editHealthTypescriptBudgetV1");if(!node)throw Error("budget owner absent");
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const cap=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts"),{BUILD_HOST_CAPACITY_POLICY_V1}=await import("../../../../📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts"),{typecheckHeapMegabytesV1}=await import("../../../../📚️library/🏗️build/🔬️typecheck/🧠️heap/🟦️.ts"),typecheckPolicy=(await import("../../../../📚️library/🏗️build/🔬️typecheck/🔣️.json")).default;
 const bindings={Date,totalmem:()=>16384*1048576,BUILD_HOST_CAPACITY_POLICY_V1,hostFloorMegabytesV1:cap.hostFloorMegabytesV1,typecheckHeapMegabytesV1,typecheckPolicy,readHostEstimateStoreV1:()=>({version:1,classes:{}}),hostCapacityDirectoryV1:()=>"/capacity",newHostCapacityIdV1:cap.newHostCapacityIdV1,sizeGateRequestV1:cap.sizeGateRequestV1};
 const size=new Function(...Object.keys(bindings),code+";return editHealthTypescriptBudgetV1;")(...Object.values(bindings));const now=1800000000000;expect(size(now,{version:1,classes:{}},16384)).toEqual({heapMegabytes:4096,megabytes:4608});
 let taught:Parameters<typeof cap.recordHostOutcomeV1>[1]={version:1,classes:{}};for(let i=0;i<5;i++)taught=cap.recordHostOutcomeV1(BUILD_HOST_CAPACITY_POLICY_V1,taught,cap.hostGateLineageV1("typecheck"),{operation:"exec",jobs:1,peakMegabytes:5567,defaultMegabytes:2048,activeMilliseconds:30000,peakAtMilliseconds:20000,endedAtMs:now-i*1000,keepPeak:true});const learned=size(now,taught,16384);expect(learned.megabytes).toBeGreaterThanOrEqual(4608);expect(learned.heapMegabytes).toBeLessThanOrEqual(9830);console.log("16 GiB learned budget",JSON.stringify(learned));
});
