/** 🛟️ Contract: a baseline that did not complete (a timeout, a lost worker, a cut result) is an unverified outcome of the host, never evidence that the stage caused a red and never a pass. It is measured once more within a declared budget; when it stays lost, the gate is `unverified` with the reason `baseline` (the train retries it without a restage), while a red proven new beside it still refuses the stage. A language-agnostic table and an independent Python model give the same verdicts as the rules.
 * @see ../../🧬️schema/🔣️.json */
import {landEmptySuiteTablesV1} from "../../../🧪️tests/🗂️suite-tables/🟦️.ts";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {renderTypecheckResultV1} from "../../../../🔬️typecheck/🟦️.ts";
import {refuseTypecheckV1} from "../../../../🔬️typecheck/📖️texts/🟦️.ts";
import {landCompilerAbortedV1} from "../../../🔬️gates/🟦️.ts";
import policy from "../../../🔣️.json" with {type:"json"};
import {landArgumentsV1,landCheckoutV1,type LandPolicyV1} from "../../../🟦️.ts";
import {landRetryLaterV1} from "../../../⌨️command/🟦️.ts";
import {landRunV1,type LandFlowPortsV1} from "../../../🧭️flow/🟦️.ts";
import {LAND_BASELINE_POLICY_V1,landBaselineAgainV1,landBaselineClassifyV1,landBaselineLedgerPathV1,type LandBaselineStatusV1,type LandBaselineVerdictV1} from "../../🟦️.ts";
import landSchema from "../../../🧬️schema/🔣️.json";
import schema from "../../🧬️schema/🔣️.json";
import {landTypecheckBaselineV1,landTypecheckClassifyV1,type LandTypecheckKnownV1,type LandTypecheckRunV1,type LandTypecheckVerdictV1} from "../../🔬️typecheck/🟦️.ts";
import fixture from "./🔣️.json";

const here=import.meta.dir,python=testPythonV1(),NOW=1_800_000_000_000,inSlot=()=>new Date(2026,10,27,12,3,0).getTime();
const checkout=(()=>{let directory=here;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const ajv=new Ajv({strict:false,allowUnionTypes:true}),compile=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`});
const compileLand=(name:string)=>ajv.compile({$schema:landSchema.$schema,definitions:landSchema.definitions,$ref:`#/definitions/${name}`});
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-unverified-")),saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{await run(directory);}finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(directory,{recursive:true,force:true});}
};
const A0="export const a:number=1;\nexport function f(){\n return 1;\n}\n",B0="import {a} from \"./a.ts\";\nexport const b=a;\n";
const mini=(directory:string)=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");write(root,"landings.md","# landings\n");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules",...landEmptySuiteTablesV1(root)]}} as unknown as LandPolicyV1;
 write(root,"lib/a.ts",A0);write(root,"lib/b.ts",B0);
 return {root,limits,cache,stage};
};
const stub:LandFlowPortsV1={running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
const request=(stage:string,language:"en"|"de"="en")=>({mode:"check" as const,directory:stage,id:undefined,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",outage:true},language,environment:{} as NodeJS.ProcessEnv});
type Row={file:string;code:string;message:string};
const render=(rows:readonly Row[],language:"en"|"de"="en"):string[]=>renderTypecheckResultV1({version:1,status:rows.length?"failed":"passed",seconds:1,files:2,importers:1,truncated:false,errors:rows.length,elsewhere:0,drift:[],diagnostics:rows.map(row=>({line:3,column:1,checked:true,...row}))} as never,language).split("\n");
const RED:Row={file:"lib/b.ts",code:"TS2741",message:"Property 'finalLinks' is missing."};
const timeout=()=>Object.assign(Error("compiler.timeout: no result within 600 s"),{code:"timeout"});
type Attempt="timeout"|"red"|"green";
const live=(attempts:readonly Attempt[],calls:string[]):LandTypecheckRunV1=>async request=>{
 const answer=attempts[Math.min(calls.length,attempts.length-1)]!;calls.push(request.files.join(","));
 if(answer==="timeout")throw timeout();
 return answer==="red"?{passed:false,lines:render([RED],request.language)}:{passed:true,lines:render([],request.language)};
};
const typecheckGate=async(directory:string,attempts:readonly Attempt[],language:"en"|"de"="en",overlay:readonly Row[]=[RED])=>{
 const env=mini(directory),calls:string[]=[];
 landCheckoutV1(env.root,env.stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},env.root,env.limits);write(join(env.stage,"tree"),"lib/a.ts",A0.replace("return 1","return 2"));
 const typecheckBaseline=landTypecheckBaselineV1({root:env.root,run:live(attempts,calls),now:()=>NOW});
 const result=await landRunV1(env.root,request(env.stage,language),{...stub,typecheck:async()=>({passed:false,lines:render(overlay,language)}),typecheckBaseline,cacheDirectory:env.cache,now:inSlot},env.limits);
 const gate=result.gates.find(row=>row.id==="typecheck")!;
 return {result,gate,calls,text:gate.detail.join("\n")};
};

test("the table of the unverified rules satisfies the closed schema and the rules and the independent Python model agree",()=>{
 for(const row of fixture.classify)expect(compile("UnverifiedClassifyCase")(row),row.name).toBe(true);
 for(const row of fixture.typecheck)expect(compile("UnverifiedTypecheckCase")(row),row.name).toBe(true);
 for(const row of fixture.again)expect(compile("AgainCase")(row),row.name).toBe(true);
 for(const row of fixture.compilerFailure)expect(compile("CompilerFailureCase")(row),row.name).toBe(true);
 expect(fixture.compilerFailure.map(row=>landCompilerAbortedV1({name:row.failure.name,code:row.failure.code,key:row.failure.key,values:{reason:row.failure.reason}},row.cancelled))).toEqual(fixture.compilerFailure.map(row=>row.unverified));
 expect(compile("UnverifiedClassifyCase")({...fixture.classify[0],verdict:"maybe"})).toBe(false);
 expect(compile("AgainCase")({...fixture.again[0],asked:0})).toBe(false);
 expect(LAND_BASELINE_POLICY_V1.unverifiedRetries).toBe(1);expect(LAND_BASELINE_POLICY_V1.unverifiedRetryBudgetMilliseconds).toBe(900000);
 expect(fixture.classify.map(row=>landBaselineClassifyV1({names:row.names,live:row.live as {status:LandBaselineStatusV1;names:string[]}}).verdict)).toEqual(fixture.classify.map(row=>row.verdict as LandBaselineVerdictV1));
 expect(fixture.typecheck.map(row=>{
  const known:Record<string,readonly LandTypecheckKnownV1[]|null>={},open:string[]=[];
  for(const [file,answer] of Object.entries(row.live)){known[file]=Array.isArray(answer)?answer.map(item=>({code:item.code,message:"m",anchor:item.anchor})):null;if(answer==="unverified")open.push(file);}
  return landTypecheckClassifyV1({rows:row.rows.map(item=>({...item,message:"m"})),live:known,unverified:open});
 })).toEqual(fixture.typecheck.map(row=>row.verdicts as LandTypecheckVerdictV1[]));
 expect(python,"python3 is required for the independent model").toBeTruthy();
 const run=spawnSync(python!,["-I",join(here,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual({classify:fixture.classify.map(row=>row.verdict),typecheck:fixture.typecheck.map(row=>({verdicts:row.verdicts,outcome:row.outcome})),again:fixture.again.map(row=>({asked:row.asked,final:row.final})),compilerFailure:fixture.compilerFailure.map(row=>row.unverified)});
});

test("an unverified measurement is repeated within the budget by the one retry rule, as the table says",async()=>{
 for(const row of fixture.again){
  let clock=0,asked=0;
  const measure=async(files:readonly string[]):Promise<ReadonlyMap<string,{status:string}>>=>{const answer=row.answers[Math.min(asked,row.answers.length-1)]!;asked++;if(asked===1)clock+=row.firstMilliseconds;return new Map(files.map(file=>[file,{status:answer}]));};
  const done=await landBaselineAgainV1({files:["x"],measure,now:()=>clock,policy:{...LAND_BASELINE_POLICY_V1,unverifiedRetries:row.retries,unverifiedRetryBudgetMilliseconds:row.budgetMilliseconds}});
  expect(asked,row.name).toBe(row.asked);expect(done.get("x")!.status,row.name).toBe(row.final);
 }
 const controller=new AbortController();controller.abort();let count=0;
 await landBaselineAgainV1({files:["x"],measure:async files=>{count++;return new Map(files.map(file=>[file,{status:"unverified"}]));},now:()=>0,signal:controller.signal});
 expect(count).toBe(1);
});

test("a type check whose live baseline times out twice leaves the gate unverified with the reason baseline, which the train retries without a restage, in both languages",scratch(async directory=>{
 const first=await typecheckGate(directory,["timeout"]);
 expect(first.calls).toEqual(["lib/b.ts","lib/b.ts"]);
 expect(first.gate.status).toBe("unverified");expect(first.gate.reason).toBe("baseline");expect(first.result.status).toBe("failed");expect(landRetryLaterV1(first.result)).toBe(true);
 expect(first.gate.verdict).toBe("unverified");expect(first.gate.cause).toBe("baseline");expect(first.result.refusal).toBe("infrastructure");expect(first.result.causes).toEqual(["baseline"]);expect(compileLand("Result")(first.result)).toBe(true);
 expect(first.text).toContain("lib/b.ts");expect(first.text).toContain("the baseline of the live tree did not complete");expect(first.text).toContain("compiler.timeout");expect(first.text).toContain("this is not a verdict on the change");expect(first.text).not.toContain("caused by this stage");
 expect(existsSync(join(dirname(landBaselineLedgerPathV1(join(directory,"live"))),LAND_BASELINE_POLICY_V1.typecheckVerdictsFile))).toBe(false);
 const german=await typecheckGate(join(directory,"de"),["timeout"],"de");
 expect(german.gate.status).toBe("unverified");expect(german.text).toContain("die Referenzmessung des Live-Baums wurde nicht abgeschlossen");
}));

test("a live timeout that the second attempt survives is judged as usual: the live red excuses the error, a green live tree refuses it as the stage's",scratch(async directory=>{
 const excused=await typecheckGate(directory,["timeout","red"]);
 expect(excused.gate.verdict).toBe("live-red");expect(excused.result.refusal).toBeUndefined();expect(compileLand("Result")(excused.result)).toBe(true);
 expect(excused.calls.length).toBe(2);expect(excused.gate.status).toBe("passed");expect(landRetryLaterV1(excused.result)).toBe(false);expect(excused.text).toContain("type error(s) on the live tree too");
 const caused=await typecheckGate(join(directory,"c"),["timeout","green"]);
 expect(caused.gate.verdict).toBe("caused");expect(caused.result.refusal).toBe("caused");expect(caused.result.causes).toBeUndefined();expect(compileLand("Result")(caused.result)).toBe(true);
 expect(caused.gate.status).toBe("failed");expect(caused.gate.reason).toBeUndefined();expect(landRetryLaterV1(caused.result)).toBe(false);expect(caused.text).toContain("not on the live tree: caused by this stage");
}));

test("an error proven new beside a lost live measurement still refuses the stage as caused, never as unverified",scratch(async directory=>{
 const env=mini(directory),calls:string[]=[],other:Row={file:"lib/new.ts",code:"TS2322",message:"Type 'string' is not assignable to type 'number'."};
 landCheckoutV1(env.root,env.stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},env.root,env.limits);write(join(env.stage,"tree"),"lib/a.ts",A0.replace("return 1","return 2"));
 const run:LandTypecheckRunV1=async request=>{calls.push(request.files.join(","));if(request.files.includes("lib/b.ts"))throw timeout();return {passed:true,lines:render([],request.language)};};
 const typecheckBaseline=landTypecheckBaselineV1({root:env.root,run,now:()=>NOW});
 const result=await landRunV1(env.root,request(env.stage),{...stub,typecheck:async()=>({passed:false,lines:render([RED,other])}),typecheckBaseline,cacheDirectory:env.cache,now:inSlot},env.limits),gate=result.gates.find(row=>row.id==="typecheck")!;
 expect(gate.status).toBe("failed");expect(landRetryLaterV1(result)).toBe(false);
 expect(gate.detail.join("\n")).toContain("so the error counts as caused by this stage");expect(gate.detail.join("\n")).toContain("the baseline of the live tree did not complete");
}));

test("every gate has one typed verdict and a landing whose only failures are unverified is an infrastructure refusal with its causes, while one proven failure keeps it caused",scratch(async directory=>{
 const run=async(name:string,ports:Partial<LandFlowPortsV1>)=>{
  const env=mini(join(directory,name));write(env.root,"lib/🧪️tests/🟦️.ts","test one\n");
  landCheckoutV1(env.root,env.stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},env.root,env.limits);write(join(env.stage,"tree"),"lib/a.ts",A0.replace("return 1","return 2"));
  const result=await landRunV1(env.root,request(env.stage),{...stub,cacheDirectory:env.cache,now:inSlot,...ports},env.limits);
  expect(compileLand("Result")(result),name).toBe(true);
  return result;
 };
 const host=await run("host",{typecheck:async()=>{throw timeout();}});
 expect(host.gates.find(row=>row.id==="typecheck")).toMatchObject({status:"unverified",verdict:"unverified",cause:"host"});expect(host.refusal).toBe("infrastructure");expect(host.causes).toEqual(["host"]);expect(landRetryLaterV1(host)).toBe(true);
 const fleet=await run("fleet",{typecheck:async()=>{throw timeout();},remote:async()=>({kind:"unavailable",reason:"infrastructure",detail:"Content store answered 503"})});
 expect(fleet.gates.find(row=>row.id==="typecheck")).toMatchObject({verdict:"unverified",cause:"fleet"});expect(fleet.refusal).toBe("infrastructure");expect(fleet.causes).toEqual(["fleet"]);
 const both=await run("both",{typecheck:async()=>{throw timeout();},tests:async()=>({passed:false,lines:[],failures:[],expired:[{file:"lib/🧪️tests/🟦️.ts",holder:"waiting"}]})});
 expect(both.refusal).toBe("infrastructure");expect(both.causes).toEqual(["capacity","host"]);
 const proven=await run("proven",{typecheck:async()=>({passed:false,lines:["lib/a.ts(1,1): error TS2322: x"]}),tests:async()=>({passed:true,lines:[]})});
 expect(proven.gates.find(row=>row.id==="typecheck")).toMatchObject({status:"failed",verdict:"caused"});expect(proven.refusal).toBe("caused");expect(proven.causes).toBeUndefined();
 const green=await run("green",{});
 expect(green.status).toBe("checked");expect(green.refusal).toBeUndefined();expect(green.gates.filter(row=>row.status==="passed").every(row=>row.verdict==="passed")).toBe(true);expect(green.gates.filter(row=>row.status==="skipped").every(row=>row.verdict===undefined)).toBe(true);
}));

test("a type check of the stage that the host aborted is an unverified gate with the cause host, which the train retries without a restage, while every other compiler failure stays the stage's",scratch(async directory=>{
 const run=async(name:string,error:()=>unknown)=>{
  const env=mini(join(directory,name));
  landCheckoutV1(env.root,env.stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},env.root,env.limits);write(join(env.stage,"tree"),"lib/a.ts",A0.replace("return 1","return 2"));
  const result=await landRunV1(env.root,request(env.stage),{...stub,typecheck:async()=>{throw error();},cacheDirectory:env.cache,now:inSlot},env.limits);
  expect(compileLand("Result")(result),name).toBe(true);
  return {result,gate:result.gates.find(row=>row.id==="typecheck")!};
 };
 const aborted=await run("aborted",()=>refuseTypecheckV1("failed","compiler.failed",{reason:"The operation was aborted"}));
 expect(aborted.gate).toMatchObject({status:"unverified",verdict:"unverified",cause:"host"});expect(aborted.result.refusal).toBe("infrastructure");expect(aborted.result.causes).toEqual(["host"]);expect(landRetryLaterV1(aborted.result)).toBe(true);
 expect(aborted.gate.detail.join("\n")).toContain("The operation was aborted");expect(aborted.gate.detail.join("\n")).toContain("typecheck.compiler.failed");
 const exited=await run("exited",()=>refuseTypecheckV1("failed","compiler.failed",{reason:"exit 2"}));
 expect(exited.gate).toMatchObject({status:"failed",verdict:"caused"});expect(exited.result.refusal).toBe("caused");expect(landRetryLaterV1(exited.result)).toBe(false);
}));
