/** 🌊️ Contract: a landing whose staged files moved on the live tree while its gates ran is rebased by a three-way merge and checks again only what the change touches, within a bounded number of rounds; a real conflict, a disabled rebase and an exhausted bound still refuse and apply nothing. While the gates run the staged paths are held as claims of the landing lane, ended when the run ends.
 * @see ../../🧭️flow/🟦️.ts
 * @see ../../🔁️recheck/🟦️.ts
 * @see ../../🛎️claims/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {claimDirectoriesV1,listClaimsV1,readClaimEventsV1} from "../../../../../../../../🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import {landArgumentsV1,landCheckoutV1,type LandPolicyV1} from "../../🟦️.ts";
import {landRunV1,type LandFlowPortsV1} from "../../🧭️flow/🟦️.ts";
import {landTextV1} from "../../📖️texts/🟦️.ts";
import {landChangedStagedV1,landRecheckScopeV1} from "../../🔁️recheck/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const NOW=new Date(2026,10,27,12,3,0).getTime();
const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-land-drift-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const FIRST="import {b} from \"./b.ts\";\nexport const a=b;\n\n\n\nexport const z=1;\n",MINE="import {b} from \"./b.ts\";\nexport const a=b+1;\n\n\n\nexport const z=1;\n",PEER="import {b} from \"./b.ts\";\nexport const a=b;\n\n\n\nexport const z=2;\n",MERGED="import {b} from \"./b.ts\";\nexport const a=b+1;\n\n\n\nexport const z=2;\n",CLASH="import {b} from \"./b.ts\";\nexport const a=b+7;\n\n\n\nexport const z=1;\n";
const mini=(directory:string,maximum:number=policy.rechecks.maximum)=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 write(root,"landings.md","# landings\n");
 const limits={...policy,rechecks:{maximum},areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],links:["node_modules"],inputs:[],mirrors:{}},gates:{...policy.gates,affected:false}} as unknown as LandPolicyV1;
 write(root,"lib/a.ts",FIRST);write(root,"lib/b.ts","export const b=1;\n");
 landCheckoutV1(root,stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},root,limits);
 write(join(stage,"tree"),"lib/a.ts",MINE);
 return{root,limits,cache,stage};
};
const request=(stage:string,options:Partial<ReturnType<typeof landArgumentsV1>>={})=>({mode:"land" as const,directory:stage,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",outage:true,rebase:true,...options},language:"en" as const,environment:{} as NodeJS.ProcessEnv});
const ports=(env:{cache:string},typecheck:(call:number)=>void,notices:string[]=[],claims?:LandFlowPortsV1["claims"]):LandFlowPortsV1=>{
 let calls=0;
 return{running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>{typecheck(++calls);return{passed:true,lines:[]};},tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]}),cacheDirectory:env.cache,now:()=>NOW,notice:line=>notices.push(line),...claims?{claims}:{}};
};
const read=(directory:string,file:string)=>readFileSync(join(directory,file),"utf8");

test("the scoped recheck rows are the same under the independent Python oracle",()=>{
 for(const row of fixture.scopes){
  const staged={stage:{},entries:[{path:"lib/a.ts",op:"write",base:null,after:"x",area:"a"}],bytes:new Map()} as never;
  const changed=[...row.live,...row.staged];
  expect([...landRecheckScopeV1({inputs:row.inputs as unknown as Record<string,string[]>,rows:[]},changed).stale].sort(),row.name).toEqual(row.stale);
  expect(landChangedStagedV1(staged,{staged:new Map([["lib/a.ts","x"]])})).toEqual([]);
  expect(landChangedStagedV1(staged,{staged:new Map([["lib/a.ts","y"]])})).toEqual(["lib/a.ts"]);
 }
 if(spawnSync("python3",["--version"],{encoding:"utf8"}).status!==0)return;
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stdout+run.stderr).toBe("\n");expect(run.status).toBe(0);
});

test("a peer edit of another region of a staged file during the gates is merged and only the touched gates run again, then it lands",scratch(async directory=>{
 const env=mini(directory),notices:string[]=[];
 const result=await landRunV1(env.root,request(env.stage),ports(env,call=>{if(call===1)write(env.root,"lib/a.ts",PEER);},notices),env.limits);
 expect(result.status,String(result.reason)).toBe("landed");
 expect(read(env.root,"lib/a.ts")).toBe(MERGED);
 expect(notices).toContain(landTextV1("en","rebase.merged",{path:"lib/a.ts"}));
 expect(notices).toContain(landTextV1("en","drift.rechecking",{round:1,maximum:env.limits.rechecks.maximum}));
 expect(notices.filter(line=>line===landTextV1("en","drift.rechecking",{round:2,maximum:env.limits.rechecks.maximum}))).toEqual([]);
}));

test("a peer edit of a file a gate depends on, not staged, runs that gate again without any merge",scratch(async directory=>{
 const env=mini(directory),notices:string[]=[];let calls=0;
 const result=await landRunV1(env.root,request(env.stage),ports(env,call=>{calls=call;if(call===1)write(env.root,"lib/b.ts","export const b=2;\n");},notices),env.limits);
 expect(result.status,String(result.reason)).toBe("landed");
 expect(calls).toBe(2);
 expect(read(env.root,"lib/a.ts")).toBe(MINE);expect(read(env.root,"lib/b.ts")).toBe("export const b=2;\n");
 expect(notices.some(line=>line===landTextV1("en","rebase.merged",{path:"lib/a.ts"}))).toBe(false);
}));

test("a peer edit of an unrelated file moves nothing: the gates run once",scratch(async directory=>{
 const env=mini(directory);let calls=0;
 write(env.root,"lib/c.ts","export const c=1;\n");
 const result=await landRunV1(env.root,request(env.stage),ports(env,call=>{calls=call;if(call===1)write(env.root,"lib/c.ts","export const c=2;\n");}),env.limits);
 expect(result.status,String(result.reason)).toBe("landed");expect(calls).toBe(1);
}));

test("a peer edit of the same lines is a real conflict: refused naming the file, nothing applied, the peer's file untouched",scratch(async directory=>{
 const env=mini(directory);
 const result=await landRunV1(env.root,request(env.stage),ports(env,call=>{if(call===1)write(env.root,"lib/a.ts",CLASH);}),env.limits);
 expect(result.status).toBe("refused");expect(result.reason).toContain("lib/a.ts");
 expect(read(env.root,"lib/a.ts")).toBe(CLASH);expect(read(env.root,"landings.md")).toBe("# landings\n");
}));

test("without --rebase the drift is refused as before",scratch(async directory=>{
 const env=mini(directory);
 const result=await landRunV1(env.root,request(env.stage,{rebase:false}),ports(env,call=>{if(call===1)write(env.root,"lib/a.ts",PEER);}),env.limits);
 expect(result.status).toBe("refused");expect(read(env.root,"lib/a.ts")).toBe(PEER);
}));

test("a tree that keeps moving is followed only up to the bound, then the landing is refused and nothing is applied",scratch(async directory=>{
 const env=mini(directory,1),notices:string[]=[];let calls=0;
 const result=await landRunV1(env.root,request(env.stage),ports(env,call=>{calls=call;write(env.root,"lib/a.ts",call===1?PEER:PEER.replace("z=2","z=3"));},notices),env.limits);
 expect(result.status).toBe("refused");expect(calls).toBe(2);
 expect(notices.filter(line=>line===landTextV1("en","drift.rechecking",{round:1,maximum:1}))).toHaveLength(1);
 expect(notices.filter(line=>line===landTextV1("en","drift.rechecking",{round:2,maximum:1}))).toEqual([]);
 expect(read(env.root,"landings.md")).toBe("# landings\n");
}));

test("the staged paths are held as claims of the lane while the gates run, in both languages, and ended when the landing is applied",scratch(async directory=>{
 const env=mini(directory),directories=claimDirectoriesV1({root:directory,environment:{}});let during:ReturnType<typeof listClaimsV1>["claims"]=[],notes:(string|undefined)[]=[],clock=NOW;
 const tick=()=>clock+=1000;
 const result=await landRunV1(env.root,request(env.stage),{...ports(env,()=>{during=listClaimsV1(directories,clock).claims;notes=readClaimEventsV1(directories.read).events.map(event=>event.note);},[],{directories,agent:"sess"}),now:tick},env.limits);
 expect(result.status,String(result.reason)).toBe("landed");
 expect(during.map(claim=>[claim.agent,claim.path])).toEqual([["T1","lib/a.ts"]]);
 expect(listClaimsV1(directories,clock).claims).toEqual([]);
 expect(notes).toHaveLength(1);
 expect(notes[0]).toContain(landTextV1("en","claims.hold"));expect(notes[0]).toContain(landTextV1("de","claims.hold"));
}));

test("a refused landing ends its claims as well, and a claims folder that cannot be written never stops a landing",scratch(async directory=>{
 const env=mini(directory),directories=claimDirectoriesV1({root:directory,environment:{}});
 let clock=NOW;
 const refused=await landRunV1(env.root,request(env.stage),{...ports(env,call=>{if(call===1)write(env.root,"lib/a.ts",CLASH);},[],{directories,agent:"sess"}),now:()=>clock+=1000},env.limits);
 expect(refused.status).toBe("refused");expect(listClaimsV1(directories,clock).claims).toEqual([]);
 const blocked=join(directory,"file");writeFileSync(blocked,"x");
 const second=mini(join(directory,"second"));
 const landed=await landRunV1(second.root,request(second.stage),ports(second,()=>{},[],{directories:{write:join(blocked,"none"),read:[join(blocked,"none")]},agent:"sess"}),second.limits);
 expect(landed.status,String(landed.reason)).toBe("landed");
}));
