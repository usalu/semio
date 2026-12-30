import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawn,spawnSync} from "node:child_process";
import {appendFileSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,symlinkSync,unlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {testPythonV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {CATALOG_LANGUAGES_V1,placeholdersV1,textV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {stretchedBudgetMillisecondsV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import catalogue from "../../⚙️operations/🔣️catalog.json" with {type:"json"};
import door from "../../🚪️door/🔣️.json" with {type:"json"};
import selection from "../../⌨️command/🧭️selection/🔣️.json" with {type:"json"};
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import texts from "../📖️texts/🔣️.json" with {type:"json"};
import {landAreaOfV1,landArgumentsV1,landApplyOrderV1,landApplyV1,landBaseProblemsV1,landChangesetV1,landCheckoutV1,landDeleteV1,landGenerationV1,landHashV1,landOptionNamesV1,landMergeGitV1,landRebaseV1,readLandPolicyV1,validateLandDocumentV1,type LandPolicyV1} from "../🟦️.ts";
import {landOverlayBaseV1} from "../🏠️overlay-base/🟦️.ts";
import {javascriptLockInputFilesV1,javascriptStaleLockTextsV1} from "../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";
import lockCorpus from "../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🧪️tests/🔣️.json" with {type:"json"};
import {landBuildOverlayV1,landBindDependenciesV1,landBindNestedDependenciesV1,landManifestFoldersV1,landMirrorDirectoriesV1} from "../🪟️overlay/🟦️.ts";
import {landFailedTestNamesV1,landTestFilesV1,landTestRowsV1,landDanglingImportsV1,landDeclaredTestsV1,landTouchedCratesV1} from "../🔬️gates/🟦️.ts";
import {landSpecifiersV1} from "../🔭️scan/🟦️.ts";
import {landResultProblemsV1,landRunV1,landSettleBasesV1,type LandFlowPortsV1,type LandResultV1} from "../🧭️flow/🟦️.ts";
import {renderLandResultV1,runLandCliV1} from "../⌨️command/🟦️.ts";
import {landRemoveOverlayV1} from "../🪟️overlay/🟦️.ts";
import {landBatchPlanV1,landBatchV1,landBlameV1,landChainOrderV1,landChainUnionV1,type LandPlanStageV1,type LandPlanVerdictV1} from "../🧺️batch/🟦️.ts";
import jsonReach from "./🔣️json-reach.json" with {type:"json"};
import chains from "./🔣️chain-compose.json" with {type:"json"};
import blames from "./🔣️batch-blame.json" with {type:"json"};
import {typecheckTextV1} from "../../🔬️typecheck/📖️texts/🟦️.ts";
import newFileBases from "./🔣️new-file-bases.json" with {type:"json"};
import nestedBindings from "./🔣️nested-bindings.json" with {type:"json"};
import {landBareResolverV1} from "../🧭️resolver/🟦️.ts";
import {landChangedLiveV1,landClosureV1,landRecheckScopeV1,landSnapshotV1} from "../🔁️recheck/🟦️.ts";
import {landRemoteFleetV1,type LandRemoteOutcomeV1,type LandRemotePortV1} from "../🛰️remote/🟦️.ts";

import {readTestFilePolicyV1} from "../../🔬️test-file/🟦️.ts";
import {landEmptySuiteTablesV1} from "./🗂️suite-tables/🟦️.ts";
const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const ajv=new Ajv({strict:false,allowUnionTypes:true}),validator=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`});
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-land-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const read=(directory:string,file:string)=>readFileSync(join(directory,file),"utf8");
const sleepSync=(milliseconds:number)=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,milliseconds);};

const mini=(directory:string,overrides:Partial<Record<string,unknown>>={},tables=true):{root:string;limits:LandPolicyV1;cache:string;stage:string}=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 write(root,"landings.md","# landings\n");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,retain:false,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules"]},...overrides} as unknown as LandPolicyV1;
 return {root,limits:{...limits,overlay:{...limits.overlay,links:[...limits.overlay.links,...tables?landEmptySuiteTablesV1(root):[]]}},cache,stage};
};
const stub:LandFlowPortsV1={running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
/** 🕸️ For a tree made without suite tables, so that the type check import graph scans `lib` (it does so only while the tree has no folder of the library): the affected selection, which needs the tables, is answered here. */
const untabled:LandFlowPortsV1={...stub,affected:async()=>[]};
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

test("the policy, the stage and the result satisfy their closed schema under the in-repo validator and under Ajv, and both reject the same mutations",()=>{
 const check=validator("Policy");
 expect(check(policy),JSON.stringify(check.errors?.[0])).toBe(true);
 expect(validateLandDocumentV1("Policy",policy)).toEqual([]);
 expect(readLandPolicyV1()).toBe(policy as never);
 const mutations:Record<string,(value:any)=>void>={extra:value=>{value.extra=1;},noAreas:value=>{delete value.areas;},badMinute:value=>{value.cadence.fixed.windowMinutes=61;},badEvery:value=>{value.cadence.fixed.everyMinutes=7;},badClass:value=>{value.areas[0].cadence="hourly";},badLimit:value=>{value.limits.maximumEntries=0;},badArea:value=>{value.fallbackArea="Nope";},badOffload:value=>{value.gates.offloadEnvironment.X=1;}};
 for(const [name,mutate] of Object.entries(mutations)){const copy=JSON.parse(JSON.stringify(policy));mutate(copy);expect(check(copy),name).toBe(false);expect(validateLandDocumentV1("Policy",copy).length,name).toBeGreaterThan(0);}
 const stage={version:1,id:"a1",lane:"L",title:"t",bases:{"a/b.ts":"0".repeat(64),"c.ts":null},deletes:[]};
 expect(validator("Stage")(stage)).toBe(true);expect(validateLandDocumentV1("Stage",stage)).toEqual([]);
 const ordered={...stage,after:["s-one","s-two"]};
 expect(validator("Stage")(ordered)).toBe(true);expect(validateLandDocumentV1("Stage",ordered)).toEqual([]);
 for(const bad of [{...stage,id:"-x"},{...stage,bases:{"a":"zz"}},{...stage,extra:1},{...stage,title:"t".repeat(201)},{...stage,after:["s-one","s-one"]},{...stage,after:["-x"]},{...stage,after:"s-one"}]){expect(validator("Stage")(bad)).toBe(false);expect(validateLandDocumentV1("Stage",bad).length).toBeGreaterThan(0);}
});

test("every message exists in English and German with the same placeholders, and the usage names every mode",()=>{
 for(const [key,leaf] of Object.entries(texts.messages)){
  expect([...placeholdersV1(leaf.en)].sort(),key).toEqual([...placeholdersV1(leaf.de)].sort());
  expect(leaf.en.length&&leaf.de.length,key).toBeGreaterThan(0);
 }
 expect([...CATALOG_LANGUAGES_V1]).toEqual(["en","de"]);
 const usage=textV1(texts as never,"usage","de");
 for(const word of ["checkout","delete","check","verify","apply","rollback","status"])expect(usage).toContain(word);
 expect(()=>landArgumentsV1(["--nope","x"])).toThrow();
 expect(()=>landArgumentsV1(["--lane"])).toThrow();
 expect(landArgumentsV1(["--lane=a","--outage","--","dir"])).toMatchObject({lane:"a",outage:true,words:["dir"]});
});

test("the operations catalogue, the front door and the command selection declare land exactly as the parser accepts it",()=>{
 const operation=(catalogue as any).operations.find((row:any)=>row.name==="land");
 expect(operation,"operation land").toBeDefined();
 const names=landOptionNamesV1(),declared=(catalogue as any).flags.filter((flag:any)=>flag.operations?.includes("land")).map((flag:any)=>flag.name);
 for(const name of [...names.valued,...names.plain])expect(operation.flags.includes(name)||name==="--language","flag "+name).toBe(true);
 for(const name of operation.flags)expect(declared.includes(name)||(catalogue as any).flags.some((flag:any)=>flag.name===name&&!flag.operations),name).toBe(true);
 expect(door.light.find((row:any)=>row.operation==="land")).toMatchObject({export:"runLandCliV1"});
 expect(selection.graph.freeVerbs).toContain("land");
});

test("an area is the first folder below a build or caching root, tests and documents have no cadence class, manifests the class of their basename",()=>{
 const B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",C="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/";
 expect(landAreaOfV1(B+"🕸️graph/🟦️.ts")).toEqual({area:"graph",cadence:"closure"});
 expect(landAreaOfV1(B+"🌐️remote-execution/🚀️offload/x.ts")).toEqual({area:"remote-execution",cadence:"closure"});
 expect(landAreaOfV1(C+"🦀️cargo/🟦️.ts")).toEqual({area:"caching-cargo",cadence:"closure"});
 expect(landAreaOfV1(C+"🚀️bootstrap/📜️script.ts")).toEqual({area:"caching-bootstrap",cadence:"fixed"});
 expect(landAreaOfV1(C+"🚀️bootstrap/🧪️tests/🟦️.ts").cadence).toBeUndefined();
 expect(landAreaOfV1("🧰️framework/🔨️modules/🏃️process/🚦️ready/🟦️.ts")).toEqual({area:"process",cadence:"closure"});
 expect(landAreaOfV1(B+"🕸️graph/🧪️tests/🟦️.ts")).toEqual({area:"graph",cadence:undefined});
 expect(landAreaOfV1(B+"🕸️graph/README.md").cadence).toBeUndefined();
 expect(landAreaOfV1("some/Cargo.toml")).toEqual({area:"other",cadence:"fixed"});
 expect(landAreaOfV1(B+"🕸️graph/package.json").cadence).toBe("fixed");
 expect(landAreaOfV1("some/other/file.ts")).toEqual({area:"other",cadence:undefined});
});

test("staging records the base, drops unchanged files and carries new files and deletions",scratch(directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/b.ts","export const b=1;\n");write(env.root,"lib/c.ts","export const c=1;\n");
 landCheckoutV1(env.root,env.stage,["lib/a.ts","lib/b.ts","lib/new.ts"],{lane:"L",title:"T"},env.root,env.limits);
 write(join(env.stage,"tree"),"lib/a.ts","export const a=2;\n");write(join(env.stage,"tree"),"lib/new.ts","export const n=1;\n");
 landDeleteV1(env.root,env.stage,["lib/c.ts"],env.root,env.limits);
 const changeset=landChangesetV1(env.stage,env.limits);
 expect(changeset.entries.map(entry=>[entry.path,entry.op,entry.base===null])).toEqual([["lib/a.ts","write",false],["lib/c.ts","delete",false],["lib/new.ts","write",true]]);
 expect(changeset.entries[0]!.base).toBe(landHashV1(new TextEncoder().encode("export const a=1;\n")));
 expect(landBaseProblemsV1(env.root,changeset)).toEqual([]);
 expect(()=>landCheckoutV1(env.root,env.stage,["../outside.ts"],{lane:"L",title:"T"},env.root,env.limits)).toThrow();
 expect(()=>landCheckoutV1(env.root,env.stage,["node_modules/x.ts"],{lane:"L",title:"T"},env.root,env.limits)).toThrow();
}));

test("a stale base is refused and nothing is applied",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");
 stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
 write(env.root,"lib/a.ts","export const a=99;\n");
 const result=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(result.status).toBe("refused");expect(result.reason).toContain("lib/a.ts");
 expect(read(env.root,"lib/a.ts")).toBe("export const a=99;\n");
 expect(read(env.root,"landings.md")).toBe("# landings\n");
 expect(readdirSync(join(env.root,"locks"))).toEqual([]);
 expect(landResultProblemsV1(result)).toEqual([]);expect(validator("Result")(result)).toBe(true);
}));

test("a new file that appeared and a deletion of a changed file are refused too",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/d.ts","export const d=1;\n");
 stageEdit(env,{"lib/new.ts":"export const n=1;\n","lib/d.ts":null});
 write(env.root,"lib/new.ts","export const other=1;\n");write(env.root,"lib/d.ts","export const d=2;\n");
 const result=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(result.status).toBe("refused");expect(result.reason).toContain("lib/new.ts");expect(result.reason).toContain("lib/d.ts");
 expect(read(env.root,"lib/new.ts")).toBe("export const other=1;\n");
}));

test("a type error in the overlay refuses the landing with the real compiler and leaves the live tree untouched",scratch(async directory=>{
 const env=mini(directory),cacheDirectory=join(directory,"typecheck-cache");
 process.env.SEMIO_TYPECHECK_CACHE=cacheDirectory;
 try{
  write(env.root,"lib/a.ts","export const a:number=1;\n");write(env.root,"lib/user.ts","import {a} from \"./a.ts\";\nexport const u:number=a;\n");
  stageEdit(env,{"lib/a.ts":"export const a:number=\"one\";\n"});
  const red=await landRunV1(env.root,request(env.stage,{outage:true}),{cacheDirectory:env.cache,now:inSlot,tests:stub.tests,rust:stub.rust},env.limits);
  expect(red.status).toBe("failed");
  const gate=red.gates.find(row=>row.id==="typecheck")!;
  expect(gate.status).toBe("failed");expect(gate.detail.join("\n")).toContain("lib/a.ts");
  expect(read(env.root,"lib/a.ts")).toBe("export const a:number=1;\n");
  expect(read(env.root,"landings.md")).toBe("# landings\n");
  expect(readdirSync(join(env.root,"locks"))).toEqual([]);
  write(join(env.stage,"tree"),"lib/a.ts","export const a:number=2;\n");
  const green=await landRunV1(env.root,request(env.stage,{outage:true}),{cacheDirectory:env.cache,now:inSlot,tests:stub.tests,rust:stub.rust},env.limits);
  expect(green.status,JSON.stringify(green.gates)).toBe("landed");
  expect(green.gates.find(row=>row.id==="typecheck")!.status).toBe("passed");
  expect(read(env.root,"lib/a.ts")).toBe("export const a:number=2;\n");
 }finally{delete process.env.SEMIO_TYPECHECK_CACHE;}
}),180000);

test("a temporary debug line in a written file under a checked root refuses the landing; --bench runs the latency check and its breach refuses too",scratch(async directory=>{
 const env=mini(directory),marker="[DEB"+"UG] ";
 write(env.root,"lib/a.ts","export const a=1;\n");
 stageEdit(env,{"lib/a.ts":"export const a=2;\nconsole.log(\""+marker+"x\");\n"});
 const red=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(red.status).toBe("failed");expect(red.gates.find(row=>row.id==="debug-lines")!.detail.join("\n")).toContain("lib/a.ts:2");
 expect(read(env.root,"lib/a.ts")).toBe("export const a=1;\n");
 write(join(env.stage,"tree"),"lib/a.ts","export const a=2;\n");
 let asked=0;
 const skipped=await landRunV1(env.root,request(env.stage,{},"check"),{...stub,bench:async()=>{asked++;return {passed:false,lines:["breach"]};},cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(skipped.status).toBe("checked");expect(asked).toBe(0);expect(skipped.gates.find(row=>row.id==="bench")!.status).toBe("skipped");
 const breach=await landRunV1(env.root,request(env.stage,{bench:true,outage:true}),{...stub,bench:async()=>{asked++;return {passed:false,lines:["fleet-status: breach"]};},cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(breach.status).toBe("failed");expect(asked).toBe(1);expect(read(env.root,"lib/a.ts")).toBe("export const a=1;\n");
}),stretchedBudgetMillisecondsV1(360_000));

test("a failing declared test fails the gate even when it fails the same way on the live tree, names the failing tests in English and German, and never runs the live tree as a baseline",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/🧪️tests/🟦️.ts","x");
 stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
 const calls:string[]=[],red:NonNullable<LandFlowPortsV1["tests"]>=async req=>{calls.push(req.overlay===env.root?"live":"overlay");return {passed:false,lines:[],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["the law holds","the law holds twice"],detail:"failed"}]};};
 for(const [language,expected] of [["en","2 failing test(s): the law holds; the law holds twice"],["de","2 fehlschlagende(r) Test(s): the law holds; the law holds twice"]] as const){
  const result=await landRunV1(env.root,{...request(env.stage,{outage:true},"check"),language},{...stub,tests:red,cacheDirectory:env.cache,now:inSlot},env.limits);
  expect(result.status).toBe("failed");
  const row=result.gates.find(entry=>entry.id==="tests")!;
  expect(row.status).toBe("failed");expect(row.detail.join("\n")).toContain(expected);
  expect(renderLandResultV1(result,language)).toContain(expected);
 }
 expect(calls).toEqual(["overlay","overlay"]);
 const land=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,tests:red,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(land.status).toBe("failed");expect(land.landings).toBe(false);expect(read(env.root,"lib/a.ts")).toBe("export const a=1;\n");
 const crash=await landRunV1(env.root,request(env.stage,{outage:true},"check"),{...stub,tests:async()=>({passed:false,lines:[],failures:[{file:"lib/🧪️tests/🟦️.ts",names:[],detail:"failed SyntaxError: boom"}]}),cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(crash.status).toBe("failed");expect(crash.gates.find(entry=>entry.id==="tests")!.detail.join("\n")).toContain("failed without a named test: failed SyntaxError: boom");
}));

test("the failing tests are the `(fail)` lines of the runner output, timings removed, each once",()=>{
 const output="(pass) fine [1ms]\n(fail) the law holds [1.2ms]\n  error: boom\n(fail) other: with [brackets] [88.7s]\n(fail) the law holds\n 1 pass\n 2 fail";
 expect(landFailedTestNamesV1(output)).toEqual(["other: with [brackets]","the law holds"]);
 expect(landFailedTestNamesV1("all green")).toEqual([]);
});

test("`repo land verify` runs every gate over files that are already live, applies nothing, and a failing declared test fails it",scratch(async directory=>{
 const env=mini(directory),lines:string[]=[];
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/🧪️tests/🟦️.ts","x");
 const files:string[][]=[];
 const green=await landRunV1(env.root,{...request(env.stage,{outage:true},"check"),directory:env.root,paths:["lib/a.ts"]},{...stub,tests:async req=>{files.push([...req.files]);return {passed:true,lines:[]};},cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(green.status).toBe("checked");expect(files).toEqual([["lib/🧪️tests/🟦️.ts"]]);expect(green.entries.map(entry=>[entry.path,entry.base===entry.after])).toEqual([["lib/a.ts",true]]);
 expect(existsSync(env.stage)).toBe(false);expect(read(env.root,"landings.md")).toBe("# landings\n");
 const red=await landRunV1(env.root,{...request(env.stage,{outage:true},"check"),directory:env.root,paths:["lib/a.ts"]},{...stub,tests:async()=>({passed:false,lines:[],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["the law holds"],detail:"failed"}]}),cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(red.status).toBe("failed");expect(red.gates.find(entry=>entry.id==="tests")!.detail.join("\n")).toContain("the law holds");
 await expect(landRunV1(env.root,{...request(env.stage,{outage:true},"check"),directory:env.root,paths:["lib/missing.ts"]},{...stub,cacheDirectory:env.cache,now:inSlot},env.limits)).rejects.toMatchObject({key:"land.base.gone"});
 await expect(landRunV1(env.root,{...request(env.stage,{outage:true}),directory:env.root,paths:["lib/a.ts"]},{...stub,cacheDirectory:env.cache,now:inSlot},env.limits)).rejects.toMatchObject({key:"land.usage"});
 const base={directory:env.root,policy:env.limits,notice:()=>undefined,run:{...stub,cacheDirectory:env.cache,now:inSlot}};
 expect(await runLandCliV1(env.root,["--language=en","--outage","verify","lib/a.ts"],{},line=>lines.push(line),base)).toBe(0);
 expect(lines.join("\n")).toContain("All gates passed");expect(read(env.root,"lib/a.ts")).toBe("export const a=1;\n");
 expect(await runLandCliV1(env.root,["--language=en","verify"],{},line=>lines.push(line),base)).toBe(2);
 const failing={...base,run:{...base.run,tests:async()=>({passed:false,lines:[],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["the law holds"],detail:"failed"}]})}};
 lines.length=0;
 expect(await runLandCliV1(env.root,["--language=de","--outage","verify","lib/a.ts"],{},line=>lines.push(line),failing)).toBe(1);
 expect(lines.join("\n")).toContain("1 fehlschlagende(r) Test(s): the law holds");
}));

test("a dangling import and an importer of a deleted file are refused before anything lands",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/user.ts","import {a} from \"./a.ts\";\nexport const u=a;\n");
 stageEdit(env,{"lib/new.ts":"import {x} from \"./missing.ts\";\nexport const n=x;\n"});
 const first=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(first.status).toBe("failed");expect(first.gates.find(row=>row.id==="dangling-imports")!.detail.join("\n")).toContain("./missing.ts");
 expect(existsSync(join(env.root,"lib/new.ts"))).toBe(false);
 const second=mini(join(directory,"second"),{},false);
 write(second.root,"lib/a.ts","export const a=1;\n");write(second.root,"lib/user.ts","import {a} from \"./a.ts\";\nexport const u=a;\n");
 stageEdit(second,{"lib/a.ts":null});
 const deleted=await landRunV1(second.root,request(second.stage,{outage:true}),{...untabled,cacheDirectory:second.cache,now:inSlot},second.limits);
 expect(deleted.status).toBe("failed");expect(deleted.gates.find(row=>row.id==="dangling-imports")!.detail.join("\n")).toContain("lib/user.ts");
 expect(existsSync(join(second.root,"lib/a.ts"))).toBe(true);
}));

test("land checks the exact JSON files of reached literal imports against the Python oracle",scratch(async directory=>{
 const {landMissingJsonFilesV1}=await import("../🧾️json-reach/🟦️.ts");
 for(const [file,value] of Object.entries(jsonReach.files))write(directory,file,value);
 const python=testPythonV1();
 expect(python).not.toBeNull();
 const reference=spawnSync(python!,["-I",join(import.meta.dir,"🐍️json-reach.py"),directory,join(import.meta.dir,"🔣️json-reach.json")],{encoding:"utf8"});
 expect(reference.status,reference.stderr).toBe(0);
 expect(JSON.parse(reference.stdout)).toEqual(jsonReach.missing);
 const ordered=(rows:readonly Readonly<{file:string;specifier:string}>[])=>[...rows].sort((a,b)=>(a.file+a.specifier).localeCompare(b.file+b.specifier));
 expect(ordered(landMissingJsonFilesV1(directory,jsonReach.reached))).toEqual(ordered(jsonReach.missing));
}));

test("the land gate refuses a deleted reached JSON file before writes and accepts the existing target",scratch(async directory=>{
 const {path,reader,specifier,initial,updated}=jsonReach.gate;
 for(const deleted of [true,false]){
  const env=mini(join(directory,deleted?"deleted":"existing"),{},false);
  write(env.root,path,initial);
  write(env.root,reader,`import config from "${specifier}" with {type:"json"};\nexport {config};\n`);
  stageEdit(env,{[path]:deleted?null:updated});
  const result=await landRunV1(env.root,request(env.stage,{outage:true}),{...untabled,cacheDirectory:env.cache,now:inSlot},env.limits);
  const gate=result.gates.find(row=>row.id==="dangling-imports")!;
  expect(gate.status).toBe(deleted?"failed":"passed");
  expect(result.status).toBe(deleted?"failed":"landed");
  expect(read(env.root,path)).toBe(deleted?initial:updated);
  if(deleted){
   expect(gate.detail).toContain(textV1(texts as never,"dangling.json-file","en",{file:reader,specifier,path}));
   expect(read(env.root,"landings.md")).toBe("# landings\n");
   expect(readdirSync(join(env.root,"locks"))).toEqual([]);
  }
 }
}));

test("the dangling-import gate separately refuses missing JSON keys and missing exact JSON files",scratch(async directory=>{
 const keyed=mini(directory);
 write(keyed.root,"lib/schema.json",'{"definitions":{}}');
 stageEdit(keyed,{"lib/user.ts":'import schema from "./schema.json" with {type:"json"};\nexport const x=schema.definitions.Missing;\n'});
 const keyResult=await landRunV1(keyed.root,request(keyed.stage,{outage:true}),{...stub,cacheDirectory:keyed.cache,now:inSlot},keyed.limits);
 expect(keyResult.status).toBe("failed");
 expect(keyResult.gates.find(row=>row.id==="dangling-imports")!.detail.join("\n")).toContain("reads definitions.Missing of ./schema.json");
 const missing=mini(join(directory,"missing"));
 write(missing.root,"lib/schema.json.ts","export default {};\n");
 stageEdit(missing,{"lib/user.ts":'import schema from "./schema.json" with {type:"json"};\nexport const x=schema;\n'});
 const fileResult=await landRunV1(missing.root,request(missing.stage,{outage:true}),{...stub,cacheDirectory:missing.cache,now:inSlot},missing.limits);
 expect(fileResult.status).toBe("failed");
 const detail=fileResult.gates.find(row=>row.id==="dangling-imports")!.detail.join("\n");
 expect(detail).toContain("./schema.json");expect(detail).not.toContain("reads ");
}));

test("the dangling-import scan agrees with the coordinator's Python script on a corpus of tricky sources",scratch(directory=>{
 const python=spawnSync("python3",["--version"],{encoding:"utf8"});
 const script=join(import.meta.dir,"🐍️dangling-imports.py");
 write(directory,"src/ok.ts","export const ok=1;\n");
 write(directory,"src/tricky.ts",["import {ok} from \"./ok.ts\";","import \"./missing-side.ts\";","export * from \"../up/missing-up.ts\";","const lazy=()=>import(\"./lazy-missing.ts\");","const text=\"import x from './in-string.ts'\";","// import y from './in-comment.ts'","const tpl=`${ok} import z from './in-template.ts'`;","const re=/import w from '.\\/in-regex.ts'/;","const dyn=require(\"./req-missing\");","const json=await import(\"./ok.js\");"].join("\n"));
 const ours=landDanglingImportsV1(directory,["src/ok.ts","src/tricky.ts"]).map(row=>row.file+" -> "+row.specifier).sort();
 expect(ours).toEqual(["src/tricky.ts -> ../up/missing-up.ts","src/tricky.ts -> ./lazy-missing.ts","src/tricky.ts -> ./missing-side.ts","src/tricky.ts -> ./req-missing"]);
 expect(landSpecifiersV1("import a from \"./a.ts\";export {b} from './b';x.other('./c')")).toEqual(["./a.ts","./b"]);
 if(python.status!==0)return;
 const run=spawnSync("python3",["-I",script,join(directory,"src")],{encoding:"utf8"});
 const theirs=run.stdout.split("\n").filter(Boolean).map(line=>{const [file,specifier]=line.split(" -> ");return "src/"+file!.split("/src/")[1]+" -> "+specifier;}).sort();
 expect(theirs).toEqual(ours);
}));

test("a landing in the slot applies atomically, records a rollback point, appends the landings entry and releases the locks",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/graph/a.ts","import {b} from \"./b.ts\";\nexport const a=b;\n");write(env.root,"lib/graph/b.ts","export const b=1;\n");
 stageEdit(env,{"lib/graph/b.ts":"export const b=2;\nexport const c=3;\n","lib/graph/new.ts":"export const n=1;\n"});
 const notices:string[]=[],result=await landRunV1(env.root,request(env.stage),{...stub,cacheDirectory:env.cache,now:inSlot,notice:line=>notices.push(line)},env.limits);
 expect(result.status,result.reason).toBe("landed");expect(result.areas).toEqual(["graph"]);expect(result.admission).toMatchObject({bound:true,open:true,waiting:[]});
 expect(read(env.root,"lib/graph/b.ts")).toBe("export const b=2;\nexport const c=3;\n");expect(existsSync(join(env.root,"lib/graph/new.ts"))).toBe(true);
 expect(readdirSync(join(env.root,"locks")).filter(name=>name.startsWith("landing.lock."))).toEqual([]);
 expect(landGenerationV1(join(env.root,"locks"),"graph",env.limits)%2).toBe(0);expect(landGenerationV1(join(env.root,"locks"),"graph",env.limits)).toBeGreaterThan(0);
 const entry=read(env.root,"landings.md");
 expect(entry).toContain("## Wave T T1: Test landing");expect(entry).toContain(result.rollback);expect(entry).toContain("graph");expect(entry.startsWith("# landings\n")).toBe(true);
 expect(notices.some(line=>line.includes("Applying 2 change"))).toBe(true);
 expect(existsSync(join(env.cache,"rollback",result.rollback,"rollback.json"))).toBe(true);
 expect(validator("RollbackPoint")(JSON.parse(read(join(env.cache,"rollback",result.rollback),"rollback.json")))).toBe(true);
 const back=await landRunV1(env.root,request(env.stage,{},"rollback",result.rollback),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(back.status,back.reason).toBe("rolled-back");
 expect(read(env.root,"lib/graph/b.ts")).toBe("export const b=1;\n");expect(existsSync(join(env.root,"lib/graph/new.ts"))).toBe(false);
 expect(read(env.root,"landings.md")).toContain("Rollback of Test landing");
}));

test("a rollback refuses when a landed file changed afterwards",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");
 stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
 const landed=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 write(env.root,"lib/a.ts","export const a=3;\n");
 await expect(landRunV1(env.root,request(env.stage,{},"rollback",landed.rollback),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits)).rejects.toMatchObject({key:"land.rollback.diverged"});
 expect(read(env.root,"lib/a.ts")).toBe("export const a=3;\n");
}));

test("a closure-bound landing is queued while a running read holds a staged path in its closure and lands with --outage, a manifest follows the fixed window, test-only files land any time",scratch(async directory=>{
 const env=mini(directory),busy={...stub,running:async()=>[readOf(["lib/a.ts"],outOfSlot()+600000)]};
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/🧪️tests/t.ts","export const t=1;\n");
 stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
 const queued=await landRunV1(env.root,request(env.stage,{noWait:true}),{...busy,cacheDirectory:env.cache,now:outOfSlot},env.limits);
 expect(queued.status).toBe("queued");expect(queued.admission).toMatchObject({bound:true,open:false,waiting:[{id:"pid 7",command:"graph read",paths:1}]});
 expect(read(env.root,"lib/a.ts")).toBe("export const a=1;\n");expect(read(env.root,"locks/landing.admission-queue")).toContain("pid 7");
 const outage=await landRunV1(env.root,request(env.stage,{outage:true}),{...busy,cacheDirectory:env.cache,now:outOfSlot},env.limits);
 expect(outage.status).toBe("landed");expect(read(env.root,"lib/a.ts")).toBe("export const a=2;\n");
 const second=mini(join(directory,"second"));
 write(second.root,"lib/🧪️tests/t.ts","export const t=1;\n");
 stageEdit(second,{"lib/🧪️tests/t.ts":"export const t=2;\n"});
 const test_only=await landRunV1(second.root,request(second.stage),{...busy,cacheDirectory:second.cache,now:outOfSlot},second.limits);
 expect(test_only.status).toBe("landed");expect(test_only.admission.bound).toBe(false);
 const third=mini(join(directory,"third"));
 write(third.root,"lib/package.json","{}\n");stageEdit(third,{"lib/package.json":"{\"a\":1}\n"});
 const manifest=await landRunV1(third.root,request(third.stage,{noWait:true}),{...stub,cacheDirectory:third.cache,now:outOfSlot},third.limits);
 expect(manifest.status).toBe("queued");expect(manifest.admission).toMatchObject({bound:true,open:false,next:"12:45",waiting:[]});
 const open=await landRunV1(third.root,request(third.stage),{...stub,cacheDirectory:third.cache,now:inSlot},third.limits);
 expect(open.status,open.reason).toBe("landed");
}));

test("a landing that waits names the running read and its expected end, is admitted when the read ends, and checks again only what changed",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");
 stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
 let clock=outOfSlot(),checks=0,sleeps=0;
 const notices:string[]=[],eta=clock+90000;
 const result=await landRunV1(env.root,request(env.stage),{...stub,running:async()=>sleeps<2?[readOf(["lib/a.ts"],eta)]:[],typecheck:async()=>{checks++;return {passed:true,lines:[]};},cacheDirectory:env.cache,now:()=>clock,sleep:async milliseconds=>{sleeps++;clock+=milliseconds;},notice:line=>notices.push(line)},env.limits);
 expect(result.status,result.reason).toBe("landed");expect(sleeps).toBe(2);expect(checks,"no live file the checks depend on changed: the verdicts stand").toBe(1);
 expect(notices.some(line=>line.includes("Waiting for pid 7 (graph read) to finish, expected end "+new Date(eta).toTimeString().slice(0,5))),notices.join("\n")).toBe(true);
 expect(notices.some(line=>line.includes("Admitted: the running reads ended"))).toBe(true);expect(notices.some(line=>line.includes("earlier verdicts stand"))).toBe(true);
 expect(result.admission).toMatchObject({bound:true,open:true,waiting:[]});
 const limit=mini(join(directory,"limit")),slow={...stub,running:async()=>[readOf(["lib/a.ts"])]};
 write(limit.root,"lib/a.ts","export const a=1;\n");stageEdit(limit,{"lib/a.ts":"export const a=2;\n"});
 let at=outOfSlot();const waited:string[]=[];
 const forced=await landRunV1(limit.root,request(limit.stage),{...slow,cacheDirectory:limit.cache,now:()=>at,sleep:async milliseconds=>{at+=milliseconds;},notice:line=>waited.push(line)},limit.limits);
 expect(forced.status,forced.reason).toBe("landed");expect(at-outOfSlot()).toBeGreaterThanOrEqual(limit.limits.cadence.closure.maximumWaitMinutes*60000);expect(at-outOfSlot()).toBeLessThan((limit.limits.cadence.closure.maximumWaitMinutes+1)*60000);
 expect(waited.some(line=>line.includes("the maximum wait passed"))).toBe(true);
 const unknown=mini(join(directory,"unknown"));
 write(unknown.root,"lib/a.ts","export const a=1;\n");stageEdit(unknown,{"lib/a.ts":"export const a=2;\n"});
 const fixed=await landRunV1(unknown.root,request(unknown.stage,{noWait:true}),{...stub,running:async()=>undefined,cacheDirectory:unknown.cache,now:outOfSlot},unknown.limits);
 expect(fixed.status).toBe("queued");expect(fixed.admission).toMatchObject({open:false,next:"12:45",waiting:[]});
}));

test("a held lock is waited for, queued and then refused naming its owner; a stale lock is reported, never stolen; locks are taken in alphabetical order",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a/x.ts","export const x=1;\n");write(env.root,"lib/b/y.ts","export const y=1;\n");
 stageEdit(env,{"lib/a/x.ts":"export const x=2;\n","lib/b/y.ts":"export const y=2;\n"});
 mkdirSync(join(env.root,"locks","landing.lock.b"));write(env.root,"locks/landing.lock.b/owner","H99 12:00:00\n");
 let clock=Date.now();
 const busy=landRunV1(env.root,request(env.stage,{outage:true}),{...stub,cacheDirectory:env.cache,now:()=>clock,sleep:async milliseconds=>{clock+=milliseconds;}},env.limits);
 await expect(busy).rejects.toMatchObject({key:"land.lock.busy",values:{area:"b",owner:"H99 12:00:00"}});
 expect(readdirSync(join(env.root,"locks")).sort()).toEqual(["landing.lock.b","landing.queue.b"]);
 expect(read(env.root,"locks/landing.queue.b")).toContain("T1 land");expect(read(env.root,"lib/a/x.ts")).toBe("export const x=1;\n");
 await expect(landRunV1(env.root,request(env.stage,{outage:true}),{...stub,cacheDirectory:env.cache,now:()=>Date.now()+30*60000,sleep:async()=>{}},env.limits)).rejects.toMatchObject({key:"land.lock.stale"});
 expect(readdirSync(join(env.root,"locks")).sort()).toEqual(["landing.lock.b","landing.queue.b"]);
}));

test("cancelling before the apply applies nothing and leaves no lock",scratch(async directory=>{
 const env=mini(directory),controller=new AbortController();
 write(env.root,"lib/a.ts","export const a=1;\n");
 stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
 const result=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,typecheck:async()=>{controller.abort();return {passed:true,lines:[]};},signal:controller.signal,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(result.status).toBe("refused");expect(read(env.root,"lib/a.ts")).toBe("export const a=1;\n");expect(readdirSync(join(env.root,"locks"))).toEqual([]);
}));

test("a landing merges a non-overlapping live change three-way and refuses a conflicting one",scratch(async directory=>{
 if(spawnSync("git",["--version"]).status!==0)return;
 const env=mini(directory),original=Array.from({length:12},(_,index)=>"line "+index).join("\n")+"\n";
 write(env.root,"lib/a.txt",original);
 stageEdit(env,{"lib/a.txt":original.replace("line 1\n","line 1 mine\n")});
 write(env.root,"lib/a.txt",original.replace("line 10\n","line 10 theirs\n"));
 const refused=await landRunV1(env.root,request(env.stage,{outage:true,rebase:false}),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(refused.status).toBe("refused");
 const merged=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(merged.status,merged.reason).toBe("landed");
 expect(read(env.root,"lib/a.txt")).toContain("line 1 mine");expect(read(env.root,"lib/a.txt")).toContain("line 10 theirs");
 const conflict=mini(join(directory,"c"));
 write(conflict.root,"lib/a.txt",original);
 stageEdit(conflict,{"lib/a.txt":original.replace("line 3\n","line 3 mine\n")});
 write(conflict.root,"lib/a.txt",original.replace("line 3\n","line 3 theirs\n"));
 const refusedAgain=await landRunV1(conflict.root,request(conflict.stage,{outage:true,rebase:true}),{...stub,cacheDirectory:conflict.cache,now:inSlot},conflict.limits);
 expect(refusedAgain.status).toBe("refused");expect(read(conflict.root,"lib/a.txt")).toContain("line 3 theirs");
 const unavailable=landRebaseV1(conflict.root,conflict.stage,landChangesetV1(conflict.stage,conflict.limits),landBaseProblemsV1(conflict.root,landChangesetV1(conflict.stage,conflict.limits)),()=>undefined);
 expect(unavailable.unavailable).toBe(true);
}));

type NewFileCaseV1={name:string;staged:string;live:string;chained:boolean;rebase:boolean;expect:Record<string,unknown>};
const newFileCases=newFileBases.cases as unknown as readonly NewFileCaseV1[];
const newFileVerdict=(directory:string,row:NewFileCaseV1,language:"en"|"de"):{verdict:Record<string,unknown>;lines:string[]}=>{
 const env=mini(directory),file="lib/n.txt",lines:string[]=[];
 stageEdit(env,{[file]:row.staged});
 if(row.chained){const document=JSON.parse(readFileSync(join(env.stage,"stage.json"),"utf8"));writeFileSync(join(env.stage,"stage.json"),JSON.stringify({...document,after:["P1"]}));}
 write(env.root,file,row.live);
 const settled=landSettleBasesV1(env.root,env.stage,landChangesetV1(env.stage,env.limits),row.rebase,landMergeGitV1,line=>lines.push(line),language);
 const entry=settled.changeset.entries.find(candidate=>candidate.path===file);
 if(!settled.problems.length&&entry===undefined)return {verdict:{verdict:"present"},lines};
 if(!settled.problems.length)return {verdict:{verdict:"merged",content:new TextDecoder().decode(settled.changeset.bytes.get(file))},lines};
 const hunk=lines.map(line=>/line (\d+) \((\d+) .*?(\d+) /u.exec(line)??/Zeile (\d+) \((\d+) .*?(\d+) /u.exec(line)).find(found=>found!==null&&found!==undefined);
 return {verdict:hunk?{verdict:"conflict",line:Number(hunk[1]),staged:Number(hunk[2]),live:Number(hunk[3])}:{verdict:"refused"},lines};
};

test("a new file whose live bytes are the staged bytes is already on the live tree; a differing one of a chain merges against an empty base and only a real conflict is refused, as git merge-file and the Python oracle judge",scratch(directory=>{
 if(spawnSync("git",["--version"]).status!==0)return;
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️new-file-bases.py")],{input:JSON.stringify(newFileBases),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const judged=JSON.parse(oracle.stdout) as Record<string,unknown>[];
 expect(judged.length).toBe(newFileCases.length);
 newFileCases.forEach((row,index)=>{
  for(const language of ["en","de"] as const){
   const got=newFileVerdict(join(directory,language+index),row,language);
   expect(got.verdict,row.name).toEqual(row.expect);expect(judged[index],row.name).toEqual(row.expect);
   if(row.expect.verdict==="present")expect(got.lines.some(line=>line===textV1(texts as never,"base.present",language,{path:"lib/n.txt"})),row.name).toBe(true);
  }
 });
}));

test("landing a stage whose new file is already live with the same bytes lands without it and says so, in both languages",scratch(async directory=>{
 const env=mini(directory);
 stageEdit(env,{"lib/n.txt":"same\n","lib/m.txt":"mine\n"});
 write(env.root,"lib/n.txt","same\n");
 const result=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(result.status,result.reason).toBe("landed");
 expect(result.entries.map(entry=>entry.path)).toEqual(["lib/m.txt"]);expect(read(env.root,"lib/n.txt")).toBe("same\n");expect(read(env.root,"lib/m.txt")).toBe("mine\n");
 for(const language of ["en","de"] as const)expect(textV1(texts as never,"base.present",language,{path:"lib/n.txt"})).toContain("lib/n.txt");
}));

test("the apply order puts new files first, every imported file before its importer and deletions last",scratch(()=>{
 const encode=(text:string)=>new TextEncoder().encode(text),entries=[
  {path:"lib/top.ts",op:"write" as const,base:"1".repeat(64),after:"2".repeat(64),area:"x"},
  {path:"lib/mid.ts",op:"write" as const,base:"1".repeat(64),after:"3".repeat(64),area:"x"},
  {path:"lib/new-leaf.ts",op:"write" as const,base:null,after:"4".repeat(64),area:"x"},
  {path:"lib/old.ts",op:"delete" as const,base:"5".repeat(64),after:null,area:"x"},
 ],bytes=new Map([["lib/top.ts",encode("import {m} from \"./mid.ts\";import {n} from \"./new-leaf.ts\";")],["lib/mid.ts",encode("export const m=1;")],["lib/new-leaf.ts",encode("export const n=1;")]]);
 const order=landApplyOrderV1({stage:{version:1,id:"o",lane:"L",title:"",bases:{},deletes:[]},entries,bytes}).map(entry=>entry.path);
 expect(order).toEqual(["lib/new-leaf.ts","lib/mid.ts","lib/top.ts","lib/old.ts"]);
}));

test("a failing rename restores every file already replaced and leaves the generation even",scratch(()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-land-fail-"));
 try{
  const root=join(directory,"live"),locks=join(directory,"locks");mkdirSync(locks,{recursive:true});
  for(const name of ["a","b","c"])write(root,"lib/"+name+".ts","old "+name);
  const encode=(text:string)=>new TextEncoder().encode(text),entries=["a","b","c"].map(name=>({path:"lib/"+name+".ts",op:"write" as const,base:landHashV1(encode("old "+name)),after:landHashV1(encode("new "+name)),area:"x"})),bytes=new Map(["a","b","c"].map(name=>["lib/"+name+".ts",encode("new "+name)] as const));
  let renames=0;
  expect(()=>landApplyV1(root,{stage:{version:1,id:"f",lane:"L",title:"",bases:{},deletes:[]},entries,bytes},{lockRoot:locks,rename:(from,to)=>{if(++renames===3)throw Error("disk full");renameSyncReal(from,to);}},policy as never)).toThrow();
  for(const name of ["a","b","c"])expect(read(root,"lib/"+name+".ts")).toBe("old "+name);
  expect(readdirSync(join(root,"lib")).filter(name=>name.endsWith(".tmp"))).toEqual([]);
  expect(landGenerationV1(locks,"x",policy as never)%2).toBe(0);
 }finally{rmSync(directory,{recursive:true,force:true});}
}));
import {renameSync as renameSyncReal} from "node:fs";

const READER=`
const fs=require("fs"),path=require("path");
const [root,generation,count,wait]=process.argv.slice(1),n=Number(count);
const gen=()=>{try{return Number(fs.readFileSync(generation,"utf8"));}catch{return 0;}};
const read=f=>{try{return fs.readFileSync(path.join(root,f),"utf8");}catch{return null;}};
let snapshots=0,mixedUnprotected=0,mixedProtected=0,torn=0,order=0,reads=0;
const until=Date.now()+Number(wait);
console.log("ready");
while(Date.now()<until){
 const g1=gen();
 const view=[];for(let i=0;i<n;i++)view.push(read("lib/m"+i+".ts"));
 const importer=read("lib/top.ts"),leaf=read("lib/leaf.ts");
 const g2=gen();reads++;
 for(const text of [importer,...view]){if(text!==null&&!/^(old .+|new .+|import .*)$/.test(text))torn++;}
 if(importer!==null&&importer.includes("new")&&leaf===null)order++;
 const kinds=new Set(view.map(t=>t===null?"x":t.startsWith("old")?"old":"new"));
 if(kinds.size>1)mixedUnprotected++;
 if(g1===g2&&g1%2===0){snapshots++;if(kinds.size>1||(importer!==null&&importer.includes("new")!==(kinds.has("new")))){mixedProtected++;}}
}
console.log(JSON.stringify({snapshots,mixedUnprotected,mixedProtected,torn,order,reads}));
`;

test("a concurrent reader never sees a torn file or a missing import, and a generation-reading reader never sees a half-applied changeset",scratch(async directory=>{
 const root=join(directory,"live"),locks=join(directory,"locks"),count=60;
 mkdirSync(locks,{recursive:true});
 write(root,"lib/top.ts","old top");
 for(let index=0;index<count;index++)write(root,`lib/m${index}.ts`,`old ${index}`);
 const encode=(text:string)=>new TextEncoder().encode(text),bytes=new Map<string,Uint8Array>(),entries=[];
 for(let index=0;index<count;index++){const path=`lib/m${index}.ts`;bytes.set(path,encode(`new ${index}`));entries.push({path,op:"write" as const,base:landHashV1(encode(`old ${index}`)),after:landHashV1(encode(`new ${index}`)),area:"x"});}
 bytes.set("lib/top.ts",encode("import {n} from \"./leaf.ts\"; new top"));entries.push({path:"lib/top.ts",op:"write" as const,base:landHashV1(encode("old top")),after:landHashV1(encode("import {n} from \"./leaf.ts\"; new top")),area:"x"});
 bytes.set("lib/leaf.ts",encode("export const n=1;"));entries.push({path:"lib/leaf.ts",op:"write" as const,base:null,after:landHashV1(encode("export const n=1;")),area:"x"});
 const child=spawn(process.execPath,["-e",READER,root,join(locks,"landing.generation.x"),String(count),"1500"],{stdio:["ignore","pipe","inherit"]});
 let output="";child.stdout.on("data",chunk=>{output+=chunk;});
 const closed=new Promise<void>(done=>child.on("close",()=>done()));
 for(let waited=0;!output.includes("ready")&&waited<200;waited++)await new Promise(done=>setTimeout(done,25));
 await new Promise(done=>setTimeout(done,100));
 landApplyV1(root,{stage:{version:1,id:"r",lane:"L",title:"",bases:{},deletes:[]},entries,bytes},{lockRoot:locks,before:step=>{if(step.phase==="rename")sleepSync(4);}},policy as never);
 await closed;
 const report=JSON.parse(output.trim().split("\n").pop()!) as {snapshots:number;mixedUnprotected:number;mixedProtected:number;torn:number;order:number;reads:number};
 expect(report.reads).toBeGreaterThan(50);expect(report.snapshots).toBeGreaterThan(0);
 expect(report.torn).toBe(0);expect(report.order).toBe(0);expect(report.mixedProtected).toBe(0);
 expect(report.mixedUnprotected,"the reader must have overlapped the apply window").toBeGreaterThan(0);
 for(let index=0;index<count;index++)expect(read(root,`lib/m${index}.ts`)).toBe(`new ${index}`);
}),60000);

test("the gates find the touched crates, the declared tests of a member and nothing for plain data",scratch(directory=>{
 write(directory,"crates/a/Cargo.toml","[package]\nname = \"semio-a\"\nversion = \"0.1.0\"\n");write(directory,"crates/a/src/🦀️.rs","fn main(){}");
 write(directory,"member/🧪️tests/🟦️.ts","");write(directory,"member/sub/code.ts","export {};");write(directory,"member/🧪️tests/🔣️.json","{}");
 const entry=(path:string)=>({path,op:"write" as const,base:null,after:"0".repeat(64),area:"x"}),set=(...paths:string[])=>({stage:{version:1 as const,id:"g",lane:"L",title:"",bases:{},deletes:[]},entries:paths.map(entry),bytes:new Map()});
 expect(landTouchedCratesV1(directory,set("crates/a/src/🦀️.rs","other/readme.md"))).toEqual(["semio-a"]);
 expect(landDeclaredTestsV1(directory,set("member/sub/code.ts","member/🧪️tests/🔣️.json","plain/data.json"))).toEqual(["member/🧪️tests/🟦️.ts"]);
}));

test("the command stages, checks and lands from the shell interface and prints the verdicts in German on request",scratch(async directory=>{
 const env=mini(directory),lines:string[]=[],notices:string[]=[];
 write(env.root,"lib/a.ts","export const a=1;\n");
 const base={directory:env.root,policy:env.limits,notice:(line:string)=>notices.push(line),run:{...stub,cacheDirectory:env.cache,now:inSlot}};
 expect(await runLandCliV1(env.root,["--language=de","--lane","T1","checkout",env.stage,"lib/a.ts"],{},line=>lines.push(line),base)).toBe(0);
 expect(lines.join("\n")).toContain("Arbeitskopie von lib/a.ts angelegt");
 write(join(env.stage,"tree"),"lib/a.ts","export const a=2;\n");
 lines.length=0;
 expect(await runLandCliV1(env.root,["--language=en","--outage","--title","CLI","check",env.stage],{},line=>lines.push(line),base)).toBe(0);
 expect(lines.join("\n")).toContain("All gates passed");expect(read(env.root,"lib/a.ts")).toBe("export const a=1;\n");
 lines.length=0;
 expect(await runLandCliV1(env.root,["--language=de","--outage","--json",env.stage],{},line=>lines.push(line),base)).toBe(0);
 const parsed=JSON.parse(lines.join("\n")) as LandResultV1;
 expect(parsed.status).toBe("landed");expect(read(env.root,"lib/a.ts")).toBe("export const a=2;\n");
 expect(renderLandResultV1(parsed,"de")).toContain("gelandet");
 lines.length=0;
 expect(await runLandCliV1(env.root,["--language=en","--no-rebase",env.stage],{},line=>lines.push(line),base)).toBe(2);
 expect(await runLandCliV1(env.root,["--language=en","--no-wait","rollback","nope"],{},line=>lines.push(line),base)).toBe(2);
 expect(await runLandCliV1(env.root,["--language=de","--bogus"],{},line=>lines.push(line),base)).toBe(2);
 expect(notices.join("\n")).toContain("Unbekannte Option");
}));

test("the overlay lives below a short per-machine folder so Unix socket paths stay below SUN_LEN, and package imports resolve to the overlay, never to the live tree",scratch(async directory=>{
 const base=landOverlayBaseV1("/Users/someone/Documents/semio",{},"/Users/someone");
 expect(base).toBe(join("/Users/someone",".l",base.split("/").pop()!));expect(base.split("/").pop()!.length).toBe(4);expect(base.length+"/H117".length,"an overlay root is shorter than a checkout below Documents, so no overlay path exceeds the 256 characters the checkout allows").toBeLessThan("/Users/someone/Documents/semio".length);
 expect(landOverlayBaseV1("/r",{SEMIO_LAND_CACHE:"/x"},"/h").startsWith("/x/o/")).toBe(true);
 const live=join(directory,"live"),overlay=join(directory,"overlay"),generation=join(directory,"generation");
 write(live,"🧰️framework/pkg/package.json","{}");write(overlay,"🧰️framework/pkg/package.json","{}");write(generation,"node_modules/third/index.js","");
 mkdirSync(join(generation,"node_modules/@scope"),{recursive:true});symlinkSync(join(live,"🧰️framework/pkg"),join(generation,"node_modules/@scope/pkg"),"junction");symlinkSync(join(generation,"node_modules/third"),join(generation,"node_modules/@scope/third"),"junction");
 symlinkSync(join(generation,"node_modules"),join(live,"node_modules"),"junction");
 landBindDependenciesV1(live,overlay,readLandPolicyV1());
 expect(lstatSync(join(overlay,"node_modules")).isSymbolicLink()).toBe(false);
 expect(realpathSync(join(overlay,"node_modules/@scope/pkg"))).toBe(realpathSync(join(overlay,"🧰️framework/pkg")));
 expect(realpathSync(join(overlay,"node_modules/third"))).toBe(realpathSync(join(generation,"node_modules/third")));
 expect(realpathSync(join(overlay,"node_modules/@scope/third"))).toBe(realpathSync(join(generation,"node_modules/third")));
}));

test("binding a second root never alters the links of the generation the live checkout shares, even when the overlay already holds a link at node_modules",scratch(async directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay"),generation=join(directory,"generation");
 write(live,"🧰️framework/pkg/package.json","{}");write(overlay,"🧰️framework/pkg/package.json","{}");write(generation,"node_modules/third/index.js","");
 mkdirSync(join(generation,"node_modules/@scope"),{recursive:true});symlinkSync(join(live,"🧰️framework/pkg"),join(generation,"node_modules/@scope/pkg"),"junction");
 symlinkSync(join(generation,"node_modules"),join(live,"node_modules"),"junction");symlinkSync(join(generation,"node_modules"),join(overlay,"node_modules"),"junction");
 const links=()=>readdirSync(join(generation,"node_modules/@scope")).map(name=>readlinkSync(join(generation,"node_modules/@scope",name)));
 rmSync(join(generation,"node_modules/@scope/pkg"));const seen=links();
 landBindDependenciesV1(live,overlay,readLandPolicyV1());
 expect(links(),"no link of the shared generation names the overlay").toEqual(seen);
 expect(lstatSync(join(overlay,"node_modules")).isSymbolicLink()).toBe(false);
}));

test("a reused overlay refreshes retired dependency links from the current workspace generation",scratch(async directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay");
 const first=join(directory,"first"),second=join(directory,"second");
 const manifest="node_modules/ajv/package.json",scoped="node_modules/@scope/parser/package.json";
 for(const [generation,version] of [[first,"1.0.0"],[second,"2.0.0"]] as const){
  write(generation,manifest,JSON.stringify({version}));write(generation,scoped,JSON.stringify({version}));
 }
 const nested="🌎️hub",binding=join(live,"node_modules"),nestedBinding=join(live,nested,"node_modules");
 mkdirSync(join(live,nested),{recursive:true});mkdirSync(join(overlay,nested),{recursive:true});
 for(const path of [binding,nestedBinding,join(overlay,nested,"node_modules")])symlinkSync(join(first,"node_modules"),path,"junction");
 const {landLinkWorkspaceV1}=await import("../🪟️overlay/🟦️.ts");
 await landLinkWorkspaceV1(live,overlay);
 for(const folder of [overlay,join(overlay,nested)])for(const name of [manifest,scoped])expect(JSON.parse(read(folder,name)).version).toBe("1.0.0");
 for(const path of [binding,nestedBinding]){
  unlinkSync(path);
  symlinkSync(join(second,"node_modules"),path,"junction");
 }
 rmSync(first,{recursive:true});
 await landLinkWorkspaceV1(live,overlay);
 for(const folder of [overlay,join(overlay,nested)])for(const name of [manifest,scoped])expect(JSON.parse(read(folder,name)).version).toBe("2.0.0");
 expect(realpathSync(binding)).toBe(realpathSync(join(second,"node_modules")));
}));

for(const row of nestedBindings.cases)test(`a top folder maps its scoped dependency generation to captured Source (start linked: ${row.startLinked})`,scratch(async directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay"),generation=join(directory,"generation");
 const scope=nestedBindings.scope,name=nestedBindings.package,modules=scope+"/node_modules",pack=join(generation,"node_modules",name);
 for(const [root,owner] of [[live,"live"],[overlay,"overlay"]] as const){
  write(root,"✏️s/pkg/package.json",JSON.stringify({name,main:"index.cjs"}));
  write(root,"✏️s/pkg/index.cjs",`module.exports=${JSON.stringify(owner)};`);
  write(root,scope+"/a.ts","");
 }
 write(generation,"node_modules/third/index.js","");
 mkdirSync(dirname(pack),{recursive:true});symlinkSync(join(live,"✏️s/pkg"),pack,"junction");
 symlinkSync(join(generation,"node_modules"),join(live,modules),"junction");
 if(row.startLinked)symlinkSync(join(generation,"node_modules"),join(overlay,modules),"junction");
 const seen=readlinkSync(pack);
 landBindNestedDependenciesV1(live,overlay,readLandPolicyV1());
 expect(lstatSync(join(overlay,modules)).isSymbolicLink()).toBe(false);
 expect(realpathSync(join(overlay,modules,name))).toBe(realpathSync(join(overlay,"✏️s/pkg")));
 expect(realpathSync(join(overlay,modules,"third"))).toBe(realpathSync(join(generation,"node_modules/third")));
 expect(readlinkSync(pack),"the generation the live checkout shares is untouched").toBe(seen);
 const node=spawnSync("node",["-e","process.stdout.write(require('node:module').createRequire(process.argv[1])(process.argv[2]))",join(overlay,scope,"a.ts"),name],{encoding:"utf8"});
 expect(node.status,node.stderr).toBe(0);
 expect(node.stdout).toBe(row.expectedOwner);
}));

test("the overlay holds the folders that the source capture walks as real folders and links only what no capture or custody reads (the Cargo configuration is copied), so real Cargo in the overlay is not refused for a linked folder",scratch(async directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay");
 write(live,"🧰️framework/pkg/a.ts","export const a=1;\n");write(live,".storybook/main.ts","export default {};\n");write(live,".cargo/config.toml","[build]\n");
 await landBuildOverlayV1(live,overlay,{entries:[],bytes:new Map()} as never,{},readLandPolicyV1());
 expect(lstatSync(join(overlay,".storybook")).isSymbolicLink(),"the capture refuses a linked folder").toBe(false);
 expect(read(overlay,".storybook/main.ts")).toBe("export default {};\n");
 expect(lstatSync(join(overlay,".cargo")).isSymbolicLink(),"the preparation custody refuses a linked folder on the path of the Cargo configuration").toBe(false);expect(read(overlay,".cargo/config.toml")).toBe("[build]\n");
}));

test("a test bound to the live workspace is deferred past the overlay, runs on the live tree after the apply, and a red there rolls the landing back",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/🧪️tests/🟦️.ts","x");
 stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
 const bound=async()=>({passed:false,lines:["lib/🧪️tests/🟦️.ts: failed"],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["n"],detail:"d",bound:true}]});
 const calls:string[]=[];
 const green=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,tests:async req=>{calls.push(req.overlay===env.root?"live":"overlay");return req.overlay===env.root?{passed:true,lines:[]}:bound();},cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(green.status).toBe("landed");expect(calls).toEqual(["overlay","live"]);expect(read(env.root,"lib/a.ts")).toBe("export const a=2;\n");
 expect(green.gates.find(row=>row.id==="tests")!.detail.join("\n")).toContain("bound to the live workspace");
 rmSync(env.stage,{recursive:true,force:true});stageEdit(env,{"lib/a.ts":"export const a=3;\n"});
 const redCalls:string[]=[];
 const red=await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,tests:async req=>{redCalls.push(req.overlay===env.root?"live":"overlay");return req.overlay===env.root?{passed:false,lines:["lib/🧪️tests/🟦️.ts: failed"],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["n"],detail:"d"}]}:bound();},cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(redCalls).toEqual(["overlay","live"]);expect(red.status).toBe("failed");expect(read(env.root,"lib/a.ts")).toBe("export const a=2;\n");
}));


test("a test that could not open a checkout file the overlay lacks is refused with the file named as an input to declare, in both languages",scratch(async directory=>{
 for(const language of ["en","de"] as const){
  const env=mini(join(directory,language));
  write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/🧪️tests/🟦️.ts","x");write(env.root,"extra/data.json","{}\n");
  stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
  const tests=async(req:{overlay:string})=>({passed:false,lines:[],failures:[{file:"lib/🧪️tests/🟦️.ts",names:[],detail:"failed ENOENT: no such file or directory, open '"+req.overlay+"/extra/data.json'"}]});
  const result=await landRunV1(env.root,{...request(env.stage,{outage:true}),language},{...stub,tests,cacheDirectory:env.cache,now:inSlot},env.limits);
  expect(result.status).toBe("failed");
  expect(result.gates.find(row=>row.id==="tests")!.detail.join("\n")).toContain(language==="en"?"the test could not open extra/data.json: present in the live tree, absent from the overlay":"der Test konnte extra/data.json nicht öffnen: im Live-Baum vorhanden, im Overlay nicht");
 }
}),60000);
test("a retained overlay stays between runs, is updated in place and the next verdict equals the one on a fresh overlay",scratch(async directory=>{
 const env=mini(directory,{overlay:{...readLandPolicyV1().overlay,retain:true,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules"]}});
 write(env.root,"lib/a.ts","export const a:number=1;\n");write(env.root,"lib/b.ts","export const b:number=1;\n");
 stageEdit(env,{"lib/a.ts":"export const a:number=2;\n"});
 const first=await landRunV1(env.root,request(env.stage,{outage:true},"check"),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(first.status,JSON.stringify(first.gates)).not.toBe("failed");
 const overlay=join(env.cache,"overlay"),lane=readdirSync(overlay)[0]!,kept=join(overlay,lane,"lib","b.ts"),before=lstatSync(kept).ino;
 expect(existsSync(join(overlay,lane,".land-overlay"))).toBe(true);
 expect(readFileSync(join(overlay,lane,"lib","a.ts"),"utf8")).toBe("export const a:number=2;\n");
 write(env.root,"lib/c.ts","export const c:number=3;\n");
 const second=await landRunV1(env.root,request(env.stage,{outage:true},"check"),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(second.status,JSON.stringify(second.gates)).not.toBe("failed");
 expect(lstatSync(kept).ino).toBe(before);
 expect(existsSync(join(overlay,lane,"lib","c.ts"))).toBe(true);
}));

test("a run removes the scratch overlay of its lane when its gates are done, so idle lanes hold no copy of the live tree",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a:number=1;\n");
 stageEdit(env,{"lib/a.ts":"export const a:number=2;\n"});
 const checked=await landRunV1(env.root,request(env.stage,{outage:true},"check"),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(checked.status,JSON.stringify(checked.gates)).not.toBe("failed");
 expect(readdirSync(join(env.cache,"overlay"))).toEqual([]);
}));

test("every top-level folder outside the cloned roots keeps its manifests and locks in the overlay, nothing else",scratch(async directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay");
 write(live,"hub/Cargo.toml","[workspace]\n");write(live,"hub/Cargo.lock","# lock\n");write(live,"hub/src/big.rs","x");write(live,"empty/notes.txt","n");write(live,"node_modules/x/package.json","{}");mkdirSync(join(overlay,"lib"),{recursive:true});write(live,"lib/Cargo.toml","");
 landManifestFoldersV1(live,overlay,readLandPolicyV1());
 expect(read(overlay,"hub/Cargo.toml")).toBe("[workspace]\n");expect(read(overlay,"hub/Cargo.lock")).toBe("# lock\n");
 expect(existsSync(join(overlay,"hub/src"))).toBe(false);expect(existsSync(join(overlay,"empty"))).toBe(false);expect(existsSync(join(overlay,"node_modules"))).toBe(false);expect(existsSync(join(overlay,"lib/Cargo.toml"))).toBe(false);
}));

test("a project manifest the owner registry names below a folder outside the cloned roots is present in the overlay, its siblings are not",scratch(async directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay"),limits=readLandPolicyV1();
 write(live,limits.overlay.ownerRegistry,JSON.stringify({version:1,owners:[{name:"a",manifest:"old/demo/📋️project.json"},{name:"b",manifest:"lib/x/📋️project.json"},{name:"c",manifest:"old/gone/📋️project.json"},{name:"d",manifest:"old/../escape/📋️project.json"}]}));
 write(live,"old/demo/📋️project.json","{}");write(live,"old/demo/src/big.ts","x");write(live,"lib/x/📋️project.json","{}");mkdirSync(join(overlay,"lib"),{recursive:true});
 landManifestFoldersV1(live,overlay,limits);
 expect(read(overlay,"old/demo/📋️project.json")).toBe("{}");expect(existsSync(join(overlay,"old/demo/src"))).toBe(false);expect(existsSync(join(overlay,"old/gone"))).toBe(false);expect(existsSync(join(overlay,"lib/x"))).toBe(false);
}));

test("the overlay holds every lock and member manifest the stale-lock check reads, so it judges the overlay as it judges the live tree",scratch(async directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay"),files=lockCorpus.scopes[0]!.files as Record<string,string>;
 for(const [file,text] of Object.entries(files))write(live,file,text);mkdirSync(overlay,{recursive:true});
 landManifestFoldersV1(live,overlay,readLandPolicyV1());
 expect(javascriptLockInputFilesV1(overlay)).toEqual(javascriptLockInputFilesV1(live));
 expect(javascriptStaleLockTextsV1(overlay,["en"])).toEqual(javascriptStaleLockTextsV1(live,["en"]));
}));

test("a failing test file that does not exist on the live tree is not run there: it is a true red of the changeset",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");
 stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
 write(env.stage,"tree/lib/🧪️tests/🟦️.ts","x");
 const calls:string[]=[];
 const result=await landRunV1(env.root,request(env.stage,{outage:true},"check"),{...stub,tests:async req=>{if(env.limits.gates.suiteLaw.tests.includes(req.files[0]!))return {passed:true,lines:[]};calls.push(req.overlay===env.root?"live":"overlay");return {passed:false,lines:["lib/🧪️tests/🟦️.ts: failed"],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["n"],detail:"d"}]};},cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(result.status).toBe("failed");expect(calls).toEqual(["overlay"]);expect(result.gates.find(entry=>entry.id==="suite-law")!.status).toBe("passed");
}));


test("a tree without the suite tables selects no affected test: the tests gate is unverified with that reason, never a pass",scratch(async directory=>{
 const env=mini(directory);
 for(const {table} of readTestFilePolicyV1().tables)rmSync(join(env.root,table));
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/🧪️tests/🟦️.ts","x");
 stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
 const result=await landRunV1(env.root,request(env.stage,{outage:true},"check"),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits),gate=result.gates.find(entry=>entry.id==="tests")!;
 expect(gate.status).toBe("unverified");expect(result.status).not.toBe("checked");
 expect(gate.detail.join("\n")).toContain("Affected tests not selected");expect(gate.detail.join("\n")).toContain("test-file.table.invalid");
}));
test("the tests gate adds the tests the changed files affect to the declared ones, runs them in parts, leaves affected ones beyond its share to the workers and names them, is not verified when the selection is refused (the declared tests still run), and never asks when the policy switches it off",scratch(async directory=>{
 const run=async(name:string,gates:Record<string,unknown>,affected:(request:Readonly<{overlay:string;paths:readonly string[]}>)=>readonly string[])=>{
  const env=mini(join(directory,name),{gates:{...policy.gates,...gates}}),files:string[][]=[],notices:string[]=[],asked:string[][]=[];
  write(env.root,"lib/a.ts","export const a=1;\n");
  stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
  write(env.stage,"tree/lib/🧪️tests/🟦️.ts","x");
  const result=await landRunV1(env.root,request(env.stage,{outage:true},"check"),{...stub,tests:async req=>{files.push([...req.files]);return {passed:true,lines:[]};},affected:async req=>{asked.push([...req.paths]);return affected(req);},notice:line=>notices.push(line),cacheDirectory:env.cache,now:inSlot},env.limits);
  return {result,files:files.filter(row=>!row.some(file=>file.includes("suite"))),notices,asked};
 };
 const added=await run("added",{maximumTests:24,affected:true},()=>["lib/b/🧪️tests/🟦️.ts","lib/🧪️tests/🟦️.ts"]);
 expect(added.result.status).toBe("checked");expect(added.asked).toEqual([["lib/a.ts","lib/🧪️tests/🟦️.ts"]]);
 expect(added.files).toContainEqual(["lib/🧪️tests/🟦️.ts","lib/b/🧪️tests/🟦️.ts"]);
 expect(added.notices.some(line=>line.includes("1 tests selected from the changed files"))).toBe(true);
 const cut=await run("cut",{maximumTests:1,affected:true},()=>["lib/b/🧪️tests/🟦️.ts"]);
 expect(cut.files).toEqual([["lib/🧪️tests/🟦️.ts"]]);expect(cut.notices).toContain("tests: part 1 of 2 (1 files)");expect(cut.notices.some(line=>line.startsWith("1 affected tests not run (no worker)"))).toBe(true);expect(cut.result.gates.find(entry=>entry.id==="tests")!.status).toBe("passed");
 const refused=await run("refused",{maximumTests:24,affected:true},()=>{throw Error("too wide\nsecond line");});
 expect(refused.files).toContainEqual(["lib/🧪️tests/🟦️.ts"]);expect(refused.result.status).toBe("failed");expect(refused.result.gates.find(entry=>entry.id==="tests")!.status).toBe("unverified");expect(refused.notices.some(line=>line.includes("Affected tests not selected")&&line.includes("too wide")&&!line.includes("second line"))).toBe(true);
 const off=await run("off",{maximumTests:24,affected:false},()=>["lib/b/🧪️tests/🟦️.ts"]);
 expect(off.asked).toEqual([]);expect(off.files).toContainEqual(["lib/🧪️tests/🟦️.ts"]);
}));
test("the tests of the overlay get the live machine state declared (the one indirection of the tool layer), the live baseline does not",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/🧪️tests/🟦️.ts","x");
 stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
 const seen:{overlay:boolean;state:string|undefined}[]=[];
 await landRunV1(env.root,request(env.stage,{outage:true}),{...stub,tests:async req=>{seen.push({overlay:req.overlay!==env.root,state:req.state});return {passed:false,lines:["lib/🧪️tests/🟦️.ts: failed"],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["n"],detail:"d",bound:req.overlay!==env.root}]};},cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(seen[0]).toEqual({overlay:true,state:join(realpathSync(env.root),".cache")});expect(seen[1]).toEqual({overlay:false,state:undefined});
}));

test("the dangling-import scan sees every string-literal dynamic import, also a template literal without substitutions and one with an import attribute, and ignores computed ones",scratch(directory=>{
 const text="const a=await import(\"../a.ts\"),b=await import(`../b.ts`),c=await import(\"../c.json\",{with:{type:\"json\"}}),d=await import(`../${name}.ts`),e=(await import(\"../e.ts\")).x;";
 expect(landSpecifiersV1(text)).toEqual(["../a.ts","../b.ts","../c.json","../e.ts"]);
 write(directory,"deep/a/b/🟦️.ts","export const x=async()=>import(`../../../8/missing.ts`);export const y=async()=>import(\"../../../6/missing.ts\");");
 expect(landDanglingImportsV1(directory,["deep/a/b/🟦️.ts"]).map(row=>row.specifier)).toEqual(["../../../8/missing.ts","../../../6/missing.ts"]);
}));

const patient=()=>{let clock=0;return {now:()=>clock,sleep:async(milliseconds:number)=>{clock+=milliseconds;}};};
const verdict=(own:Partial<Extract<LandRemoteOutcomeV1,{kind:"verdict"}>>={}):LandRemoteOutcomeV1=>({kind:"verdict",worker:"g1-m06",seconds:3.5,passed:true,lines:[],...own});
const refuseLocal=(label:string)=>async()=>{throw Error("ran locally: "+label);};
const remoteEnv=(directory:string)=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/🧪️tests/🟦️.ts","import {a} from \"../a.ts\";\nvoid a;\n");
 stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
 return env;
};

test("the typecheck and the declared test files go to idle fleet workers, in parallel, and the verdict names the worker; nothing runs here",scratch(async directory=>{
 const env=remoteEnv(directory),asked:string[]=[],notices:string[]=[];let flight=0,peak=0;
 const remote:LandRemotePortV1=async call=>{asked.push(call.gate.kind+":"+call.gate.paths.join(","));flight++;peak=Math.max(peak,flight);await Promise.resolve();flight--;return verdict();};
 const result=await landRunV1(env.root,request(env.stage,{},"check"),{bench:stub.bench,rust:stub.rust,typecheck:refuseLocal("typecheck"),tests:refuseLocal("tests"),remote,cacheDirectory:env.cache,notice:line=>notices.push(line)},env.limits);
 expect(result.status,result.reason).toBe("checked");
 expect(asked.sort()).toEqual(["tests:lib/🧪️tests/🟦️.ts","typecheck:lib/a.ts"]);
 expect(peak,"both gates were in flight together").toBe(2);
 for(const id of ["typecheck","tests"]){expect(result.gates.find(row=>row.id===id)!.detail[0]).toContain("ran on g1-m06");expect(result.gates.find(row=>row.id===id)!.ran).toEqual({kind:"fleet",detail:"g1-m06"});}
 expect(validator("Result")(result),JSON.stringify(validator("Result").errors?.[0])).toBe(true);
 expect(renderLandResultV1(result,"en")).toContain("ran on fleet worker g1-m06");expect(renderLandResultV1(result,"de")).toContain("lief auf Flottenrechner g1-m06");
 expect(result.gates.every(row=>row.status!=="failed")).toBe(true);
}));

test("a full fleet store (507) is a typed infrastructure reason: the gate runs here with a short bilingual notice and is not failed, whatever the store said",scratch(async directory=>{
 const env=remoteEnv(directory),notices:string[]=[];let local=0;
 const full:LandRemotePortV1=async()=>({kind:"unavailable",reason:"infrastructure",detail:"Content store answered 507 for cas/2cc2: Insufficient storage: The store holds 21.57 GiB of its 16.5 GiB cap in force (role cache-host)"});
 const green=await landRunV1(env.root,request(env.stage,{},"check"),{...stub,typecheck:async()=>{local++;return {passed:true,lines:[]};},tests:async()=>{local++;return {passed:true,lines:[]};},remote:full,cacheDirectory:env.cache,notice:line=>notices.push(line)},env.limits);
 expect(green.status).toBe("checked");expect(local).toBe(2);
 expect(notices.some(line=>line.includes("fleet store is full")&&!line.includes("21.57"))).toBe(true);
 for(const id of ["typecheck","tests"])expect(green.gates.find(row=>row.id===id)!.ran).toEqual({kind:"local",detail:"fleet-store-full"});
 expect(renderLandResultV1(green,"en")).toContain("ran on this machine (no fleet worker: fleet-store-full)");
 expect(textV1(texts as never,"remote.store-full","de",{gate:"tests"})).toContain("Flottenspeicher ist voll");
 expect(green.gates.every(row=>row.status!=="failed")).toBe(true);
 expect(validator("Result")(green),JSON.stringify(validator("Result").errors?.[0])).toBe(true);
}));

test("when no worker verifies a gate it runs here and says so; a red remote test fails the gate by name, whatever the worker is",scratch(async directory=>{
 const env=remoteEnv(directory),notices:string[]=[];let local=0;
 const none:LandRemotePortV1=async()=>({kind:"unavailable",reason:"no-idle-machine",detail:"all busy"});
 const green=await landRunV1(env.root,request(env.stage,{},"check"),{...stub,typecheck:async()=>{local++;return {passed:true,lines:[]};},tests:async()=>{local++;return {passed:true,lines:[]};},remote:none,cacheDirectory:env.cache,notice:line=>notices.push(line)},env.limits);
 expect(green.status).toBe("checked");expect(local).toBe(2);expect(notices.some(line=>line.includes("no fleet worker verified it")&&line.includes("all busy"))).toBe(true);
 for(const id of ["typecheck","tests"])expect(green.gates.find(row=>row.id===id)!.ran).toEqual({kind:"local",detail:"no-idle-machine"});
 expect(renderLandResultV1(green,"en")).toContain("ran on this machine (no fleet worker: no-idle-machine)");expect(renderLandResultV1(green,"de")).toContain("lief auf diesem Rechner (kein Flottenrechner: no-idle-machine)");
 expect(validator("Result")(green),JSON.stringify(validator("Result").errors?.[0])).toBe(true);
 const unasked=await landRunV1(env.root,request(env.stage,{},"check"),{...stub,cacheDirectory:env.cache},env.limits);
 expect(unasked.gates.find(row=>row.id==="typecheck")!.ran).toEqual({kind:"local",detail:""});expect(renderLandResultV1(unasked,"en")).toContain("  ran on this machine\n");
 const red:LandRemotePortV1=async call=>call.gate.kind==="typecheck"?verdict():verdict({passed:false,lines:["x"],failures:[{file:"lib/🧪️tests/🟦️.ts",names:["reads 36 < 50"],detail:"d"}]});
 const failed=await landRunV1(env.root,request(env.stage,{},"check"),{...stub,remote:red,cacheDirectory:env.cache},env.limits);
 expect(failed.status).toBe("failed");
 expect(failed.gates.find(row=>row.id==="tests")!.detail.join("\n")).toContain("reads 36 < 50");
 expect(failed.gates.find(row=>row.id==="typecheck")!.status).toBe("passed");
}));

test("a local time limit that fires is not a red: the fleet is asked again, and without a worker the gate is reported not verified with what was running, in both languages",scratch(async directory=>{
 const env=remoteEnv(directory),timeout=()=>Object.assign(Error("The compiler took longer than 600 s"),{code:"timeout"});
 const sequence:LandRemoteOutcomeV1[]=[{kind:"unavailable",reason:"no-idle-machine",detail:"busy"},verdict({worker:"g1-m12"})],notices:string[]=[];
 const again:LandRemotePortV1=async call=>call.gate.kind==="typecheck"?sequence.shift()!:verdict();
 const saved=await landRunV1(env.root,request(env.stage,{},"check"),{...stub,typecheck:async()=>{throw timeout();},remote:again,cacheDirectory:env.cache,notice:line=>notices.push(line)},env.limits);
 expect(saved.status,saved.reason).toBe("checked");
 expect(saved.gates.find(row=>row.id==="typecheck")!.detail[0]).toContain("g1-m12");
 expect(notices.some(line=>line.includes("asking the fleet again"))).toBe(true);
 const never:LandRemotePortV1=async()=>({kind:"unavailable",reason:"no-idle-machine",detail:"busy"});
 for(const remote of [never,undefined]){
  const stuck=await landRunV1(env.root,request(env.stage,{},"check"),{...stub,typecheck:async()=>{throw timeout();},...remote?{remote}:{},cacheDirectory:env.cache},env.limits);
  const row=stuck.gates.find(gate=>gate.id==="typecheck")!;
  expect(stuck.status).toBe("failed");expect(row.status,"never a plain red").toBe("unverified");
  expect(row.detail[0]).toContain("typecheck: lib/a.ts");expect(row.detail.join(" ")).toContain("600 s");
  expect(validator("Result")(stuck),JSON.stringify(validator("Result").errors?.[0])).toBe(true);
  expect(renderLandResultV1(stuck,"en")).toContain("typecheck: NOT VERIFIED, host budget");
  expect(renderLandResultV1(stuck,"de")).toContain("typecheck: NICHT GEPRÜFT, Hostbudget");
  expect(renderLandResultV1(stuck,"en")).not.toContain("typecheck: FAILED");
 }
}));

test("the recheck selects the gates by the import closure of the live files that changed, and keeps the other verdicts",scratch(async directory=>{
 const root=join(directory,"live");
 write(root,"lib/a.ts","import {b} from \"./b.ts\";\nexport const a=b;\n");write(root,"lib/b.ts","export const b=1;\n");write(root,"lib/c.ts","export const c=1;\n");
 write(root,"lib/t1.ts","import {a} from \"./a.ts\";\nvoid a;\n");write(root,"lib/t2.ts","import {c} from \"./c.ts\";\nvoid c;\n");
 expect(landClosureV1(root,["lib/t1.ts"])).toEqual(["lib/a.ts","lib/b.ts","lib/t1.ts"]);
 const inputs={typecheck:landClosureV1(root,["lib/a.ts"]),"test:lib/t1.ts":landClosureV1(root,["lib/t1.ts"]),"test:lib/t2.ts":landClosureV1(root,["lib/t2.ts"]),rust:["*"]};
 const changeset={stage:{version:1,id:"s",lane:"L",title:"",bases:{},deletes:[]},entries:[],bytes:new Map()} as never;
 const snapshot=landSnapshotV1(root,changeset,inputs,[]);
 expect(landChangedLiveV1(root,snapshot)).toEqual([]);
 expect([...landRecheckScopeV1(snapshot,[]).stale]).toEqual([]);
 write(root,"lib/zzz.ts","export const z=1;\n");
 expect(landChangedLiveV1(root,snapshot),"a file outside every closure is no input").toEqual([]);
 write(root,"lib/c.ts","export const c=2;\n");
 const changed=landChangedLiveV1(root,snapshot);
 expect(changed).toEqual(["lib/c.ts"]);
 expect([...landRecheckScopeV1(snapshot,changed).stale].sort()).toEqual(["bench","rust","test:lib/t2.ts","tests"]);
 write(root,"lib/b.ts","export const b=2;\n");
 expect([...landRecheckScopeV1(snapshot,landChangedLiveV1(root,snapshot)).stale].sort()).toEqual(["bench","dangling-imports","rust","test:lib/t1.ts","test:lib/t2.ts","tests","typecheck"].sort());
}));

test("the closure follows package names and tsconfig aliases to the files of the checkout, from the overlay and from the live tree, and a changed package file rechecks the importing gates",scratch(async directory=>{
 const root=join(directory,"live"),overlay=join(directory,"overlay");
 write(root,"tsconfig.json","{\n // aliases\n \"compilerOptions\":{/* paths */\"paths\":{\"@lib/*\":[\"./lib/pkg/*\"],\"@exact\":[\"./lib/exact.ts\"],},},\n}\n");
 write(root,"lib/app.ts","import {u} from \"@lib/util\";\nimport {e} from \"@exact\";\nimport {c} from \"@ws/core\";\nimport {x} from \"@ws/core/extra\";\nimport {test} from \"bun:test\";\nimport {readFileSync} from \"node:fs\";\nimport pad from \"left-pad\";\nvoid [u,e,c,x,test,readFileSync,pad];\n");
 write(root,"lib/pkg/util.ts","export const u=1;\n");write(root,"lib/exact.ts","export const e=1;\n");write(root,"lib/unrelated.ts","export const n=1;\n");
 write(root,"packages/core/package.json",JSON.stringify({name:"@ws/core",type:"module",exports:{".":"./src/index.ts","./extra":"./src/extra.ts"}}));
 write(root,"packages/core/src/index.ts","import {d} from \"./deep.ts\";\nexport const c=d;\n");write(root,"packages/core/src/deep.ts","export const d=1;\n");write(root,"packages/core/src/extra.ts","export const x=1;\n");
 mkdirSync(join(root,"node_modules","@ws"),{recursive:true});symlinkSync(join(root,"packages","core"),join(root,"node_modules","@ws","core"),"junction");
 write(root,"node_modules/left-pad/package.json",JSON.stringify({name:"left-pad",main:"index.js"}));write(root,"node_modules/left-pad/index.js","module.exports=1;\n");
 const every=["lib/app.ts","lib/exact.ts","lib/pkg/util.ts","packages/core/src/deep.ts","packages/core/src/extra.ts","packages/core/src/index.ts"];
 expect(landClosureV1(root,["lib/app.ts"]),"aliases, exact aliases, workspace packages with their exports; no builtin, no registry package").toEqual(every);
 write(overlay,"lib/app.ts",read(root,"lib/app.ts")+"export const staged=1;\n");
 symlinkSync(join(root,"node_modules"),join(overlay,"node_modules"),"junction");write(overlay,"tsconfig.json",read(root,"tsconfig.json"));
 expect(landClosureV1(overlay,["lib/app.ts"],root),"the overlay holds neither the package nor the alias targets: they are read from the live tree").toEqual(every);
 const changeset={stage:{version:1,id:"s",lane:"L",title:"",bases:{},deletes:[]},entries:[{path:"lib/app.ts",op:"write",base:null,after:null,area:"x"}],bytes:new Map()} as never;
 const inputs={typecheck:landClosureV1(overlay,["lib/app.ts"],root),"test:lib/other.ts":landClosureV1(root,["lib/unrelated.ts"])};
 const snapshot=landSnapshotV1(root,changeset,inputs,[]);
 expect(landChangedLiveV1(root,snapshot)).toEqual([]);
 write(root,"lib/unrelated.ts","export const n=2;\n");
 expect([...landRecheckScopeV1(snapshot,landChangedLiveV1(root,snapshot)).stale].sort()).toEqual(["bench","test:lib/other.ts","tests"]);
 write(root,"packages/core/src/deep.ts","export const d=2;\n");
 expect(landChangedLiveV1(root,snapshot)).toContain("packages/core/src/deep.ts");
 expect([...landRecheckScopeV1(snapshot,landChangedLiveV1(root,snapshot)).stale],"a live change in a package imported by name rechecks the type check").toContain("typecheck");
 expect(landBareResolverV1([root])(join(root,"lib/app.ts"),"left-pad"),"a registry package is no input").toBeUndefined();
 expect(landBareResolverV1([root])(join(root,"lib/app.ts"),"@lib/missing"),"an alias without a file").toBeUndefined();
}));

test("between check and apply only the gates whose inputs changed run again: an unrelated live edit rechecks nothing, a changed import rechecks the type check",scratch(async directory=>{
 for(const [index,[file,expected,line]] of ([["lib/z.ts",1,"earlier verdicts stand"],["lib/b.ts",2,"checking again: bench, dangling-imports, typecheck"]] as const).entries()){
  const env=mini(join(directory,"case"+index));
  write(env.root,"lib/a.ts","import {b} from \"./b.ts\";\nexport const a=b;\n");write(env.root,"lib/b.ts","export const b=1;\n");write(env.root,"lib/z.ts","export const z=1;\n");
  stageEdit(env,{"lib/a.ts":"import {b} from \"./b.ts\";\nexport const a=b+1;\n"});
  let clock=outOfSlot(),checks=0,waits=0;const notices:string[]=[];
  const result=await landRunV1(env.root,request(env.stage),{...stub,running:async()=>waits===0?[readOf(["lib/a.ts"])]:[],typecheck:async()=>{checks++;return {passed:true,lines:[]};},cacheDirectory:env.cache,now:()=>clock,sleep:async milliseconds=>{waits++;write(env.root,file,"export const touched="+clock+";\n"+(file==="lib/b.ts"?"export const b=1;\n":""));clock+=milliseconds;},notice:line=>notices.push(line)},env.limits);
  expect(result.status,result.reason).toBe("landed");expect(checks,file).toBe(expected);expect(notices.some(entry=>entry.includes(line)),notices.join("\n")).toBe(true);
 }
}));

test("the fleet port ships the delta by digest, runs the typecheck on one worker and each test file on its own at most the declared number at once, and answers unavailable for every fleet fault and for the mode never",scratch(async directory=>{
 const env=remoteEnv(directory),calls:{file:string;kind:string;entries:string[];held:string[]}[]=[];let flight=0,peak=0;
 const offload=(async(input:any)=>{
  calls.push({file:input.file,kind:input.overlay.value.gate.kind,entries:input.overlay.value.entries.map((row:any)=>row.path+":"+row.op),held:[...input.overlay.bytes.keys()]});
  flight++;peak=Math.max(peak,flight);await new Promise(done=>setTimeout(done,1));flight--;
  const tests=input.overlay.value.gate.kind==="tests",fail=input.file.endsWith("red.ts");
  return {kind:"done",origin:"g1-m0"+(calls.length%3),exitCode:fail?1:0,seconds:1,stderr:"",streamed:false,result:tests?{files:[{file:input.file,status:fail?"failed":"passed",error:"(fail) bad case [1.0ms]"}]}:{kind:"typecheck",exitCode:0,tail:"clean"}};
 }) as never;
 const changeset=landChangesetV1(env.stage,env.limits),fleet=landRemoteFleetV1(env.root,{},{offload},env.limits),language="en" as const;
 const typecheck=await fleet({gate:{kind:"typecheck",paths:["lib/a.ts"]},changeset,language});
 expect(typecheck).toMatchObject({kind:"verdict",passed:true,lines:["clean"]});
 expect(calls[0]).toMatchObject({kind:"typecheck",file:"lib/a.ts",entries:["lib/a.ts:write"]});expect(calls[0]!.held).toEqual([landHashV1(new TextEncoder().encode("export const a=2;\n"))]);
 calls.length=0;peak=0;
 const files=Array.from({length:10},(_,index)=>`lib/${index===7?"red":"t"+index}.ts`),many=await fleet({gate:{kind:"tests",paths:files},changeset,language});
 expect(calls).toHaveLength(10);expect(calls.every(call=>call.entries.length===1)).toBe(true);
 expect(peak).toBeGreaterThan(1);expect(peak).toBeLessThanOrEqual(env.limits.gates.remote.parallel);
 expect(many).toMatchObject({kind:"verdict",passed:false});
 expect(many.kind==="verdict"?many.failures!.map(row=>row.file+"="+row.names.join(",")):[]).toEqual(["lib/red.ts=bad case"]);
 const local=landRemoteFleetV1(env.root,{},{offload:(async()=>({kind:"local",reason:"no-idle-machine",detail:"all busy"})) as never,...patient()},env.limits);
 expect(await local({gate:{kind:"typecheck",paths:["lib/a.ts"]},changeset,language})).toEqual({kind:"unavailable",reason:"no-idle-machine",detail:"all busy"});
 expect(await local({gate:{kind:"tests",paths:files},changeset,language})).toMatchObject({kind:"unavailable",reason:"no-idle-machine"});
 const thrown=landRemoteFleetV1(env.root,{},{offload:(async()=>{throw Error("store down");}) as never},env.limits);
 expect(await thrown({gate:{kind:"typecheck",paths:["lib/a.ts"]},changeset,language})).toMatchObject({kind:"unavailable",reason:"fault",detail:"store down"});
 let asked=0;
 const never=landRemoteFleetV1(env.root,{[env.limits.gates.remote.variable]:"never"},{offload:(async()=>{asked++;return {};}) as never},env.limits);
 expect(await never({gate:{kind:"typecheck",paths:["lib/a.ts"]},changeset,language})).toMatchObject({kind:"unavailable",reason:"disabled"});expect(asked).toBe(0);
}));

const batchOf=(directories:readonly string[],options:Partial<ReturnType<typeof landArgumentsV1>>={})=>({directories,template:{options:{...landArgumentsV1(["x"]),lane:"T1",wave:"Wave T",...options},language:"en" as const,environment:{} as NodeJS.ProcessEnv}});
const sibling=(env:{root:string;limits:LandPolicyV1},directory:string,name:string,edits:Record<string,string|null>)=>{const stage=join(directory,name);stageEdit({root:env.root,limits:env.limits,stage},edits);return stage;};

test("a batch applies the green file-disjoint changesets together, each with its own rollback point and landings entry, and leaves out red, overlapping and surplus ones with the reason",scratch(async directory=>{
 const env=mini(directory,{cadence:{...policy.cadence,batch:{maximumChangesets:3,maximumRuns:12}}});
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/b/y.ts","export const y=1;\n");write(env.root,"lib/c.ts","export const c=1;\n");write(env.root,"lib/e.ts","export const e=1;\n");
 const one=sibling(env,directory,"s-one",{"lib/a.ts":"export const a=2;\n"}),two=sibling(env,directory,"s-two",{"lib/b/y.ts":"export const y=2;\n"}),same=sibling(env,directory,"s-same",{"lib/a.ts":"export const a=3;\n"}),red=sibling(env,directory,"s-red",{"lib/c.ts":"import {m} from \"./missing.ts\";\nexport const c=m;\n"}),extra=sibling(env,directory,"s-extra",{"lib/e.ts":"export const e=2;\n"});
 const notices:string[]=[],result=await landBatchV1(env.root,batchOf([one,two,same,red,extra]),{...stub,cacheDirectory:env.cache,now:inSlot,notice:line=>notices.push(line)},env.limits);
 expect(result.status,result.reason).toBe("landed");expect(result.landed).toEqual(["s-one","s-two"]);
 expect(result.left.map(row=>row.id+":"+row.reason)).toEqual(["s-same:overlap","s-red:red","s-extra:limit"]);expect(result.left[1]!.detail).toContain("dangling-imports");expect(result.left[1]!.detail).toContain("lib/c.ts");
 expect(result.runs).toEqual([{ids:["s-one","s-two","s-red"],passed:false},{ids:["s-one","s-two"],passed:true}]);
 expect(validateLandDocumentV1("BatchResult",result)).toEqual([]);expect(validator("BatchResult")(result)).toBe(true);
 expect(read(env.root,"lib/a.ts")).toBe("export const a=2;\n");expect(read(env.root,"lib/b/y.ts")).toBe("export const y=2;\n");expect(read(env.root,"lib/c.ts")).toBe("export const c=1;\n");expect(read(env.root,"lib/e.ts")).toBe("export const e=1;\n");
 const landed=result.results.filter(row=>row.status==="landed");expect(landed.map(row=>row.id)).toEqual(["s-one","s-two"]);expect(new Set(landed.map(row=>row.rollback)).size).toBe(2);
 for(const row of landed){expect(row.landings).toBe(true);expect(landResultProblemsV1(row)).toEqual([]);expect(existsSync(join(env.cache,"rollback",row.rollback,"rollback.json"))).toBe(true);}
 const entries=read(env.root,"landings.md");expect(entries.match(/## Wave T T1/gu)?.length).toBe(2);expect(entries).toContain(landed[0]!.rollback);expect(entries).toContain(landed[1]!.rollback);
 expect(readdirSync(join(env.root,"locks")).filter(name=>name.startsWith("landing.lock."))).toEqual([]);expect(notices.some(line=>line.includes("Admitted"))).toBe(true);
 const back=await landRunV1(env.root,request(one,{},"rollback",landed[0]!.rollback),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(back.status,back.reason).toBe("rolled-back");expect(read(env.root,"lib/a.ts")).toBe("export const a=1;\n");expect(read(env.root,"lib/b/y.ts")).toBe("export const y=2;\n");
}));

test("a batch waits once for the union of its paths, and a failing apply rolls the ones already applied back so nothing of the batch stays",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/b/y.ts","export const y=1;\n");
 const one=sibling(env,directory,"s-one",{"lib/a.ts":"export const a=2;\n"}),two=sibling(env,directory,"s-two",{"lib/b/y.ts":"export const y=2;\n"});
 let clock=outOfSlot(),sleeps=0;const notices:string[]=[];
 const waited=await landBatchV1(env.root,batchOf([one,two]),{...stub,running:async()=>sleeps<1?[readOf(["lib/b/y.ts"])]:[],cacheDirectory:env.cache,now:()=>clock,sleep:async milliseconds=>{sleeps++;clock+=milliseconds;},notice:line=>notices.push(line)},env.limits);
 expect(waited.status,waited.reason).toBe("landed");expect(sleeps).toBe(1);expect(notices.filter(line=>line.includes("Waiting for pid 7"))).toHaveLength(1);
 const queued=sibling(env,directory,"s-next",{"lib/a.ts":"export const a=5;\n"});
 const held=await landBatchV1(env.root,batchOf([queued],{noWait:true}),{...stub,running:async()=>[readOf(["lib/a.ts"])],cacheDirectory:env.cache,now:outOfSlot},env.limits);
 expect(held.status).toBe("queued");expect(held.admission).toMatchObject({open:false,waiting:[{id:"pid 7"}]});expect(read(env.root,"lib/a.ts")).toBe("export const a=2;\n");
 const second=mini(join(directory,"second"));
 write(second.root,"lib/a.ts","export const a=1;\n");write(second.root,"lib/b/y.ts","export const y=1;\n");
 const first=sibling(second,join(directory,"second"),"s-one",{"lib/a.ts":"export const a=2;\n"}),next=sibling(second,join(directory,"second"),"s-two",{"lib/b/y.ts":"export const y=2;\n"});
 let renames=0;
 const failed=await landBatchV1(second.root,batchOf([first,next]),{...stub,cacheDirectory:second.cache,now:inSlot,apply:{rename:(from,to)=>{if(to.endsWith("b/y.ts")&&++renames===1)throw Error("disk full");renameSync(from,to);}}},second.limits);
 expect(failed.status).toBe("failed");expect(failed.landed).toEqual([]);expect(failed.reason).toContain("disk full");expect(failed.reason).toContain("1 landed");
 expect(read(second.root,"lib/a.ts")).toBe("export const a=1;\n");expect(read(second.root,"lib/b/y.ts")).toBe("export const y=1;\n");
 expect(read(second.root,"landings.md")).not.toMatch(/## Wave T T1: s-/u);expect(readdirSync(join(second.root,"locks")).filter(name=>name.startsWith("landing.lock."))).toEqual([]);
}));

test("the command lands a batch of stage folders, prints each result and the totals, and refuses a batch without folders",scratch(async directory=>{
 const env=mini(directory),notices:string[]=[],lines:string[]=[];
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/b/y.ts","export const y=1;\n");
 const one=sibling(env,directory,"s-one",{"lib/a.ts":"export const a=2;\n"}),two=sibling(env,directory,"s-two",{"lib/b/y.ts":"export const y=2;\n"});
 const base={directory:env.root,policy:env.limits,notice:(line:string)=>notices.push(line),run:{...stub,cacheDirectory:env.cache,now:inSlot}};
 expect(await runLandCliV1(env.root,["batch",one,two,"--lane","T1","--wave","Wave T"],{},line=>lines.push(line),base)).toBe(0);
 expect(lines.join("\n")).toContain("Batch: 2 of 2 changeset(s) landed together; left out: -");
 expect(read(env.root,"lib/a.ts")).toBe("export const a=2;\n");expect(read(env.root,"lib/b/y.ts")).toBe("export const y=2;\n");
 expect(await runLandCliV1(env.root,["batch"],{},()=>{},base)).toBe(2);
}));


const needs=(stage:string,after:readonly string[])=>{const file=join(stage,"stage.json");writeFileSync(file,JSON.stringify({...JSON.parse(readFileSync(file,"utf8")),after}));};
const danglingImport="import {m} from \"./missing.ts\";\nexport const m2=m;\n";

test("a batch judges each stage on the overlay of the stages before it: a stage that imports a file of an earlier stage lands with it in one gate run, a stage that needs a left-out stage is left out with it, and a stage that names a stage listed after it lands after it",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");
 const one=sibling(env,directory,"s-one",{"lib/n.ts":"export const n=1;\n"}),two=sibling(env,directory,"s-two",{"lib/a.ts":"import {n} from \"./n.ts\";\nexport const a=n;\n"});
 needs(two,["s-one"]);
 const alone=await landRunV1(env.root,request(two,{},"check"),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(alone.status,"judged alone it dangles").toBe("failed");expect(alone.gates.find(row=>row.id==="dangling-imports")!.status).toBe("failed");
 const landed=await landBatchV1(env.root,batchOf([one,two]),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(landed.status,landed.reason).toBe("landed");expect(landed.landed).toEqual(["s-one","s-two"]);expect(landed.left).toEqual([]);
 expect(landed.runs).toEqual([{ids:["s-one","s-two"],passed:true}]);
 expect(read(env.root,"lib/a.ts")).toContain("import {n}");expect(read(env.root,"lib/n.ts")).toBe("export const n=1;\n");
 expect(validator("BatchResult")(landed),JSON.stringify(validator("BatchResult").errors?.[0])).toBe(true);
 const second=join(directory,"b"),other=mini(second);
 write(other.root,"lib/d.ts","export const d=1;\n");
 const bad=sibling(other,second,"s-bad",{"lib/bad.ts":danglingImport}),need=sibling(other,second,"s-need",{"lib/need.ts":"import {m2} from \"./bad.ts\";\nexport const k=m2;\n"}),fine=sibling(other,second,"s-fine",{"lib/d.ts":"export const d=2;\n"});
 needs(need,["s-bad"]);
 const result=await landBatchV1(other.root,batchOf([bad,need,fine]),{...stub,cacheDirectory:other.cache,now:inSlot},other.limits);
 expect(result.status,result.reason).toBe("landed");expect(result.landed).toEqual(["s-fine"]);
 expect(result.left.map(row=>row.id+":"+row.reason)).toEqual(["s-bad:red","s-need:dependency"]);expect(result.left[0]!.detail).toContain("lib/bad.ts");expect(result.left[1]!.detail).toContain("s-bad");
 expect(result.runs.map(row=>row.ids.join("+")+"="+row.passed)).toEqual(["s-bad+s-need+s-fine=false","s-fine=true"]);
 expect(existsSync(join(other.root,"lib/bad.ts"))).toBe(false);expect(read(other.root,"lib/d.ts")).toBe("export const d=2;\n");
 const third=join(directory,"c"),ordered=mini(third);
 write(ordered.root,"lib/e.ts","export const e=1;\n");
 const early=sibling(ordered,third,"s-early",{"lib/e.ts":"export const e=2;\n"}),late=sibling(ordered,third,"s-late",{"lib/f.ts":"export const f=1;\n"});
 needs(early,["s-late"]);
 const sorted=await landBatchV1(ordered.root,batchOf([early,late]),{...stub,cacheDirectory:ordered.cache,now:inSlot},ordered.limits);
 expect(sorted.landed).toEqual(["s-late","s-early"]);expect(sorted.left).toEqual([]);expect(read(ordered.root,"lib/e.ts")).toBe("export const e=2;\n");
 const fourth=join(directory,"d"),cycle=mini(fourth);
 write(cycle.root,"lib/e.ts","export const e=1;\n");
 const ringOne=sibling(cycle,fourth,"s-one",{"lib/e.ts":"export const e=2;\n"}),ringTwo=sibling(cycle,fourth,"s-two",{"lib/f.ts":"export const f=1;\n"}),loose=sibling(cycle,fourth,"s-free",{"lib/g.ts":"export const g=1;\n"});
 needs(ringOne,["s-two"]);needs(ringTwo,["s-one"]);
 const cycled=await landBatchV1(cycle.root,batchOf([ringOne,ringTwo,loose]),{...stub,cacheDirectory:cycle.cache,now:inSlot},cycle.limits);
 expect(cycled.landed).toEqual(["s-free"]);expect(cycled.left.map(row=>row.id+":"+row.reason)).toEqual(["s-one:order","s-two:order"]);expect(cycled.left[0]!.detail).toContain("s-two");
}));

test("a batch leaves out a stage with an invalid or missing stage.json with a typed reason in English and German, and lands the rest",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/b.ts","export const b=1;\n");
 const fine=sibling(env,directory,"s-fine",{"lib/a.ts":"export const a=2;\n"}),broken=sibling(env,directory,"s-broken",{"lib/b.ts":"export const b=2;\n"}),bare=join(directory,"s-bare");
 const file=join(broken,"stage.json");writeFileSync(file,JSON.stringify({...JSON.parse(readFileSync(file,"utf8")),title:"t".repeat(300)}));mkdirSync(bare);
 const english=await landBatchV1(env.root,batchOf([broken,fine,bare]),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(english.status,english.reason).toBe("landed");expect(english.landed).toEqual(["s-fine"]);
 expect(english.left.map(row=>row.id+":"+row.reason)).toEqual(["s-broken:invalid","s-bare:invalid"]);
 expect(english.left[0]!.detail).toContain("is invalid");expect(english.left[1]!.detail).toContain("No staged changeset");
 expect(english.results.map(row=>row.status)).toEqual(["refused","landed","refused"]);
 expect(validator("BatchResult")(english),JSON.stringify(validator("BatchResult").errors?.[0])).toBe(true);
 expect(read(env.root,"lib/b.ts")).toBe("export const b=1;\n");
 const lines:string[]=[];
 write(env.root,"lib/c.ts","export const c=1;\n");
 const next=sibling(env,directory,"s-next",{"lib/c.ts":"export const c=2;\n"});
 const base={directory:env.root,policy:env.limits,notice:()=>{},run:{...stub,cacheDirectory:env.cache,now:inSlot}};
 expect(await runLandCliV1(env.root,["batch",broken,next,"--language=de","--lane","T1","--wave","Wave T"],{},line=>lines.push(line),base)).toBe(0);
 expect(lines.join("\n")).toContain("s-broken: seine stage.json ist ungültig (Der vorbereitete Änderungssatz");expect(lines.join("\n")).toContain("1 von 2");
}));

test("a batch merges stale bases like a single landing, and with --no-rebase leaves a stale stage out",scratch(async directory=>{
 if(spawnSync("git",["--version"]).status!==0)return;
 const env=mini(directory),original=Array.from({length:12},(_,index)=>"line "+index).join("\n")+"\n";
 write(env.root,"lib/a.txt",original);write(env.root,"lib/z.txt","z\n");
 const mine=sibling(env,directory,"s-mine",{"lib/a.txt":original.replace("line 1\n","line 1 mine\n")}),other=sibling(env,directory,"s-other",{"lib/z.txt":"z2\n"});
 write(env.root,"lib/a.txt",original.replace("line 10\n","line 10 theirs\n"));
 const stale=await landBatchV1(env.root,batchOf([mine,other],{rebase:false}),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(stale.landed).toEqual(["s-other"]);expect(stale.left).toMatchObject([{id:"s-mine",reason:"stale"}]);expect(stale.left[0]!.detail).toContain("lib/a.txt");
 const notices:string[]=[],merged=await landBatchV1(env.root,batchOf([mine]),{...stub,cacheDirectory:env.cache,now:inSlot,notice:line=>notices.push(line)},env.limits);
 expect(merged.status,merged.reason).toBe("landed");expect(merged.landed).toEqual(["s-mine"]);
 expect(read(env.root,"lib/a.txt")).toContain("line 1 mine");expect(read(env.root,"lib/a.txt")).toContain("line 10 theirs");expect(notices.some(line=>line.includes("lib/a.txt"))).toBe(true);
}));

type ChainCaseV1=Readonly<{name:string;rebase?:boolean;live:Record<string,string>;watch:readonly string[];stages:readonly Readonly<{id:string;after:readonly string[];files:Record<string,{base:string|null;content:string|null}>}>[];expect:Readonly<{status:Record<string,string>;landed:readonly string[];files:Record<string,string|null>}>}>;
const chainCases=chains.cases as unknown as readonly ChainCaseV1[];
const chainStage=(env:{root:string;limits:LandPolicyV1},directory:string,id:string,after:readonly string[],files:Record<string,{base:string|null;content:string|null}>)=>{
 const stage=join(directory,id),hash=(text:string)=>landHashV1(new TextEncoder().encode(text));
 mkdirSync(stage,{recursive:true});
 writeFileSync(join(stage,"stage.json"),JSON.stringify({version:1,id,lane:"T1",title:"chain",bases:Object.fromEntries(Object.entries(files).map(([path,row])=>[path,row.base===null?null:hash(row.base)])),deletes:Object.entries(files).filter(([,row])=>row.content===null).map(([path])=>path),...after.length?{after}:{}}));
 for(const [path,row] of Object.entries(files)){if(row.content!==null)write(join(stage,"tree"),path,row.content);if(row.base!==null)write(join(stage,"base"),hash(row.base),row.base);}
 return stage;
};

test("a chain of stages that build on each other lands in after order against the outputs of its predecessors, and only a true conflict is refused, equal to the independent composition oracle",scratch(async directory=>{
 const python=spawnSync("python3",["--version"],{encoding:"utf8"});
 let oracle:ChainCaseV1["expect"][]|undefined;
 if(python.status===0){
  const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️chain-compose.py")],{input:JSON.stringify(chains),encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);oracle=JSON.parse(run.stdout);
 }
 for(const [index,row] of chainCases.entries()){
  const folder=join(directory,"case"+index),env=mini(folder);
  for(const [path,content] of Object.entries(row.live))write(env.root,path,content);
  const dirs=row.stages.map(stage=>chainStage(env,folder,stage.id,stage.after,stage.files));
  const result=await landBatchV1(env.root,batchOf(dirs,{rebase:row.rebase===true}),{...stub,cacheDirectory:env.cache,now:inSlot},env.limits);
  const status:Record<string,string>=Object.fromEntries(result.landed.map(id=>[id,"landed"]));
  for(const left of result.left)status[left.id]=left.reason;
  const files=Object.fromEntries(row.watch.map(path=>[path,existsSync(join(env.root,path))?read(env.root,path):null]));
  const actual={status,landed:result.landed,files};
  expect(actual,row.name).toEqual(row.expect);
  if(oracle!==undefined)expect(oracle[index],row.name).toEqual(row.expect);
  expect(validator("BatchResult")(result),row.name).toBe(true);
  if(result.landed.length)expect(result.runs.length,row.name+": one gate run for a chain").toBe(1);
 }
}),stretchedBudgetMillisecondsV1(60_000));

test("the cumulative run of a chain holds the last output of every path, and a chain that creates then deletes a file leaves nothing of it",scratch(async directory=>{
 const env=mini(directory),seen:string[]=[];
 write(env.root,"lib/a.ts","export const a=0;\n");
 const dirs=[chainStage(env,directory,"c3",["c2"],{"lib/a.ts":{base:"export const a=2;\n",content:"export const a=3;\n"}}),chainStage(env,directory,"c1",[],{"lib/a.ts":{base:"export const a=0;\n",content:"export const a=1;\n"},"lib/t.ts":{base:null,content:"export const t=1;\n"}}),chainStage(env,directory,"c2",["c1"],{"lib/a.ts":{base:"export const a=1;\n",content:"export const a=2;\n"},"lib/t.ts":{base:"export const t=1;\n",content:null}})];
 const typecheck:LandFlowPortsV1["typecheck"]=async(overlay,paths)=>{seen.push(paths.slice().sort().join(",")+"="+readFileSync(join(overlay,"lib/a.ts"),"utf8").trim()+";t="+existsSync(join(overlay,"lib/t.ts")));return {passed:true,lines:[]};};
 const landed=await landBatchV1(env.root,batchOf(dirs),{...stub,typecheck,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(landed.status,landed.reason).toBe("landed");expect(landed.landed).toEqual(["c1","c2","c3"]);
 expect(seen).toEqual(["lib/a.ts=export const a=3;;t=false"]);
 expect(read(env.root,"lib/a.ts")).toBe("export const a=3;\n");expect(existsSync(join(env.root,"lib/t.ts"))).toBe(false);
 const union=landChainUnionV1(dirs.map(directory=>landChangesetV1(directory,env.limits)).filter(row=>row.stage.id!=="c2"),"u");
 expect(union.entries.map(entry=>entry.path)).toEqual(["lib/a.ts","lib/t.ts"]);
 const second=landChainUnionV1([landChangesetV1(dirs[1]!,env.limits),landChangesetV1(dirs[2]!,env.limits)],"v");
 expect(second.entries.map(entry=>entry.path+":"+entry.op+":"+(entry.base===null?"new":"base"))).toEqual(["lib/a.ts:write:base"]);expect(second.stage.deletes).toEqual([]);
}));

test("a chain stage whose base is stale against the live tree under the lock is left out with its followers, and the stages before it still land",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.txt","a0\n");write(env.root,"lib/z.txt","z0\n");
 const dirs=[chainStage(env,directory,"c1",[],{"lib/a.txt":{base:"a0\n",content:"a1\n"}}),chainStage(env,directory,"c2",["c1"],{"lib/a.txt":{base:"a1\n",content:"a2\n"}}),chainStage(env,directory,"c3",["c2"],{"lib/z.txt":{base:"z0\n",content:"z1\n"}})];
 const moved:LandFlowPortsV1={...stub,cacheDirectory:env.cache,now:inSlot,notice:line=>{if(line.includes("Judging"))write(env.root,"lib/z.txt","z-moved\n");}};
 const result=await landBatchV1(env.root,batchOf(dirs),moved,env.limits);
 expect(result.landed).toEqual(["c1","c2"]);expect(result.left.map(row=>row.id+":"+row.reason)).toEqual(["c3:stale"]);
 expect(read(env.root,"lib/a.txt")).toBe("a2\n");expect(read(env.root,"lib/z.txt")).toBe("z-moved\n");
}));

test("the order of a batch is the given order except that a stage follows the stages it needs; a cycle is reported and ids outside the batch are ignored",()=>{
 expect(landChainOrderV1(["a","b","c"],[[],[],[]])).toEqual({order:[0,1,2],cyclic:[]});
 expect(landChainOrderV1(["c","b","a"],[["b"],["a"],[]])).toEqual({order:[2,1,0],cyclic:[]});
 expect(landChainOrderV1(["a","b","c","d"],[["c"],[],[],["live-only"]])).toEqual({order:[1,2,0,3],cyclic:[]});
 expect(landChainOrderV1(["a","b","c"],[["b"],["a"],[]])).toEqual({order:[2],cyclic:[0,1]});
});

test("a red gate that names the files of some stages blames the newest stage that wrote each file, and a file that is only a name, a longer path or a line of text blames nobody",()=>{
 const members=[{key:"0",paths:["lib/a/x.ts","lib/shared.ts"]},{key:"1",paths:["lib/b/y.ts","lib/shared.ts"]},{key:"2",paths:["lib/c/z.ts"]}];
 expect(landBlameV1(members,["lib/a/x.ts","lib/shared.ts"])).toEqual({"0":["lib/a/x.ts"],"1":["lib/shared.ts"]});
 expect(landBlameV1(members,["a/x.ts","./b/y.ts","x.ts","other/lib/a/x.ts","lib\\c\\z.ts"])).toEqual({"0":["lib/a/x.ts"],"1":["lib/b/y.ts"],"2":["lib/c/z.ts"]});
 expect(landBlameV1(members,["lib/a/x.ts(3,4): error TS2322","lib/other.ts"])).toEqual({});
});

type BlameCaseV1=Readonly<{name:string;stages:readonly Readonly<{id:string;paths:readonly string[]}>[];reds:readonly Readonly<{file:string;code:string}>[];causes:readonly Readonly<{stage:string;file:string}>[];expect:Readonly<{landed:readonly string[];left:readonly string[];runs:number}>}>;

test("only a failure the batch causes blames a stage: an error the live tree has too in a staged file blames nobody, and a caused error in no staged file is found by halving, equal to the independent oracle",scratch(async directory=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️batch-blame.py")],{input:JSON.stringify(blames),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);const oracle=JSON.parse(run.stdout) as BlameCaseV1["expect"][];
 for(const [index,row] of (blames.cases as readonly BlameCaseV1[]).entries()){
  const folder=join(directory,"case"+index),env=mini(folder),broken=(stage:string)=>`export const broken="${stage}";`;
  const paths=[...new Set(row.stages.flatMap(stage=>stage.paths))];
  for(const path of paths)write(env.root,path,"export const red=0;\n");
  const dirs=row.stages.map(stage=>sibling(env,folder,stage.id,Object.fromEntries(stage.paths.map(path=>[path,"export const red=0;\n"+broken(stage.id)+"\n"]))));
  const typecheck:LandFlowPortsV1["typecheck"]=async(overlay,checked)=>{
   const held=checked.map(path=>readFileSync(join(overlay,path),"utf8")).join(""),reds=row.reds.filter(red=>checked.includes(red.file));
   const rows=[...reds.map(red=>({...red,line:1})),...row.causes.filter(cause=>held.includes(broken(cause.stage))).map(cause=>({file:cause.file,code:"TS2304",line:2}))];
   return rows.length?{passed:false,lines:[...rows.map(found=>typecheckTextV1("en","row.error",{file:found.file,line:found.line,column:1,code:found.code,message:"m"})),typecheckTextV1("en","totals.failed",{errors:rows.length,drift:0,files:checked.length,importers:0,elsewhere:0,seconds:1})],blame:rows.map(found=>found.file)}:{passed:true,lines:[]};
  };
  const typecheckBaseline:NonNullable<LandFlowPortsV1["typecheckBaseline"]>=async request=>request.files.map(file=>{const found=row.reds.filter(red=>red.file===file).map(red=>({code:red.code,message:"m",anchor:"export const red=0;"}));return {file,status:found.length?"failed" as const:"passed" as const,diagnostics:found,cached:false};});
  const result=await landBatchV1(env.root,batchOf(dirs),{...stub,typecheck,typecheckBaseline,cacheDirectory:env.cache,now:inSlot},env.limits);
  const actual={landed:result.landed,left:result.left.map(left=>left.id),runs:result.runs.length};
  expect<unknown>(actual,row.name).toEqual(row.expect);expect(oracle[index],row.name).toEqual(row.expect);
  expect(validator("BatchResult")(result),row.name).toBe(true);
 }
}),stretchedBudgetMillisecondsV1(60_000));

test("a batch whose red gate names the files of the bad stages isolates them in one more gate run and lands the rest, and names the files in both languages",scratch(async directory=>{
 const env=mini(directory),names=["a","b","c","d","e","f"];
 for(const name of names)write(env.root,`lib/${name}.ts`,`export const ${name}=1;\n`);
 const dirs=names.map(name=>sibling(env,directory,"s-"+name,{[`lib/${name}.ts`]:name==="b"||name==="e"?`export const ${name}:number="bad";\n`:`export const ${name}=2;\n`}));
 let calls=0;
 const typecheck:LandFlowPortsV1["typecheck"]=async(overlay,paths)=>{calls++;const bad=paths.filter(path=>readFileSync(join(overlay,path),"utf8").includes("bad"));return bad.length?{passed:false,lines:bad.map(path=>path+"(1,14): error TS2322"),blame:bad}:{passed:true,lines:[]};};
 const result=await landBatchV1(env.root,batchOf(dirs),{...stub,typecheck,cacheDirectory:env.cache,now:inSlot},env.limits);
 expect(result.status,result.reason).toBe("landed");expect(result.landed).toEqual(["s-a","s-c","s-d","s-f"]);
 expect(result.runs.map(row=>row.ids.length+"="+row.passed)).toEqual(["6=false","4=true"]);expect(calls).toBe(2);
 expect(result.left.map(row=>row.id+":"+row.reason)).toEqual(["s-b:red","s-e:red"]);
 expect(result.left[0]!.detail).toContain("lib/b.ts");expect(result.left[1]!.detail).not.toContain("lib/b.ts");
 expect(read(env.root,"lib/b.ts")).toBe("export const b=1;\n");expect(read(env.root,"lib/c.ts")).toBe("export const c=2;\n");
 const german=textV1(texts as never,"batch.detail.named","de",{count:6,gates:"typecheck",files:"lib/b.ts"});
 expect(german).toContain("lib/b.ts");expect(german).toContain("Prüfschritte");
}));

const mulberry=(seed:number)=>()=>{seed=(seed+0x6D2B79F5)|0;let t=Math.imul(seed^(seed>>>15),1|seed);t=(t+Math.imul(t^(t>>>7),61|t))^t;return ((t^(t>>>14))>>>0)/4294967296;};

test("the batch plan equals the independent one-by-one oracle on 400 seeded cases and needs about log2 of the stages in gate runs per left-out stage",async()=>{
 const random=mulberry(204),cases=Array.from({length:400},()=>{
  const count=1+Math.floor(random()*14),keys=Array.from({length:count},(_,index)=>"k"+index),pick=():string=>keys[Math.floor(random()*count)]!;
  const stages=keys.map((key,index)=>({key,after:keys.slice(0,index).filter(()=>random()<0.18)})),poison=Array.from({length:Math.floor(random()*3)},pick),bound=Array.from({length:Math.floor(random()*2)},pick),pairs=Array.from({length:Math.floor(random()*3)},()=>[pick(),pick()]);
  return {stages,poison,pairs,bound};
 });
 const judgeOf=(row:typeof cases[number])=>async(keys:readonly string[]):Promise<LandPlanVerdictV1>=>{const held=new Set(keys);return [...held].some(key=>row.poison.includes(key))||row.pairs.some(pair=>pair.every(key=>held.has(key)))?{passed:false,reason:"red"}:[...held].some(key=>row.bound.includes(key))?{passed:false,reason:"bound-tests"}:{passed:true};};
 const actual=await Promise.all(cases.map(row=>landBatchPlanV1(row.stages as LandPlanStageV1[],judgeOf(row),1000)));
 const python=spawnSync("python3",["--version"],{encoding:"utf8"});
 if(python.status===0){
  const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️batch-plan.py")],{input:JSON.stringify({cases}),encoding:"utf8",maxBuffer:64*1024*1024});
  expect(run.status,run.stderr).toBe(0);
  const expected=JSON.parse(run.stdout) as {kept:string[];left:Record<string,"red"|"bound-tests"|"dependency"|"budget">}[];
  actual.forEach((plan,index)=>{
   expect(plan.kept,"case "+index).toEqual(expected[index]!.kept);
   expect(Object.fromEntries(plan.left.map(row=>[row.key,row.reason])),"case "+index).toEqual(expected[index]!.left);
   for(const row of plan.left.filter(item=>item.reason==="dependency"))expect(cases[index]!.stages.find(stage=>stage.key===row.key)!.after.includes(row.needs!)&&plan.left.some(other=>other.key===row.needs),"case "+index+" names a left-out stage it needs").toBe(true);
  });
 }
 actual.forEach((plan,index)=>{const count=cases[index]!.stages.length,culprits=plan.left.filter(row=>row.reason==="red"||row.reason==="bound-tests").length;expect(plan.runs,"case "+index).toBeLessThanOrEqual((culprits+1)*(1+Math.ceil(Math.log2(Math.max(2,count)))));});
 const keys=Array.from({length:16},(_,index)=>"k"+index),single=await landBatchPlanV1(keys.map(key=>({key,after:[]})),async held=>held.includes("k11")?{passed:false,reason:"red"}:{passed:true},1000);
 expect(single.kept).toEqual(keys.filter(key=>key!=="k11"));expect(single.runs,"one cause of sixteen stages").toBeLessThanOrEqual(6);
});

test("a red run that names the bad stages isolates them in one more run and equals the one-by-one oracle on 200 seeded cases; without names the halving carries the known green prefix so each left-out stage costs at most log2 of the stages in runs",async()=>{
 const random=mulberry(317),cases=Array.from({length:200},()=>{
  const count=2+Math.floor(random()*15),keys=Array.from({length:count},(_,index)=>"k"+index),stages=keys.map((key,index)=>({key,after:keys.slice(0,index).filter(()=>random()<0.2)})),poison=Array.from({length:1+Math.floor(random()*3)},()=>keys[Math.floor(random()*count)]!);
  return {stages,poison,pairs:[] as string[][],bound:[] as string[]};
 });
 const named=(row:typeof cases[number])=>async(held:readonly string[]):Promise<LandPlanVerdictV1>=>{const bad=held.filter(key=>row.poison.includes(key));return bad.length?{passed:false,reason:"red",blame:Object.fromEntries(bad.map(key=>[key,["lib/"+key+".ts"]]))}:{passed:true};};
 const silent=(row:typeof cases[number])=>async(held:readonly string[]):Promise<LandPlanVerdictV1>=>held.some(key=>row.poison.includes(key))?{passed:false,reason:"red"}:{passed:true};
 const blamed=await Promise.all(cases.map(row=>landBatchPlanV1(row.stages as LandPlanStageV1[],named(row),1000))),blind=await Promise.all(cases.map(row=>landBatchPlanV1(row.stages as LandPlanStageV1[],silent(row),1000)));
 const python=spawnSync("python3",["--version"],{encoding:"utf8"});
 if(python.status===0){
  const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️batch-plan.py")],{input:JSON.stringify({cases}),encoding:"utf8",maxBuffer:64*1024*1024});
  expect(run.status,run.stderr).toBe(0);
  const expected=JSON.parse(run.stdout) as {kept:string[];left:Record<string,"red"|"bound-tests"|"dependency"|"budget">}[];
  for(const plans of [blamed,blind])plans.forEach((plan,index)=>{expect(plan.kept,"case "+index).toEqual(expected[index]!.kept);expect(Object.fromEntries(plan.left.map(row=>[row.key,row.reason])),"case "+index).toEqual(expected[index]!.left);});
 }
 blamed.forEach((plan,index)=>{
  const row=cases[index]!,present=row.stages.some(stage=>row.poison.includes(stage.key)),single=row.stages.every(stage=>row.poison.includes(stage.key));
  if(present&&!single)expect(plan.runs,"case "+index+" names every bad stage at once and leaves one good stage").toBeLessThanOrEqual(2);
  for(const left of plan.left.filter(item=>item.reason==="red"&&item.files!==undefined))expect(left.files).toEqual(["lib/"+left.key+".ts"]);
 });
 blind.forEach((plan,index)=>{const count=cases[index]!.stages.length,culprits=plan.left.filter(row=>row.reason==="red").length;expect(plan.runs,"case "+index).toBeLessThanOrEqual(culprits*Math.ceil(Math.log2(Math.max(2,count)))+culprits+1);});
});

test("the batch plan spends at most the declared gate runs: a spent budget keeps the longest prefix known green and leaves the rest out, a run is never repeated, and cancelling stops the search",async()=>{
 const keys=Array.from({length:8},(_,index)=>"k"+index),stages=keys.map(key=>({key,after:[]})),asked:string[]=[],poison=new Set(["k2","k6"]);
 const judge=async(held:readonly string[]):Promise<LandPlanVerdictV1>=>{asked.push(held.join(","));return held.some(key=>poison.has(key))?{passed:false,reason:"red"}:{passed:true};};
 const plan=await landBatchPlanV1(stages,judge,3);
 expect(plan.runs).toBe(3);expect(plan.kept).toEqual(["k0","k1"]);expect(plan.left.map(row=>row.key+":"+row.reason)).toEqual(["k2:budget","k3:budget","k4:budget","k5:budget","k6:budget","k7:budget"]);
 asked.length=0;
 const full=await landBatchPlanV1(stages,judge,100);
 expect(new Set(asked).size,"no run is repeated").toBe(asked.length);expect(full.kept).toEqual(["k0","k1","k3","k4","k5","k7"]);
 let calls=0;
 await expect(landBatchPlanV1(stages,judge,100,()=>{if(++calls>1)throw Error("cancelled");})).rejects.toThrow("cancelled");
});

test("a gate waits a bounded declared time for an idle worker, names what it waits for, ends at once when cancelled, and takes the checkout it runs in as the workspace root",scratch(async directory=>{
 const env=remoteEnv(directory),changeset=landChangesetV1(env.stage,env.limits),rule=env.limits.gates.remote,asked={root:[] as (string|undefined)[]};
 const answer=(busy:()=>boolean,reason="no-idle-machine")=>(async(input:any)=>{asked.root.push(input.environment.SEMIO_WORKSPACE_ROOT);return busy()?{kind:"local",reason,detail:"No other machine has headroom",retryAfterMilliseconds:rule.pollSeconds*1000}:{kind:"done",origin:"g1-m09",exitCode:0,seconds:1,stderr:"",streamed:false,result:{kind:"typecheck",exitCode:0,tail:"clean"}};}) as never;
 const gate={kind:"typecheck" as const,paths:["lib/a.ts"]};
 let busy=4,clock=1000;const sleeps:number[]=[],notices:string[]=[];
 const fleet=landRemoteFleetV1(env.root,{},{offload:answer(()=>busy-->0),now:()=>clock,sleep:async milliseconds=>{sleeps.push(milliseconds);clock+=milliseconds;}},env.limits);
 expect(await fleet({gate,changeset,language:"en",notice:line=>notices.push(line)})).toMatchObject({kind:"verdict",worker:"g1-m09",passed:true});
 expect(sleeps,"the first busy answer queues the ask at once, later ones pause first").toEqual([1,2,3].map(()=>rule.pollSeconds*1000));expect(notices).toHaveLength(4);
 expect(notices[0]).toBe(`typecheck: waiting for an idle fleet worker (0 of at most ${rule.waitSeconds} s; no-idle-machine: No other machine has headroom); Ctrl-C cancels`);
 expect(notices[2]).toContain(`(${2*rule.pollSeconds} of at most`);expect(notices[3]).toBe("typecheck: ran on g1-m09 (1 s)");
 expect(asked.root.every(value=>value===env.root),"no variable: the checkout the command runs in").toBe(true);
 const german:string[]=[];busy=1;
 await fleet({gate,changeset,language:"de",notice:line=>german.push(line)});
 expect(german[0]).toContain("warte auf einen freien Flottenrechner");expect(german.at(-1)).toContain("lief auf g1-m09");
 asked.root.length=0;
 await landRemoteFleetV1(env.root,{SEMIO_WORKSPACE_ROOT:"/declared"},{offload:answer(()=>false)},env.limits)({gate,changeset,language:"en"});
 expect(asked.root).toEqual(["/declared"]);
 clock=0;sleeps.length=0;notices.length=0;
 const always=landRemoteFleetV1(env.root,{},{offload:answer(()=>true,"queue-timeout"),now:()=>clock,sleep:async milliseconds=>{sleeps.push(milliseconds);clock+=milliseconds;}},env.limits);
 expect(await always({gate,changeset,language:"en",notice:line=>notices.push(line)})).toMatchObject({kind:"unavailable",reason:"queue-timeout"});
 expect(sleeps.reduce((sum,value)=>sum+value,0),"bounded by the declared wait").toBeLessThanOrEqual(rule.waitSeconds*1000);
 expect(sleeps.reduce((sum,value)=>sum+value,0)).toBeGreaterThan((rule.waitSeconds-rule.pollSeconds)*1000-1);expect(notices).toHaveLength(sleeps.length+1);
 sleeps.length=0;
 const other=landRemoteFleetV1(env.root,{},{offload:answer(()=>true,"no-endpoint"),now:()=>clock,sleep:async milliseconds=>{sleeps.push(milliseconds);}},env.limits);
 expect(await other({gate,changeset,language:"en"})).toMatchObject({kind:"unavailable",reason:"no-endpoint"});expect(sleeps,"only a busy fleet is waited for").toEqual([]);
 const controller=new AbortController();let given:AbortSignal|undefined;
 const cancelled=landRemoteFleetV1(env.root,{},{offload:answer(()=>true),now:()=>0,sleep:async(_milliseconds,signal)=>{given=signal;controller.abort();throw Error("aborted");}},env.limits);
 expect(await cancelled({gate,changeset,language:"en",signal:controller.signal})).toMatchObject({kind:"unavailable",reason:"cancelled"});expect(given).toBe(controller.signal);
}));

const document=(files:readonly Record<string,unknown>[])=>JSON.stringify({version:1,status:"passed",files},null,2).split("\n");

test("a test file with unmet declared needs is not verified: neither passed nor failed, named with what is missing",()=>{
 const rows=landTestRowsV1({files:[{file:"a.ts",status:"passed"},{file:"n.ts",status:"skipped",error:"rust, memory-headroom",unverified:[{kind:"tool",id:"rust"}]},{file:"f.ts",status:"failed",error:"x",tail:"(fail) t one [3ms]\n(fail) t two"},{file:"b.ts",status:"failed",tail:"must be a real directory, not a symbolic link"}]},policy);
 expect(rows.notVerified).toEqual([{file:"n.ts",missing:"rust, memory-headroom"}]);
 expect(rows.failures.map(row=>[row.file,row.names,row.bound])).toEqual([["f.ts",["t one","t two"],false],["b.ts",[],true]]);
 expect(rows.lines.length).toBe(2);expect(rows.lines.join("\n")).not.toContain("n.ts");
});

test("the test run of the gates runs every file once, ends the wait of a file when the capacity deadline of the gate is spent, reports it and every later file expired with the wait named without starting them, never stops a file that runs long, and keeps not-verified files apart",scratch(async directory=>{
 const calls:string[]=[],run=(async(_root:string,args:readonly string[],_environment:NodeJS.ProcessEnv,write:(line:string)=>void)=>{
  const file=args.at(-1)!;calls.push(file);
  if(file==="stuck.ts"){process.stderr.write("[capacity] waiting 12s for cargo-orchestration: memory pressure is raised\n");return new Promise<number>(()=>{});}
  if(file==="slow.ts"){process.stderr.write("[capacity] waiting 0s for cargo-orchestration\n[capacity] admitted cargo-orchestration: 1 job(s)\n");await new Promise(accept=>setTimeout(accept,120));}
  for(const line of document([file==="n.ts"?{file,status:"skipped",error:"memory-headroom",unverified:[{kind:"condition",id:"memory-headroom"}]}:{file,status:"passed"}]))write(line);
  return 0;
 }) as unknown as NonNullable<Parameters<typeof landTestFilesV1>[1]>["run"];
 const outcome=await landTestFilesV1({overlay:directory,files:["ok.ts","n.ts","slow.ts","stuck.ts","later.ts"]},{run,grantWait:{deadlineMilliseconds:30}});
 expect(calls).toEqual(["ok.ts","n.ts","slow.ts","stuck.ts"]);
 expect(outcome.passed).toBe(false);expect(outcome.failures).toEqual([]);
 expect(outcome.notVerified).toEqual([{file:"n.ts",missing:"memory-headroom"}]);
 expect(outcome.expired?.map(row=>row.file)).toEqual(["stuck.ts","later.ts"]);expect(outcome.expired![0]!.holder).toContain("waiting 12s for cargo-orchestration");
 const only=await landTestFilesV1({overlay:directory,files:["n.ts"]},{run,grantWait:{deadlineMilliseconds:30}});
 expect(only.passed).toBe(true);expect(only.notVerified?.length).toBe(1);
}));

test("not verified files are shown in the gate lines, kept in the result record and written to the landings entry in both languages",scratch(async directory=>{
 for(const language of ["en","de"] as const){
  const env=mini(join(directory,language));
  write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,"lib/🧪️tests/🟦️.ts","x");
  stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
  const result=await landRunV1(env.root,{...request(env.stage,{outage:true}),language},{...stub,tests:async()=>({passed:true,lines:[],notVerified:[{file:"lib/🧪️tests/🟦️.ts",missing:"memory-headroom"}]}),cacheDirectory:env.cache,now:inSlot},env.limits);
  expect(result.status,result.reason).toBe("landed");
  const gate=result.gates.find(row=>row.id==="tests")!;
  expect(gate.status).toBe("passed");expect(gate.notVerified).toEqual(["lib/🧪️tests/🟦️.ts"]);expect(gate.detail.join("\n")).toContain("memory-headroom");
  expect(landResultProblemsV1(result)).toEqual([]);
  expect(read(env.root,"landings.md")).toContain(language==="en"?"tests passed (not verified: lib/🧪️tests/🟦️.ts)":"tests passed (nicht verifiziert: lib/🧪️tests/🟦️.ts)");
 }
}));

test("a law over the tracked files of the checkout is neither refused nor counted verified in an overlay: it is deferred, runs on the live tree after the apply, and a red there rolls the landing back, in both languages",scratch(async directory=>{
 const law="🧰️framework/🔨️modules/⚙️runtime/🧪️tests/🟦️.ts",other="lib/🧪️tests/🟦️.ts";
 for(const language of ["en","de"] as const){
  const env=mini(join(directory,language));
  write(env.root,"lib/a.ts","export const a=1;\n");write(env.root,other,"x");write(env.root,law,"x");
  stageEdit(env,{"lib/a.ts":"export const a=2;\n"});
  const calls:string[]=[],tests=(live:{passed:boolean;lines:string[]})=>async(req:{overlay:string;files:readonly string[]})=>{calls.push(req.overlay===env.root?"live:"+req.files.join(","):"overlay");return req.overlay===env.root?live:{passed:true,lines:[],notVerified:[{file:law,missing:"condition tracked-checkout"},{file:other,missing:"memory-headroom"}]};};
  const green=await landRunV1(env.root,{...request(env.stage,{outage:true}),language},{...stub,tests:tests({passed:true,lines:[]}),cacheDirectory:env.cache,now:inSlot},env.limits);
  expect(green.status,green.reason).toBe("landed");expect(calls).toEqual(["overlay","live:"+law]);
  const gate=green.gates.find(row=>row.id==="tests")!;
  expect(gate.status).toBe("passed");expect(gate.notVerified).toEqual([other]);
  expect(gate.detail.join("\n")).toContain(language==="en"?law+": a law over the tracked files of the checkout":law+": ein Gesetz über die versionierten Dateien des Checkouts");
  expect(gate.detail.join("\n")).toContain(other+": ");
  expect(landResultProblemsV1(green)).toEqual([]);
  rmSync(env.stage,{recursive:true,force:true});stageEdit(env,{"lib/a.ts":"export const a=3;\n"});
  calls.length=0;
  const red=await landRunV1(env.root,{...request(env.stage,{outage:true}),language},{...stub,tests:tests({passed:false,lines:[law+": failed"]}),cacheDirectory:env.cache,now:inSlot},env.limits);
  expect(calls).toEqual(["overlay","live:"+law]);expect(red.status).toBe("failed");expect(read(env.root,"lib/a.ts")).toBe("export const a=2;\n");
 }
}),60000);

const busy=(code:string)=>Object.assign(Error(code),{code});

test("removing an overlay retries a refusal the policy lists, reports the last refusal instead of throwing, and agrees with the Python model",async()=>{
 const cases=[
  {id:"gone at once",attempts:4,codes:["EBUSY"],script:["ok"]},
  {id:"late child leaves",attempts:4,codes:["EBUSY","ENOTEMPTY"],script:["EBUSY","ENOTEMPTY","ok"]},
  {id:"never leaves",attempts:3,codes:["EBUSY"],script:["EBUSY"]},
  {id:"unlisted code",attempts:5,codes:["EBUSY"],script:["EINVAL"]},
  {id:"listed then unlisted",attempts:5,codes:["EBUSY","EPERM"],script:["EPERM","EINVAL"]},
  {id:"single attempt",attempts:1,codes:["EBUSY"],script:["EBUSY"]},
  {id:"leaves on the last attempt",attempts:3,codes:["EBUSY"],script:["EBUSY","EBUSY","ok"]},
  {id:"leaves one attempt too late",attempts:3,codes:["EBUSY"],script:["EBUSY","EBUSY","EBUSY","ok"]}
 ];
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️overlay-removal.py")],{input:JSON.stringify({cases}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as {result:string|null;calls:number;sleeps:number}[];
 expect(model.length).toBe(cases.length);
 for(const [index,row] of cases.entries()){
  let calls=0;const pauses:number[]=[];
  const limits={...policy,overlay:{...policy.overlay,removal:{...policy.overlay.removal,attempts:row.attempts,retryCodes:row.codes}}} as LandPolicyV1;
  const outcome=await landRemoveOverlayV1("overlay",{remove:()=>{const step=row.script[Math.min(calls++,row.script.length-1)]!;if(step!=="ok")throw busy(step);},sleep:async milliseconds=>{pauses.push(milliseconds);}},limits);
  expect({result:outcome??null,calls,sleeps:pauses.length},row.id).toEqual(model[index]!);
  expect(pauses.every(milliseconds=>milliseconds===policy.overlay.removal.retryMilliseconds),row.id).toBe(true);
 }
});

test("a late child that holds the overlay busy never turns a known verdict into a crash: the run reports the leftover in both languages and returns its verdict",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a:number=1;\n");
 stageEdit(env,{"lib/a.ts":"export const a:number=2;\n"});
 const notices:string[]=[];let refusals=0,child=true;
 const held=(path:string)=>{if(!child||!existsSync(path)){rmSync(path,{recursive:true,force:true});return;}refusals++;throw busy("EBUSY");};
 const ports:LandFlowPortsV1={...stub,cacheDirectory:env.cache,now:inSlot,notice:line=>notices.push(line),remove:held,sleep:async()=>{}};
 const red=await landRunV1(env.root,request(env.stage,{outage:true},"check"),{...ports,typecheck:async()=>({passed:false,lines:["lib/a.ts: boom"]})},env.limits);
 expect(red.status).toBe("failed");
 expect(refusals).toBe(env.limits.overlay.removal.attempts);
 expect(notices.filter(line=>line.includes("EBUSY")&&line.includes("overlay")).length).toBe(1);
 child=false;
 const green=await landRunV1(env.root,request(env.stage,{outage:true},"check"),ports,env.limits);
 expect(green.status,JSON.stringify(green.gates)).toBe("checked");
 for(const language of CATALOG_LANGUAGES_V1)expect(textV1(texts as never,"overlay.left",language,{directory:"d",code:"EBUSY"})).toContain("EBUSY");
 expect(readdirSync(join(env.cache,"overlay")).filter(name=>name.endsWith(".lock"))).toEqual([]);
}));

test("an overlay that stays busy before a run refuses that run by name instead of crashing it",scratch(async directory=>{
 const env=mini(directory);
 write(env.root,"lib/a.ts","export const a:number=1;\n");
 stageEdit(env,{"lib/a.ts":"export const a:number=2;\n"});
 const overlay=join(directory,"overlay");mkdirSync(overlay,{recursive:true});
 const changeset=landChangesetV1(env.stage,env.limits);
 const error=await landBuildOverlayV1(env.root,overlay,changeset,{remove:()=>{throw busy("EBUSY");},sleep:async()=>{}},env.limits).then(()=>undefined,failure=>failure as Error&{key?:string;code?:string;values?:Record<string,unknown>});
 expect(error?.key).toBe("land.overlay.stuck");expect(error?.code).toBe("refused");expect(error?.values).toEqual({directory:overlay,code:"EBUSY"});
}));

import {createHash as digestOfV1} from "node:crypto";
import {checkoutDeviceOfV1 as landDeviceOfV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";
test("the overlays of a checkout sit on the device of the checkout so they are clones, a parent on another device is refused whatever volume it is, and the host store volume is never chosen",scratch(directory=>{
 const hash=digestOfV1("sha256").update("/r").digest("hex").slice(0,4),devices:Record<string,number>={"/r":1,"/h/.l":2,"/.l":1};
 const deviceOf=(path:string)=>devices[path];
 expect(landOverlayBaseV1("/r",{},"/h",deviceOf)).toBe(join("/.l",hash));
 expect(landOverlayBaseV1("/r",{},"/h",()=>1)).toBe(join("/h",".l",hash));
 expect(landOverlayBaseV1("/r",{},"/h",()=>undefined)).toBe(join("/h",".l",hash));
 expect(landOverlayBaseV1("/r",{SEMIO_LAND_VOLUME:"/h/.cache/semio/cas"},"/h",()=>1)).toBe(join("/h",".l",hash));
 expect(landOverlayBaseV1("/r",{SEMIO_LAND_CACHE:"/x"},"/h",deviceOf).startsWith(join("/x","o"))).toBe(true);
 const root=join(directory,"checkout"),home=join(directory,"home");mkdirSync(root);mkdirSync(home);
 const real=landOverlayBaseV1(root,{},home);
 expect(dirname(real)).toBe(join(home,".l"));
 expect(landDeviceOfV1(join(home,".l"))).toBe(landDeviceOfV1(root));
 expect(landDeviceOfV1(join(home,"missing","deeper"))).toBe(landDeviceOfV1(home));
}));

test("the overlay mirror holds the receipt and the backing record of a cache partition as physical single-link files and links the rest, because the storage laws observe both without following links and no overlay write may reach the live record",scratch(directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay");
 write(live,"b/l/image.json","{\"version\":1}");write(live,"b/l/fixed.dir","record");write(live,"b/l/other.dir","image");write(live,"b/c/queue.sqlite","queue");
 landMirrorDirectoriesV1(live,overlay,3,policy.overlay.materialized);
 const receipt=lstatSync(join(overlay,"b/l/image.json"));
 expect(receipt.isFile()&&!receipt.isSymbolicLink()&&receipt.nlink===1).toBe(true);
 expect(read(overlay,"b/l/image.json")).toBe("{\"version\":1}");
 const observed=spawnSync("python3",["-I","-c","import os,stat,sys\nfor name in sys.argv[1:]:\n s=os.lstat(name); print(int(stat.S_ISREG(s.st_mode)),s.st_nlink)",join(overlay,"b/l/fixed.dir"),join(overlay,"b/l/image.json")],{encoding:"utf8"});
 expect(observed.stdout).toBe("1 1\n1 1\n");
 writeFileSync(join(overlay,"b/l/fixed.dir"),"overlay");
 expect(read(live,"b/l/fixed.dir")).toBe("record");
 expect(lstatSync(join(overlay,"b/l/other.dir")).isSymbolicLink()).toBe(true);
 expect(lstatSync(join(overlay,"b/c/queue.sqlite")).isSymbolicLink()).toBe(true);
 write(live,"b/l/image.json","{\"version\":2}");
 landMirrorDirectoriesV1(live,overlay,3,policy.overlay.materialized);
 expect(read(overlay,"b/l/image.json")).toBe("{\"version\":2}");
 expect(read(live,"b/l/image.json")).toBe("{\"version\":2}");
}));

test("binding builds the overlay's node_modules under a fresh name and swaps it in, so the links of the shared generation are byte for byte what a Python oracle read before, and a folder of the overlay that is a link into the live tree is refused",scratch(directory=>{
 const live=join(directory,"live"),overlay=join(directory,"overlay"),generation=join(directory,"generation");
 write(live,"🧰️framework/pkg/package.json","{}");write(overlay,"🧰️framework/pkg/package.json","{}");write(generation,"node_modules/third/index.js","");
 mkdirSync(join(generation,"node_modules/@scope"),{recursive:true});symlinkSync(join(live,"🧰️framework/pkg"),join(generation,"node_modules/@scope/pkg"),"junction");
 symlinkSync(join(generation,"node_modules"),join(live,"node_modules"),"junction");symlinkSync(join(generation,"node_modules"),join(overlay,"node_modules"),"junction");
 const oracle=()=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️generation-links.py"),join(generation,"node_modules")],{encoding:"utf8"});expect(run.status).toBe(0);return JSON.parse(run.stdout) as Record<string,string>;};
 const before=oracle();
 landBindDependenciesV1(live,overlay,readLandPolicyV1());landBindDependenciesV1(live,overlay,readLandPolicyV1());
 expect(oracle()).toEqual(before);
 expect(Object.values(oracle()).some(target=>target.startsWith(overlay))).toBe(false);
 expect(readdirSync(overlay).filter(name=>name.includes(".tmp")||name.endsWith(".old"))).toEqual([]);
 expect(realpathSync(join(overlay,"node_modules/@scope/pkg"))).toBe(realpathSync(join(overlay,"🧰️framework/pkg")));
 write(live,"hub/package.json","{}");symlinkSync(join(generation,"node_modules"),join(live,"hub/node_modules"),"junction");
 symlinkSync(join(live,"hub"),join(overlay,"hub"),"junction");
 expect(()=>landBindDependenciesV1(live,overlay,readLandPolicyV1(),"hub")).toThrow("overlay-dependency-folder-escapes-its-overlay");
 expect(lstatSync(join(live,"hub/node_modules")).isSymbolicLink()).toBe(true);
 expect(oracle()).toEqual(before);
}));
