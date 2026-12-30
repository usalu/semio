import {expect,test} from "bun:test";
import {landEmptySuiteTablesV1} from "../🗂️suite-tables/🟦️.ts";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {landArgumentsV1,landCheckoutV1,landDeleteV1,type LandPolicyV1} from "../../🟦️.ts";
import {landRunV1,type LandFlowPortsV1} from "../../🧭️flow/🟦️.ts";

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-land-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const read=(directory:string,file:string)=>readFileSync(join(directory,file),"utf8");
const sleepSync=(milliseconds:number)=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,milliseconds);};

const mini=(directory:string,overrides:Partial<Record<string,unknown>>={}):{root:string;limits:LandPolicyV1;cache:string;stage:string}=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 write(root,"landings.md","# landings\n");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules",...landEmptySuiteTablesV1(root)]},...overrides} as unknown as LandPolicyV1;
 return {root,limits,cache,stage};
};
const stub:LandFlowPortsV1={running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
const request=(stage:string,options:Partial<ReturnType<typeof landArgumentsV1>>={},mode:"land"|"check"|"rollback"="land",id?:string)=>({mode,directory:stage,id,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",...options},language:"en" as const,environment:{} as NodeJS.ProcessEnv});
const stageEdit=(env:{root:string;stage:string;limits:LandPolicyV1},edits:Record<string,string|null>)=>{
 for(const [file,content] of Object.entries(edits)){
  if(content===null){landDeleteV1(env.root,env.stage,[file],env.root,env.limits);continue;}
  landCheckoutV1(env.root,env.stage,[file],{lane:"T1",title:"Test landing"},env.root,env.limits);
  write(join(env.stage,"tree"),file,content);
 }
};
const inSlot=()=>new Date(2026,10,27,12,3,0).getTime(),outOfSlot=()=>new Date(2026,10,27,12,37,0).getTime();
const readOf=(paths:readonly string[],etaMs:number|null=null)=>({id:"pid 7",command:"graph read",closure:new Set(paths),etaMs});

test("a landing waits for a broken tree before its overlay is built and asks with the staged paths",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");
 stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
 const asked:string[][]=[],lines:string[]=[];
 const result=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,cacheDirectory:env.cache,now:inSlot,notice:line=>lines.push(line),healthy:async(paths,say)=>{asked.push([...paths]);say("waiting for m1's broken edit of lib/b.ts");}},env.limits);
 expect(result.status,result.reason).toBe("landed");
 expect(asked).toEqual([["lib/a.ts"]]);
 const waited=lines.indexOf("waiting for m1's broken edit of lib/b.ts");
 expect(waited).toBeGreaterThanOrEqual(0);
 expect(waited).toBeLessThan(lines.findIndex(line=>line.includes("scratch overlay")));
}));
