/** ✋️ A held landing applies nothing until it is released, repeats on release only what the live tree changed, and a dry-run or held batch applies nothing. */
import {landEmptySuiteTablesV1} from "../../🧪️tests/🗂️suite-tables/🟦️.ts";
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import journalPolicy from "../../../📜️change-journal/🔣️.json" with {type:"json"};
import {journalReadV1} from "../../../📜️change-journal/🟦️.ts";
import {landArgumentsV1,landCheckoutV1,readLandPolicyV1,validateLandDocumentV1,type LandPolicyV1} from "../../🟦️.ts";
import {landBatchV1} from "../../🧺️batch/🟦️.ts";
import {landRunV1,type LandFlowPortsV1} from "../../🧭️flow/🟦️.ts";
import {runLandCliV1} from "../../⌨️command/🟦️.ts";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {landHeldV1,landHoldBlindV1,landHoldStepV1,landReleaseV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const checkout=resolve(import.meta.dir,"../../../../../../../../.."),policy=readLandPolicyV1();
const write=(root:string,file:string,text:string)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);};
const options=(words:readonly string[])=>({...landArgumentsV1(words),lane:"T1",wave:"Wave T"});
const live=(root:string)=>readFileSync(join(root,"lib/a.ts"),"utf8");
const OLD="import {b} from \"./b.ts\";\nexport const a=b;\n",NEW="import {b} from \"./b.ts\";\nexport const a=b+1;\n";

function environment(){
 const directory=mkdtempSync(join(tmpdir(),"hold-")),root=join(directory,"live"),stage=join(directory,"stage"),cache=join(directory,"cache"),store=join(directory,"store");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{types:[]}}));
 write(root,"package.json","{}");
 write(root,"landings.md","# landings\n");
 write(root,"lib/a.ts",OLD);write(root,"lib/b.ts","export const b=1;\n");
 symlinkSync(join(checkout,"node_modules"),join(root,"node_modules"),"junction");
 const segment=join(store,...journalPolicy.store.directory,"peer",journalPolicy.journal.segmentsDirectory,"000000000001"+journalPolicy.journal.extension);
 write(dirname(segment),"000000000001"+journalPolicy.journal.extension,"");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,retain:false,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules",...landEmptySuiteTablesV1(root)]},hold:{maximumMinutes:1,pollMilliseconds:1,noticeMinutes:1}} as unknown as LandPolicyV1;
 landCheckoutV1(root,stage,["lib/a.ts"],{lane:"T1",title:"Held"},root,limits);
 write(join(stage,"tree"),"lib/a.ts",NEW);
 const runs={typecheck:0};
 const ports:LandFlowPortsV1={cacheDirectory:cache,running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>{runs.typecheck++;return {passed:true,lines:[]};},tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
 const journal=async()=>{await storeGateV1.settle(store);return {store,cursor:journalReadV1(store,undefined).cursor};};
 return {directory,root,stage,cache,limits,ports,runs,journal,id:"stage"};
}
type Env=ReturnType<typeof environment>;
const held=async(env:Env,flags:readonly string[],ports:Partial<LandFlowPortsV1>={})=>await landRunV1(env.root,{mode:"land",directory:env.stage,options:options(["x",...flags]),language:"en",environment:{}},{...env.ports,...ports},env.limits);
const releasing=(env:Env,during:()=>void=()=>{}):NonNullable<LandFlowPortsV1["sleep"]>=>{let done=false;return async()=>{if(done||landHeldV1(env.cache,env.id,Date.now())===undefined)return;done=true;during();landReleaseV1(env.cache,env.id,Date.now());};};
const using=async(work:(env:Env)=>Promise<void>)=>{const env=environment();try{await work(env);}finally{rmSync(env.directory,{recursive:true,force:true});}};

test("the hold decisions agree with the language-agnostic table and the independent Python reading",()=>{
 expect(fixture.steps.map(row=>landHoldStepV1({...row,released:row.released??undefined}))).toEqual(fixture.steps.map(row=>row.step as ReturnType<typeof landHoldStepV1>));
 expect(fixture.journals.map(row=>landHoldBlindV1(row.journal===null?undefined:{store:"s",cursor:Object.fromEntries(Object.entries(row.journal).map(([origin,segment])=>[origin,{segment:segment as number,offset:0}]))},()=>row.open,file=>row.segments.some(name=>file.replaceAll("\\","/").endsWith(name.split("/")[0]+"/"+journalPolicy.journal.segmentsDirectory+"/"+name.split("/")[1]!.padStart(12,"0")+journalPolicy.journal.extension))))).toEqual(fixture.journals.map(row=>row.blind));
 const python=testPythonV1();
 if(python===null)throw Error("A Python 3 interpreter is required for the independent implementation");
 const run=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual({steps:fixture.steps.map(row=>row.step),blind:fixture.journals.map(row=>row.blind)});
});

test("--hold runs the gates, answers held and applies nothing",()=>using(async env=>{
 const result=await held(env,["--hold"]);
 expect(result.status).toBe("held");
 expect(validateLandDocumentV1("Result",result)).toEqual([]);
 expect(live(env.root)).toBe(OLD);
}));

test("a released landing applies, and repeats no gate when nothing it depends on changed",()=>using(async env=>{
 const result=await held(env,["--await-release"],{journalMark:env.journal,sleep:releasing(env)});
 expect(result.status).toBe("landed");
 expect(live(env.root)).toBe(NEW);
 expect(env.runs.typecheck).toBe(1);
}));

test("a released landing checks again what the live tree changed while it was held, and refuses when that fails",()=>using(async env=>{
 const result=await held(env,["--await-release"],{journalMark:env.journal,typecheck:async()=>++env.runs.typecheck===1?{passed:true,lines:[]}:{passed:false,lines:["lib/a.ts: broken"]},sleep:releasing(env,()=>write(env.root,"lib/b.ts","export const b=\"moved\";\n"))});
 expect(result.status).toBe("failed");
 expect(env.runs.typecheck).toBe(2);
 expect(live(env.root)).toBe(OLD);
}));

test("without a change journal every gate runs again on release",()=>using(async env=>{
 const result=await held(env,["--await-release"],{journalMark:async()=>undefined,sleep:releasing(env)});
 expect(result.status).toBe("landed");
 expect(env.runs.typecheck).toBe(2);
}));

test("a hold nobody releases ends held after the declared maximum, and nothing can release it then",()=>using(async env=>{
 let clock=Date.now();
 const result=await held(env,["--await-release"],{journalMark:env.journal,now:()=>clock,sleep:async()=>{clock+=61_000;}});
 expect(result.status).toBe("held");
 expect(live(env.root)).toBe(OLD);
 expect(()=>landReleaseV1(env.cache,env.id,clock)).toThrow();
}));

for(const [flag,status] of [["--hold","held"],["--dry-run","checked"]] as const)test("a batch with "+flag+" applies nothing and answers "+status,()=>using(async env=>{
 const result=await landBatchV1(env.root,{directories:[env.stage],template:{options:options(["x",flag]),language:"en",environment:{}}},env.ports,env.limits);
 expect(result.status).toBe(status);
 expect(result.results.map(row=>row.status)).toEqual([status]);
 expect(result.landed).toEqual([]);
 expect(validateLandDocumentV1("BatchResult",result)).toEqual([]);
 expect(live(env.root)).toBe(OLD);
}));

test("the command exits 4 for a held landing and a held batch in both languages, and refuses a release nobody waits for and an await that could not be rechecked",()=>using(async env=>{
 const cli=async(words:readonly string[])=>{const lines:string[]=[];return {code:await runLandCliV1(env.root,words,{},line=>lines.push(line),{run:env.ports,policy:env.limits,notice:line=>lines.push(line)}),text:lines.join("\n")};};
 for(const [language,word] of [["en","Held"],["de","Zurückgehalten"]] as const){
  for(const words of [[env.stage],["batch",env.stage]]){
   const run=await cli([...words,"--hold","--language="+language]);
   expect(run.code).toBe(4);
   expect(run.text).toContain(word);
  }
  expect((await cli(["release","nobody","--language="+language])).code).toBe(2);
  expect((await cli(["batch",env.stage,"--await-release","--language="+language])).code).toBe(2);
 }
 expect(live(env.root)).toBe(OLD);
}));
