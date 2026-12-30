/** 🔗️ Contract: two stages of one batch that edit the same file (the later one chained `after` the earlier) both land and read back clean, the read-back of each accepts exactly its own landed bytes, and an overwrite of someone else after the last apply is still refused and rolled back.
 * @see ../../🧺️batch/🟦️.ts
 * @see ../🔁️read-back/🟦️.ts */
import {landEmptySuiteTablesV1} from "../🗂️suite-tables/🟦️.ts";
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {landArgumentsV1,landCheckoutV1,landDeleteV1,type LandPolicyV1} from "../../🟦️.ts";
import {landBatchV1} from "../../🧺️batch/🟦️.ts";
import type {LandFlowPortsV1} from "../../🧭️flow/🟦️.ts";

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-land-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const read=(directory:string,file:string)=>readFileSync(join(directory,file),"utf8");
const mini=(directory:string,overrides:Partial<Record<string,unknown>>={}):{root:string;limits:LandPolicyV1;cache:string;stage:string}=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 write(root,"landings.md","# landings\n");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,retain:false,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules",...landEmptySuiteTablesV1(root)]},...overrides} as unknown as LandPolicyV1;
 return {root,limits,cache,stage};
};
const stub:LandFlowPortsV1={running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
const stageEdit=(env:{root:string;stage:string;limits:LandPolicyV1},edits:Record<string,string|null>)=>{
 for(const [file,content] of Object.entries(edits)){
  if(content===null){landDeleteV1(env.root,env.stage,[file],env.root,env.limits);continue;}
  landCheckoutV1(env.root,env.stage,[file],{lane:"T1",title:"Test landing"},env.root,env.limits);
  write(join(env.stage,"tree"),file,content);
 }
};
const inSlot=()=>new Date(2026,10,27,12,3,0).getTime(),outOfSlot=()=>new Date(2026,10,27,12,37,0).getTime();
const batchOf=(directories:readonly string[],options:Partial<ReturnType<typeof landArgumentsV1>>={})=>({directories,template:{options:{...landArgumentsV1(["x"]),lane:"T1",wave:"Wave T",...options},language:"en" as const,environment:{} as NodeJS.ProcessEnv}});
const sibling=(env:{root:string;limits:LandPolicyV1},directory:string,name:string,edits:Record<string,string|null>)=>{const stage=join(directory,name);stageEdit({root:env.root,limits:env.limits,stage},edits);return stage;};

const rows="export const a=1;\nexport const b=1;\nexport const c=1;\nexport const d=1;\nexport const e=1;\nexport const f=1;\nexport const g=1;\n";
const first=rows.replace("a=1","a=2"),second=rows.replace("g=1","g=2"),both=rows.replace("a=1","a=2").replace("g=1","g=2");
const chain=(stage:string,id:string,after:readonly string[])=>{const file=join(stage,"stage.json"),value=JSON.parse(readFileSync(file,"utf8"));writeFileSync(file,JSON.stringify({...value,id,after}));};
const oracle=(base:string,ours:string,theirs:string)=>{const directory=mkdtempSync(join(tmpdir(),"semio-oracle-"));try{for(const [name,text] of [["ours",ours],["base",base],["theirs",theirs]])writeFileSync(join(directory,name),text);return spawnSync("git",["merge-file","-p","--",join(directory,"ours"),join(directory,"base"),join(directory,"theirs")],{encoding:"utf8"}).stdout;}finally{rmSync(directory,{recursive:true,force:true});}};

test("two stages of one batch editing different hunks of the same file both land, every row reads back clean, and the file equals the independent three-way merge",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts",rows);
 const one=sibling(env,directory,"s-one",{"lib/a.ts":first});write(env.root,"lib/a.ts",first);const two=sibling(env,directory,"s-two",{"lib/a.ts":both});write(env.root,"lib/a.ts",rows);
 chain(one,"s-one",[]);chain(two,"s-two",["s-one"]);
 const result=await landBatchV1(env.root,batchOf([one,two]),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 const shown=JSON.stringify({status:result.status,reason:result.reason,left:result.left,rows:result.results.map(row=>[row.id,row.status,row.reason])});
 expect(shown).toContain("\"status\":\"landed\"");expect(result.results.map(row=>row.status),shown).toEqual(["landed","landed"]);
 expect(read(env.root,"lib/a.ts")).toBe(both);expect(oracle(rows,first,second)).toBe(both);
}));

test("an overwrite of the shared file after the last apply of the batch is refused although an earlier row of the batch legitimately changed it",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts",rows);
 const one=sibling(env,directory,"s-one",{"lib/a.ts":first});write(env.root,"lib/a.ts",first);const two=sibling(env,directory,"s-two",{"lib/a.ts":both});write(env.root,"lib/a.ts",rows);
 chain(one,"s-one",[]);chain(two,"s-two",["s-one"]);
 let renames=0;
 const peer={rename:(from:string,target:string)=>{renameSync(from,target);if(target.endsWith("lib/a.ts")&&++renames===2)writeFileSync(target,rows.replace("a=1","a=9"));}};
 const result=await landBatchV1(env.root,batchOf([one,two]),{...stub,cacheDirectory:env.cache,now:inSlot,apply:peer},env.limits);
 expect(result.status,JSON.stringify({reason:result.reason,left:result.left,renames,rows:result.results.map(row=>[row.id,row.status])})).toBe("failed");expect(result.reason).toContain("no longer has the landed content");
 expect(read(env.root,"lib/a.ts")).toBe(rows.replace("a=1","a=9"));
}));
