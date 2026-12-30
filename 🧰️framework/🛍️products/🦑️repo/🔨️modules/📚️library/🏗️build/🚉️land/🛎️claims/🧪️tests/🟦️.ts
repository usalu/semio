/** 🛎️ Contract: `repo land` names every path of a changeset that another live agent claimed, in the language of the run, and never stops, delays or changes the landing because of it; the claims of the landing lane and of the agent of the session are the caller's own.
 * @see ../🟦️.ts
 * @see ../../🧭️flow/🟦️.ts */
import{expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join,resolve}from"node:path";
import{appendClaimEventV1,claimDirectoriesV1}from"../../../../../../../../🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts";
import {landEmptySuiteTablesV1} from "../../🧪️tests/🗂️suite-tables/🟦️.ts";
import policy from"../../🔣️.json"with{type:"json"};
import{landArgumentsV1,landCheckoutV1,type LandPolicyV1}from"../../🟦️.ts";
import{landRunV1,type LandFlowPortsV1}from"../../🧭️flow/🟦️.ts";
import{landClaimLinesV1}from"../🟦️.ts";

const NOW=new Date(2026,10,27,12,3,0).getTime();
const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-land-claims-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const mini=(directory:string)=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 write(root,"landings.md","# landings\n");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules",...landEmptySuiteTablesV1(root)]}} as unknown as LandPolicyV1;
 write(root,"lib/a.ts","export const a=1;\n");
 landCheckoutV1(root,stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},root,limits);
 write(join(stage,"tree"),"lib/a.ts","export const a=2;\n");
 return{root,limits,cache,stage};
};
const stub:LandFlowPortsV1={running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
const request=(stage:string,language:"en"|"de")=>({mode:"check" as const,directory:stage,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",outage:true},language,environment:{} as NodeJS.ProcessEnv});
const claim=(directory:string,agent:string,path:string,id:string)=>{expect(appendClaimEventV1(directory,{version:1,id,kind:"claimed",agent,path,atMs:NOW-60000})).toBeDefined();};

test("a path another live agent claimed is named with its holder; the claims of the lane and of the session agent are no warning",scratch(async directory=>{
 const directories=claimDirectoriesV1({root:directory,environment:{}});
 claim(directories.write,"H2","lib/a.ts","00000001");claim(directories.write,"T1","lib/b.ts","00000002");claim(directories.write,"sess","lib/c.ts","00000003");
 const lines=await landClaimLinesV1(directory,{},"T1",["lib/a.ts","lib/b.ts","lib/c.ts","lib/d.ts"],"en",NOW,{directories,agent:"sess"});
 expect(lines).toHaveLength(1);
 for(const part of["warning: ","H2","lib/a.ts","1 min"])expect(lines[0]).toContain(part);
 expect((await landClaimLinesV1(directory,{},"T1",["lib/a.ts"],"de",NOW,{directories,agent:"sess"}))[0]).toContain("Warnung: ");
 expect(await landClaimLinesV1(directory,{},"H2",["lib/a.ts"],"en",NOW,{directories,agent:"sess"})).toEqual([]);
}));

test("a landing check prints the warning in the language of the run and still ends checked, nothing applied",scratch(async directory=>{
 const env=mini(directory),directories=claimDirectoriesV1({root:directory,environment:{}});
 claim(directories.write,"H2","lib/","00000001");
 for(const[language,prefix]of[["en","warning: "],["de","Warnung: "]]as const){
  const notices:string[]=[];
  const result=await landRunV1(env.root,request(env.stage,language),{...stub,cacheDirectory:env.cache,now:()=>NOW,notice:line=>notices.push(line),claims:{directories,agent:"sess"}},env.limits);
  expect(result.status,JSON.stringify(result.reason)).toBe("checked");
  const warnings=notices.filter(line=>line.startsWith(prefix));
  expect(warnings,notices.join("\n")).toHaveLength(1);
  expect(warnings[0]).toContain("H2");expect(warnings[0]).toContain("lib/a.ts");
 }
}));

test("without a claim, with an own claim and with a claims folder that does not exist the check prints no warning",scratch(async directory=>{
 const env=mini(directory),directories=claimDirectoriesV1({root:directory,environment:{}});
 claim(directories.write,"sess","lib/a.ts","00000001");
 for(const claims of[{directories,agent:"sess"},{directories:{write:join(directory,"none"),read:[join(directory,"none")]},agent:"sess"}]){
  const notices:string[]=[];
  const result=await landRunV1(env.root,request(env.stage,"en"),{...stub,cacheDirectory:env.cache,now:()=>NOW,notice:line=>notices.push(line),claims},env.limits);
  expect(result.status).toBe("checked");
  expect(notices.filter(line=>line.startsWith("warning: "))).toEqual([]);
 }
}));
