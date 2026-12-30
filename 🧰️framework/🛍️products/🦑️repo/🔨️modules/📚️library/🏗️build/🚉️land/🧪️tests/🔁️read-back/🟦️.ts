/** 🔁️ Contract: the read-back of an applied batch retries a read that fails or returns other bytes, accepts a disjoint edit of someone else on top of the landing, and rolls back every applied row including the one whose read-back failed.
 * @see ../../🟦️.ts
 * @see ../../🧺️batch/🟦️.ts */
import {landEmptySuiteTablesV1} from "../🗂️suite-tables/🟦️.ts";
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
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
const landedRows=rows.replace("a=1","a=2");

test("a batch whose read-back of a landed file fails for a moment lands anyway, and a file that stays unreadable rolls every applied row back, the failing one included",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts",rows);
 const one=sibling(env,directory,"s-one",{"lib/a.ts":landedRows});
 let reads=0;
 const flaky=await landBatchV1(env.root,batchOf([one]),{...stub,cacheDirectory:env.cache,now:inSlot,verify:{sleep:()=>{},read:path=>{if(++reads<=2)throw Object.assign(Error("too many open files"),{code:"EMFILE"});return readFileSync(join(env.root,path));}}},env.limits);
 expect(flaky.status,flaky.reason).toBe("landed");expect(read(env.root,"lib/a.ts")).toBe(landedRows);
 const second=mini(join(directory,"second"));
 write(second.root,"lib/a.ts",rows);
 const two=sibling(second,join(directory,"second"),"s-two",{"lib/a.ts":landedRows});
 let deadReads=0;
 const dead=await landBatchV1(second.root,batchOf([two]),{...stub,cacheDirectory:second.cache,now:inSlot,verify:{sleep:()=>{},read:path=>{if(++deadReads<=second.limits.verify.attempts)throw Object.assign(Error("too many open files"),{code:"EMFILE"});return readFileSync(join(second.root,path));}}},second.limits);
 expect(dead.status).toBe("failed");expect(dead.results[0]!.status).toBe("rolled-back");expect(dead.reason).toContain("EMFILE");expect(dead.reason).toContain("1 landed");
 expect(read(second.root,"lib/a.ts")).toBe(rows);expect(read(second.root,"landings.md")).not.toMatch(/## Wave T T1: s-/u);
}));

test("a batch tolerates an edit of someone else in other hunks right after the apply, keeps both, and refuses an edit that removes the landed hunk",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts",rows);
 const one=sibling(env,directory,"s-one",{"lib/a.ts":landedRows});
 const peer=(to:string,text:string)=>({rename:(from:string,target:string)=>{renameSync(from,target);if(target.endsWith("lib/a.ts"))writeFileSync(to,text);}});
 const tolerated=await landBatchV1(env.root,batchOf([one]),{...stub,cacheDirectory:env.cache,now:inSlot,apply:peer(join(env.root,"lib/a.ts"),landedRows+"export const peer=1;\n")},env.limits);
 expect(tolerated.status,tolerated.reason).toBe("landed");expect(read(env.root,"lib/a.ts")).toBe(landedRows+"export const peer=1;\n");
 const second=mini(join(directory,"second"));
 write(second.root,"lib/a.ts",rows);
 const two=sibling(second,join(directory,"second"),"s-two",{"lib/a.ts":landedRows});
 const clobbered=await landBatchV1(second.root,batchOf([two]),{...stub,cacheDirectory:second.cache,now:inSlot,apply:peer(join(second.root,"lib/a.ts"),rows.replace("a=1","a=9"))},second.limits);
 expect(clobbered.status).toBe("failed");expect(clobbered.reason).toMatch(/read back: [0-9a-f]{12} \d+ B, inode \d+, mtime /u);expect(clobbered.results[0]!.status).toBe("landed");expect(clobbered.results[0]!.reason).toContain("changed after the landing");expect(clobbered.reason).toContain("no longer has the landed content");expect(clobbered.reason).toContain("0 landed");
}));

test("a batch whose staged file already holds the landed bytes in live (put there while the gates ran) lands it anyway instead of refusing it as moved",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts",rows);
 const one=sibling(env,directory,"s-one",{"lib/a.ts":landedRows});
 const result=await landBatchV1(env.root,batchOf([one]),{...stub,typecheck:async()=>{write(env.root,"lib/a.ts",landedRows);return {passed:true,lines:[]};},cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(result.status,result.reason).toBe("landed");expect(result.results[0]!.status).toBe("landed");expect(read(env.root,"lib/a.ts")).toBe(landedRows);
}));
