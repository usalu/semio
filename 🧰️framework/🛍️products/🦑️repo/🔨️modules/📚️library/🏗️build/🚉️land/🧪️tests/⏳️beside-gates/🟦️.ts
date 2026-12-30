/** ⏳️ Contract: the admission wait of a running operation begins when the gates begin, so after the last gate only the rest of it is left; the operations are judged again right before the lock. A fake clock drives the run.
 * @see ../../🧭️flow/🟦️.ts
 * @see ../../🚦️admission/🟦️.ts */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {landArgumentsV1,landCheckoutV1,type LandPolicyV1} from "../../🟦️.ts";
import {landRunV1,type LandFlowPortsV1} from "../../🧭️flow/🟦️.ts";
import {landBatchV1} from "../../🧺️batch/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type Case=Readonly<{name:string;gateMinutes:number;busyFrom:number;busyUntil:number|null;waited:number;drift?:boolean}>;
const MINUTE=60000,START=new Date(2026,10,27,12,3,0).getTime();
const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const FIRST="export const a=1;\n\n\n\nexport const z=1;\n";

async function land(row:Case,batch:boolean):Promise<{status:string;waited:number}>{
 const directory=mkdtempSync(join(tmpdir(),"semio-land-gates-"));
 try{
  const root=join(directory,"live"),stage=join(directory,"stage");
  mkdirSync(join(root,"locks"),{recursive:true});
  write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
  write(root,"package.json","{}");
  symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
  write(root,"landings.md","# landings\n");
  const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,retain:false,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules"],inputs:[],mirrors:{}},gates:{...policy.gates,affected:false}} as unknown as LandPolicyV1;
  write(root,"lib/a.ts",FIRST);
  landCheckoutV1(root,stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},root,limits);
  write(join(stage,"tree"),"lib/a.ts",FIRST.replace("a=1","a=2"));
  let clock=START,gated=START,applied=0,gates=0;
  const ports:LandFlowPortsV1={
   now:()=>clock,sleep:async milliseconds=>{clock+=milliseconds;},cacheDirectory:join(directory,"cache"),
   running:async()=>{const minute=(clock-START)/MINUTE;return minute>=row.busyFrom&&(row.busyUntil===null||minute<row.busyUntil)?[{id:"pid 7",command:"graph read",closure:new Set(["lib/a.ts"]),etaMs:null}]:[];},
   notice:line=>{if(line.startsWith("Applying"))applied=clock;},
   typecheck:async()=>{clock+=row.gateMinutes*MINUTE;gated=clock;if(row.drift&&++gates===1)write(root,"lib/a.ts",FIRST.replace("z=1","z=2"));return {passed:true,lines:[]};},
   bench:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]}),
  };
  const options={...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",rebase:true},template={options,language:"en" as const,environment:{} as NodeJS.ProcessEnv};
  const status=batch?(await landBatchV1(root,{directories:[stage],template},ports,limits)).status:(await landRunV1(root,{...template,mode:"land",directory:stage},ports,limits)).status;
  return {status,waited:(applied-gated)/MINUTE};
 }finally{rmSync(directory,{recursive:true,force:true});}
}

for(const row of fixture.cases as readonly Case[])test(row.name,async()=>{expect(await land(row,false)).toEqual({status:"landed",waited:row.waited});});
test("a batch waits only the rest after its gates",async()=>{expect(await land(fixture.cases[1]!,true)).toEqual({status:"landed",waited:fixture.cases[1]!.waited});});
