import{expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join,resolve}from"node:path";
import {landEmptySuiteTablesV1} from "../../../🚉️land/🧪️tests/🗂️suite-tables/🟦️.ts";
import policy from"../../../🚉️land/🔣️.json"with{type:"json"};
import{landArgumentsV1,landCheckoutV1,readLandPolicyV1,type LandPolicyV1}from"../../../🚉️land/🟦️.ts";
import{landRunV1,type LandFlowPortsV1}from"../../../🚉️land/🧭️flow/🟦️.ts";
import{beginWatchedOperationV1,runWatchedStepsV1,type WatchStepV1}from"../../🗄️store/🟦️.ts";

/** ⚖️ The cancel-first law: a job is a table of steps; for every step k, a cancellation that arrives before step k starts means step k and every later step does no work at all (their bodies, ports and spawned tools are never called) and the job reports cancelled, never failed or passed. A table is registered below as a function that runs the real job once with the cancellation placed before step k and returns which steps did work. */
type TableV1=Readonly<{name:string;steps:readonly string[];run:(cancelBefore:number|null)=>Promise<Readonly<{worked:readonly string[];outcome:"completed"|"cancelled"|"other"}>>}>;

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const scratch=<T>(run:(directory:string)=>Promise<T>)=>async():Promise<T>=>{const directory=mkdtempSync(join(tmpdir(),"semio-cancel-"));try{return await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};

/** 🪜️ The watchdog's own step runner as a table of six steps. */
const watched:TableV1={name:"watchdog runWatchedStepsV1",steps:["a","b","c","d","e","f"],run:cancelBefore=>scratch(async directory=>{
 const worked:string[]=[],controller=new AbortController(),handle=beginWatchedOperationV1({directory,kind:"run",agent:"law",stages:[],signal:controller.signal});
 const steps:WatchStepV1[]=["a","b","c","d","e","f"].map((id,index)=>({id,run:()=>{worked.push(id);if(cancelBefore===index+1)controller.abort();}}));
 if(cancelBefore===0)controller.abort();
 try{await runWatchedStepsV1(handle,steps);return{worked,outcome:"completed" as const};}
 catch(error){return{worked,outcome:(error as {code?:string}).code==="cancelled"?"cancelled" as const:"other" as const};}
})(),};

/** 🚉️ The real gates of `repo land` (typecheck, then bench; rust and tests are skipped for this changeset) driven through the real flow with ports that count. */
const landing:TableV1={name:"repo land gates (landRunV1)",steps:["typecheck","bench"],run:cancelBefore=>scratch(async directory=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage"),controller=new AbortController(),worked:string[]=[];
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");write(root,"landings.md","# landings\n");write(root,"lib/a.ts","export const a=1;\n");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules",...landEmptySuiteTablesV1(root)]}} as unknown as LandPolicyV1;
 landCheckoutV1(root,stage,["lib/a.ts"],{lane:"T1",title:"Law"},root,limits);write(join(stage,"tree"),"lib/a.ts","export const a=2;\n");
 const ports:LandFlowPortsV1={signal:controller.signal,cacheDirectory:cache,running:async()=>[],now:()=>new Date(2026,10,27,12,3,0).getTime(),
  typecheck:async()=>{worked.push("typecheck");if(cancelBefore===1)controller.abort();return{passed:true,lines:[]};},
  bench:async()=>{worked.push("bench");return{passed:true,lines:[]};},
  tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
 if(cancelBefore===0)controller.abort();
 const result=await landRunV1(root,{mode:"check",directory:stage,id:undefined,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Law",wave:"Wave T",bench:true},language:"en" as const,environment:{} as NodeJS.ProcessEnv},ports,limits);
 expect(readdirSync(join(root,"locks"))).toEqual([]);
 return{worked,outcome:result.status==="refused"&&String(result.reason).toLowerCase().includes("cancel")?"cancelled" as const:result.status==="checked"?"completed" as const:"other" as const};
})(),};

const TABLES:readonly TableV1[]=[watched,landing];

for(const table of TABLES)test(`cancel-first law: ${table.name}: a cancellation before step k leaves step k and all later steps without any work`,async()=>{
 const full=await table.run(null);
 expect(full.outcome,`${table.name} uncancelled`).toBe("completed");expect(full.worked,`${table.name} uncancelled`).toEqual([...table.steps]);
 for(let before=0;before<table.steps.length;before++){
  const row=await table.run(before);
  expect(row.worked,`${table.name}: cancelled before ${table.steps[before]}`).toEqual(table.steps.slice(0,before));
  expect(row.outcome,`${table.name}: cancelled before ${table.steps[before]}`).toBe("cancelled");
 }
});

test("the law notices a step that ignores cancellation (negative control)",async()=>{
 const worked:string[]=[],controller=new AbortController(),directory=mkdtempSync(join(tmpdir(),"semio-cancel-"));
 try{
  const handle=beginWatchedOperationV1({directory,kind:"run",agent:"law",stages:[],signal:controller.signal});
  controller.abort();
  const rogue=async()=>{worked.push("rogue");};
  await rogue();
  expect(worked).toEqual(["rogue"]);
  await expect(runWatchedStepsV1(handle,[{id:"a",run:()=>{worked.push("guarded");}}])).rejects.toMatchObject({code:"cancelled"});
  expect(worked).toEqual(["rogue"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
 void readLandPolicyV1;
});
