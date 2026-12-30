import ownershipCases from "./native-table-ownership.json" with {type:"json"};
import nativePathRefusals from "./native-path-refusals.json" with {type:"json"};
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createTestFileCapacityV1,prepareTestFileCapacityV1,type TestFileCapacityPortsV1} from "../🛂️capacity/🟦️.ts";
import {readHostEstimateStoreV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import hostSchema from "../../🏡️resident/🧬️schema/🔣️.json" with {type:"json"};

import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,dirname,join,posix as unix,relative,resolve,sep} from "node:path";
import {MACHINE_STATE_PROTOCOL_V1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {testFileChildEnvironmentV1} from "../🏃️run/🟦️.ts";
import {CATALOG_LANGUAGES_V1,placeholdersV1,textV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {discoverProcessTestFilesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts";
import {requireTestToolV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import sharedTexts from "../📖️texts/🔣️.json" with {type:"json"};
import ownTexts from "../📖️texts/🕳️no-test/🔣️.json" with {type:"json"};
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};
import liveTablePolicy from "./native-table-policy.json" with {type:"json"};
import nativePhasePlans from "./🧾️cad-native-phase-plan.json" with {type:"json"};
import catalogue from "../../⚙️operations/🔣️catalog.json" with {type:"json"};
import {testFileRoutesAtLevelV1,testFileCaseArgumentsV1,testFileCaseCountsV1,testFileLevelV1,readTestFilePolicyV1,readTestFileTablesV1,renderTestFilePlanV1,renderTestFileResultV1,resolveTestFilesV1,testFileResolutionRootV1,routeTestFilesV1,testFileArgumentsV1,testFileBunCountsV1,testFileDeclaresTestsV1,testFileRanNothingV1,testFileEnvelopeArgumentsV1,testFileOptionNamesV1,testFileOracleArgumentsV1,testFileOracleOwnerV1,testFileResultV1,testFileTailV1,testFileWantsPythonV1,validateTestFileDocumentV1} from "../🟦️.ts";
import {TEST_FILE_TEXTS_V1} from "../📖️texts/🟦️.ts";
import {providedTestEnvironmentV1} from "../🏃️run/🟦️.ts";
import storageSchema from "../../../🗂️workspaces/🦀️cargo/🛠️preparation/📦️storage/🧬️schema/🔣️.json" with {type:"json"};
import {isAbsolute} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {runTestFileCliV1} from "../⌨️command/🟦️.ts";
import {loadTestFileVitestSelectionV1,readTestFileVitestOwnersV1,testFileBunSourceV1,testFileVitestSelectsV1} from "../🧪️vitest/🟦️.ts";
import {testFileVitestDeclarationsV1} from "../🧪️vitest/📍️declarations/🟦️.ts";

const oracle=join(import.meta.dir,"🐍️oracle","🐍️.py"),root=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const ajv=new Ajv({strict:false,allowUnionTypes:true}),definitions=schema.definitions,validator=(name:string)=>ajv.compile({$schema:schema.$schema,definitions,$ref:`#/definitions/${name}`});
const python=(args:readonly string[],input:unknown):unknown=>{
 const result=spawnSync(requireTestToolV1("python"),[oracle,...args],{encoding:"utf8",input:JSON.stringify(input),maxBuffer:1<<28});
 expect(result.status,result.stderr).toBe(0);
 return JSON.parse(result.stdout);
};
const refusal=(run:()=>unknown):string|undefined=>{try{run();return undefined;}catch(error){return String((error as {key?:string}).key).replace(/^test-file\./u,"");}};
const here="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🧫️fixtures";
process.env.SEMIO_TEST_FILE_OFFLOAD="never";
const run=async(args:readonly string[])=>{const lines:string[]=[],code=await runTestFileCliV1(root,args,{...process.env,SEMIO_LANGUAGE:"en"},line=>{lines.push(line);},{notice:()=>{}});return {code,json:JSON.parse(lines.join("\n")) as ReturnType<typeof testFileResultV1>};};

test("checkout suite registrations are validated as policy data",()=>{
 const rules={...readTestFilePolicyV1(),tables:[liveTablePolicy.table]};
 expect(readTestFilePolicyV1(rules).tables).toEqual([liveTablePolicy.table]);
 const changed={...rules,needs:{...rules.needs,files:[liveTablePolicy.executionNeed]}};
 expect(validator("Policy")(changed)).toBe(true);
 expect(readTestFilePolicyV1(changed).needs.files).toEqual([liveTablePolicy.executionNeed]);
 expect(()=>readTestFilePolicyV1({...rules,tables:[{...liveTablePolicy.table,id:liveTablePolicy.invalidId}]})).toThrow();
});

test("the policy satisfies its closed schema under the in-repo validator and under Ajv, and both reject the same mutations",()=>{
 const check=validator("Policy");
 expect(check(policy),JSON.stringify(check.errors?.[0])).toBe(true);
 expect(validateTestFileDocumentV1("Policy",policy)).toEqual([]);
 expect(readTestFilePolicyV1()).toBe(policy as never);
 const mutations:Record<string,(value:any)=>void>={extra:value=>{value.extra=1;},noTables:value=>{value.tables=[];},badTable:value=>{value.tables[0].project="";},badLimit:value=>{value.limits.maximumFiles=0;},missingCargoFunding:value=>{delete value.native.cargo.maximumFundedMs;},unboundedCargoFunding:value=>{value.native.cargo.maximumFundedMs=7200001;},noOracle:value=>{delete value.oracle;},badOracle:value=>{value.oracle.command="Check!";},badMode:value=>{value.defaultBuildMode="debug";},missing:value=>{delete value.scrub;},badProvider:value=>{value.providers[0].provider="nope";},noProviders:value=>{delete value.providers;}};
 for(const [name,mutate] of Object.entries(mutations)){
  const copy=JSON.parse(JSON.stringify(policy));mutate(copy);
  expect(check(copy),name+" ajv").toBe(false);
  expect(validateTestFileDocumentV1("Policy",copy).length,name+" in-repo").toBeGreaterThan(0);
  expect(()=>readTestFilePolicyV1(copy),name).toThrow();
 }
 for(const row of policy.tables){expect(existsSync(join(root,row.root)),row.id).toBe(true);expect(existsSync(join(root,row.table)),row.id).toBe(true);}
 expect(existsSync(join(root,policy.launcherScript))).toBe(true);
 for(const row of policy.providers){
  expect(existsSync(join(root,row.root)),row.root).toBe(true);
  expect(policy.tables.some(table=>row.root.startsWith(table.root+"/")||table.root.startsWith(row.root+"/")),"a provider root lies outside every suite table: "+row.root).toBe(false);
  const files=discoverProcessTestFilesV1(join(root,row.root));expect(files.length,row.root).toBeGreaterThan(0);
 }
});

const affectedCode=readFileSync(join(import.meta.dir,"..","🎯️affected/🟦️.ts"),"utf8");

const texts={messages:{...sharedTexts.messages,...ownTexts.messages}};
test("every text exists in both languages with exactly its placeholders, differs between them unless language-neutral, is used by the code and every key the code names exists",()=>{
 const neutral=["run.start","run.pool-done","table.row"],keys=Object.keys(texts.messages),code=["🟦️.ts","⌨️command/🟦️.ts","🏃️run/🟦️.ts","🧪️vitest/🟦️.ts","🧪️vitest/📍️declarations/🟦️.ts","🧭️runner/🟦️.ts","🧱️prerequisites/🟦️.ts","🧵️pool/🟦️.ts","🧵️pool/🏃️run/🟦️.ts","🌐️remote/🟦️.ts","⌨️command/🦀️.rs","⌨️command/🌲️subtree/🦀️.rs"].map(file=>readFileSync(join(import.meta.dir,"..",file),"utf8")).join("\n");
 expect(TEST_FILE_TEXTS_V1.id).toBe("test-file");
 for(const [key,leaf] of Object.entries(texts.messages)){
  const names=placeholdersV1(leaf.en),values=Object.fromEntries(names.map(name=>[name,"v"+name]));
  for(const language of CATALOG_LANGUAGES_V1){const text=textV1(TEST_FILE_TEXTS_V1.catalog,key,language,values);for(const name of names)expect(text,key+" "+language).toContain("v"+name);}
  expect([...placeholdersV1(leaf.de)].sort(),key).toEqual([...names].sort());
  expect(leaf.en===leaf.de,key).toBe(neutral.includes(key));
  expect((code+affectedCode).includes(JSON.stringify(key)),key+" is unused").toBe(true);
 }
 for(const match of code.matchAll(/(?:refuseTestFileV1\(\s*"[a-z]+"\s*,|testFileTextV1\(\s*[A-Za-z]+\s*,)\s*("(?:[^"\\]|\\.)*")/gu))expect(keys,match[1]).toContain(JSON.parse(match[1]!));
});

test("the argument vectors parse as the corpus says, and the independent Python reading agrees on every one",()=>{
 const vectors=corpus.arguments as readonly {id:string;args:string[];expected?:Record<string,unknown>;refusal?:string}[],oracleRows=python(["arguments"],vectors.map(row=>row.args)) as Record<string,unknown>[];
 for(const [at,row] of vectors.entries()){
  const parsed=row.refusal===undefined?testFileArgumentsV1(row.args):undefined,failed=refusal(()=>testFileArgumentsV1(row.args));
  expect(failed,row.id).toBe(row.refusal);
  if(row.expected!==undefined)expect({...parsed,language:parsed!.language??null},row.id).toEqual(row.expected as never);
  expect(oracleRows[at],row.id).toEqual(row.refusal!==undefined?{refusal:row.refusal}:row.expected as never);
 }
 expect(refusal(()=>testFileArgumentsV1(Array.from({length:policy.limits.maximumFiles+1},(_,at)=>"f"+at+".ts")))).toBe("files.too-many");
 expect(testFileOptionNamesV1()).toEqual({valued:["--language","--level"],plain:["--json","--bail","--dry-run","--affected","--remote-only","--subtree"]});
});

test("the catalogue row of the operation names exactly the options the parser accepts and a synopsis that starts with its name",()=>{
 const row=catalogue.operations.find(operation=>operation.name==="test-file") as {name:string;requires:string;synopsis:string;dryRun:boolean;progress:boolean;cancellable:boolean;flags:string[]}|undefined;
 expect(row,"catalogue row").toBeDefined();
 const accepted=testFileOptionNamesV1(),names=[...accepted.plain,...accepted.valued.filter(name=>name!=="--language")].sort(),declared=[...(row?.flags??[])].sort();
 expect(declared).toEqual(names);
 expect(row?.synopsis.startsWith("test-file ")).toBe(true);
 expect(row?.requires).toBe("none");
 expect([row?.dryRun,row?.progress,row?.cancellable]).toEqual([true,true,true]);
 for(const flag of names)expect((catalogue.flags as {name:string;operations?:string[]}[]).find(entry=>entry.name===flag)?.operations,flag).toContain("test-file");
});

test("a mixed dry run emits every refusal and keeps its runnable oracle",async()=>{
 const {publicHelper,mixedOracles,uncompiledCargo}=ownershipCases;
 const rejected=[publicHelper.file,mixedOracles.orphan,uncompiledCargo];
 for(const language of ["en","de"]){
  const output:string[]=[],notices:string[]=[];
  const code=await runTestFileCliV1(root,["--dry-run","--json","--",...rejected,mixedOracles.admitted],
   {...process.env,SEMIO_LANGUAGE:language},line=>output.push(line),{directory:root,notice:line=>notices.push(line)});
  expect(code).toBe(2);
  expect(JSON.parse(output.join("\n")).files.map((row:{file:string})=>row.file)).toEqual([mixedOracles.admitted]);
  expect(notices).toHaveLength(rejected.length);
  rejected.forEach((file,index)=>expect(notices[index]).toContain(file));
 }
});

test("every test file of the three suite tables routes to the same suites as the independent Python reading",()=>{
 const tables=readTestFileTablesV1(root),files=policy.tables.flatMap(row=>discoverProcessTestFilesV1(join(root,row.root)).map(file=>row.root+"/"+file));
 expect(files.length).toBeGreaterThan(500);
 const featureOf=(file:string):string|undefined=>{const directory=join(root,dirname(file));return basename(dirname(directory))==="🧪️tests"?readdirSync(directory).find(name=>name.endsWith(".feature")):undefined;};
 const theirs=python(["routes",root,join(import.meta.dir,"..","🔣️.json")],files) as Record<string,"helper"|{table:string|null;suite:string}[]>,helpers=files.filter(file=>theirs[file]==="helper"),measured=files.filter(file=>theirs[file]!=="helper"),owned=measured.filter(file=>featureOf(file)!==undefined),tests=measured.filter(file=>featureOf(file)===undefined);
 expect(helpers.length,"the tables declare helpers").toBeGreaterThan(0);
 for(const file of helpers.slice(0,10))expect(refusal(()=>routeTestFilesV1(root,[file],tables,undefined,process.platform,()=>"")),file).toBe("file.helper");
 const routes=routeTestFilesV1(root,tests,tables,undefined,process.platform,()=>"import {it} from \"bun:test\";"),mine=new Map<string,string[]>();
 for(const row of routes)mine.set(row.file,[...(mine.get(row.file)??[]),(row.table??"null")+":"+row.suite]);
 const differing=tests.filter(file=>JSON.stringify([...(mine.get(file)??[])].sort())!==JSON.stringify((theirs[file] as {table:string|null;suite:string}[]).map(row=>(row.table??"null")+":"+row.suite).sort()));
 expect(differing.slice(0,5)).toEqual([]);
 const cases=routeTestFilesV1(root,owned,tables,undefined,process.platform,()=>"import {it} from \"bun:test\";");
 expect(owned.filter(file=>!cases.some(row=>row.mode==="case"&&row.runner==="repo-case"&&row.file===dirname(file)+"/"+featureOf(file))).slice(0,5),"a test beside an authored feature routes to its case").toEqual([]);
});

test("the corpus routes land on the suite, strictness, launcher and Python binding their tables declare, and an unowned file runs plain",()=>{
 const tables=readTestFileTablesV1(root),expected=Object.fromEntries((corpus.routes as {id:string;file:string}[]).map(row=>[row.id,routeTestFilesV1(root,[row.file],tables,undefined,"darwin")]));
 expect(expected["build-file-in-tree"]!.map(row=>row.table+":"+row.suite)).toEqual(["build:build-test-file"]);
 expect(expected["build-door"]![0]).toMatchObject({mode:"suite",table:"build",owner:"build",python:false,launcher:null,runsOnHost:true});
 expect(expected["caching-suite-table"]![0]).toMatchObject({mode:"suite",table:"caching",owner:"cache"});
 expect(expected["process-conditional-retirement"]![0]).toMatchObject({mode:"suite",table:"process",owner:"process"});
 expect(expected["plain-law"]).toEqual([expect.objectContaining({mode:"plain",runner:"bun-test",environment:"node",table:null,suite:"plain",python:true,typecheck:"none",budgetMs:policy.plain.budgetMs})]);
 const fake=new Map([["build",{version:1 as const,codeSuites:[],helpers:[],suites:[{id:"strict",budgetMs:1000,typecheck:"strict-indexed" as const,files:["x/🧪️tests/🟦️.ts"],tools:["python"],platforms:["win32" as const],fileLaunchers:{"x/🧪️tests/🟦️.ts":"genuine"}}]}]]);
 const row=routeTestFilesV1(root,[policy.tables[0]!.root+"/x/🧪️tests/🟦️.ts"],fake as never,undefined,"darwin",()=>"")[0]!;
 expect(row).toMatchObject({mode:"suite",suite:"strict",typecheck:"strict-indexed",python:true,launcher:"genuine",runsOnHost:false});
 expect(testFileWantsPythonV1("const x = 1")).toBe(false);
 expect(testFileWantsPythonV1("requireTestToolV1(\"python\")")).toBe(true);
});

test("files resolve against the caller's directory first and the checkout second, and refuse missing, outside, non-regular and non-test paths",()=>{
 const base=mkdtempSync(join(tmpdir(),"test-file-")),outside=mkdtempSync(join(tmpdir(),"test-file-outside-"));
 try{
  mkdirSync(join(base,"pkg","🧪️tests"),{recursive:true});writeFileSync(join(base,"pkg","🧪️tests","a.ts"),"");writeFileSync(join(base,"pkg","note.md"),"");writeFileSync(join(outside,"o.ts"),"");symlinkSync(join(outside,"o.ts"),join(base,"pkg","link.ts"));
  expect(resolveTestFilesV1(base,join(base,"pkg"),["🧪️tests/a.ts"])).toEqual(["pkg/🧪️tests/a.ts"]);
  expect(resolveTestFilesV1(base,outside,["pkg/🧪️tests/a.ts",join(base,"pkg","🧪️tests","a.ts")])).toEqual(["pkg/🧪️tests/a.ts"]);
  expect(refusal(()=>resolveTestFilesV1(base,base,["pkg/nope.ts"]))).toBe("file.missing");
  expect(refusal(()=>resolveTestFilesV1(base,base,[join(outside,"o.ts")]))).toBe("file.outside");
  expect(refusal(()=>resolveTestFilesV1(base,base,["pkg/link.ts"]))).toBe("file.outside");
  expect(refusal(()=>resolveTestFilesV1(base,base,["pkg"]))).toBe("file.not-file");
  expect(refusal(()=>resolveTestFilesV1(base,base,["pkg/note.md"]))).toBe("file.not-test");
 }finally{rmSync(base,{recursive:true,force:true});rmSync(outside,{recursive:true,force:true});}
});

test("native path refusal fixtures agree with checkout resolution",()=>{
 for(const row of nativePathRefusals)expect(refusal(()=>resolveTestFilesV1(root,root,[row.file])),row.file).toBe(row.key);
});

test("a run on a source snapshot resolves its arguments against the snapshot it stands in even when it was handed the live checkout as its root",()=>{
 const snapshot=mkdtempSync(join(tmpdir(),"test-file-run-")),live=mkdtempSync(join(tmpdir(),"test-file-checkout-")),outside=mkdtempSync(join(tmpdir(),"test-file-away-"));
 try{
  for(const base of [snapshot,live]){mkdirSync(join(base,"pkg","🧪️tests"),{recursive:true});writeFileSync(join(base,"pkg","🧪️tests","a.ts"),"");}
  writeFileSync(join(outside,"o.ts"),"");
  const environment={SEMIO_WORKSPACE_ROOT:snapshot};
  expect(refusal(()=>resolveTestFilesV1(live,snapshot,["pkg/🧪️tests/a.ts"],undefined,live))).toBe("file.outside");
  expect(testFileResolutionRootV1(live,environment,live)).toBe(snapshot);
  expect(testFileResolutionRootV1(live,environment,undefined)).toBe(live);
  expect(testFileResolutionRootV1(live,{},live)).toBe(live);
  expect(testFileResolutionRootV1(live,{SEMIO_WORKSPACE_ROOT:"relative"},live)).toBe(live);
  expect(testFileResolutionRootV1(live,{SEMIO_WORKSPACE_ROOT:join(live,"missing")},live)).toBe(live);
  expect(resolveTestFilesV1(testFileResolutionRootV1(live,environment,live),snapshot,["pkg/🧪️tests/a.ts"],undefined,live)).toEqual(["pkg/🧪️tests/a.ts"]);
  expect(refusal(()=>resolveTestFilesV1(testFileResolutionRootV1(live,environment,live),snapshot,[join(outside,"o.ts")],undefined,live))).toBe("file.outside");
 }finally{rmSync(snapshot,{recursive:true,force:true});rmSync(live,{recursive:true,force:true});rmSync(outside,{recursive:true,force:true});}
});

test("a run on a source snapshot resolves its arguments against the snapshot it stands in even when it was handed the live checkout as its root",()=>{
 const snapshot=mkdtempSync(join(tmpdir(),"test-file-run-")),live=mkdtempSync(join(tmpdir(),"test-file-checkout-")),outside=mkdtempSync(join(tmpdir(),"test-file-away-"));
 try{
  for(const base of [snapshot,live]){mkdirSync(join(base,"pkg","🧪️tests"),{recursive:true});writeFileSync(join(base,"pkg","🧪️tests","a.ts"),"");}
  writeFileSync(join(outside,"o.ts"),"");
  const environment={SEMIO_WORKSPACE_ROOT:snapshot};
  expect(refusal(()=>resolveTestFilesV1(live,snapshot,["pkg/🧪️tests/a.ts"],undefined,live))).toBe("file.outside");
  expect(testFileResolutionRootV1(live,environment,live)).toBe(snapshot);
  expect(testFileResolutionRootV1(live,environment,undefined)).toBe(live);
  expect(testFileResolutionRootV1(live,{},live)).toBe(live);
  expect(testFileResolutionRootV1(live,{SEMIO_WORKSPACE_ROOT:"relative"},live)).toBe(live);
  expect(testFileResolutionRootV1(live,{SEMIO_WORKSPACE_ROOT:join(live,"missing")},live)).toBe(live);
  expect(resolveTestFilesV1(testFileResolutionRootV1(live,environment,live),snapshot,["pkg/🧪️tests/a.ts"],undefined,live)).toEqual(["pkg/🧪️tests/a.ts"]);
  expect(refusal(()=>resolveTestFilesV1(testFileResolutionRootV1(live,environment,live),snapshot,[join(outside,"o.ts")],undefined,live))).toBe("file.outside");
 }finally{rmSync(snapshot,{recursive:true,force:true});rmSync(live,{recursive:true,force:true});rmSync(outside,{recursive:true,force:true});}
});

test("on a source snapshot a heavy member linked from the live checkout resolves, and a file outside both roots is still refused",()=>{
 const snapshot=mkdtempSync(join(tmpdir(),"test-file-snapshot-")),live=mkdtempSync(join(tmpdir(),"test-file-live-")),outside=mkdtempSync(join(tmpdir(),"test-file-outside-"));
 try{
  mkdirSync(join(live,"🔌️plugins","🧪️tests"),{recursive:true});writeFileSync(join(live,"🔌️plugins","🧪️tests","a.ts"),"");writeFileSync(join(outside,"o.ts"),"");
  symlinkSync(join(live,"🔌️plugins"),join(snapshot,"🔌️plugins"));
  expect(refusal(()=>resolveTestFilesV1(snapshot,snapshot,["🔌️plugins/🧪️tests/a.ts"]))).toBe("file.outside");
  expect(resolveTestFilesV1(snapshot,snapshot,["🔌️plugins/🧪️tests/a.ts"],undefined,live)).toEqual(["🔌️plugins/🧪️tests/a.ts"]);
  expect(refusal(()=>resolveTestFilesV1(snapshot,snapshot,[join(outside,"o.ts")],undefined,live))).toBe("file.outside");
 }finally{rmSync(snapshot,{recursive:true,force:true});rmSync(live,{recursive:true,force:true});rmSync(outside,{recursive:true,force:true});}
});

test("bun's counts are those of the last summary, a missing summary yields none, and a tail keeps whole last lines",()=>{
 expect(testFileBunCountsV1("bun test\n\n 9 pass\n 1 fail\n 452 expect() calls\nRan 10 tests across 1 file.")).toEqual({pass:9,fail:1});
 expect(testFileBunCountsV1(" 2 pass\n 0 fail\n 3 pass\n 1 fail\n")).toEqual({pass:3,fail:1});
 expect(testFileBunCountsV1(" 4 pass\n")).toEqual({pass:4,fail:0});
 expect(testFileBunCountsV1("nothing here")).toBeUndefined();
 expect(testFileTailV1("a\nb\nc\nd",5)).toBe("c\nd");
 expect(testFileTailV1("short",50)).toBe("short");
});

test("a result and a plan satisfy their schemas under both validators, render in both languages and the verdict follows the failures",()=>{
 const rows=[{file:"a.ts",mode:"suite" as const,table:"build",suite:"s",status:"passed" as const,seconds:1.2,pass:3,fail:0},{file:"b.ts",mode:"plain" as const,table:null,suite:"plain",status:"failed" as const,seconds:0.4,pass:0,fail:1,error:"boom",tail:"x"},{file:"c.ts",mode:"suite" as const,table:"build",suite:"s",status:"skipped" as const,seconds:0},{file:"d.ts",mode:"suite" as const,table:"build",suite:"s",status:"not-run" as const,seconds:0}];
 const result=testFileResultV1(rows,2,true),check=validator("Result");
 expect(result.status).toBe("failed");
 expect(result.counts).toEqual({passed:1,failed:1,skipped:1,notRun:1});
 expect(check(result),JSON.stringify(check.errors?.[0])).toBe(true);
 expect(validateTestFileDocumentV1("Result",result)).toEqual([]);
 expect(testFileResultV1(rows.slice(0,1),1,false).status).toBe("passed");
 for(const mutate of [(value:any)=>{value.status="maybe";},(value:any)=>{value.files[0].seconds=-1;},(value:any)=>{value.counts.passed="1";},(value:any)=>{delete value.bail;},(value:any)=>{value.files[0].status="done";}]){
  const copy=JSON.parse(JSON.stringify(result));mutate(copy);
  expect(check(copy)).toBe(false);
  expect(validateTestFileDocumentV1("Result",copy).length).toBeGreaterThan(0);
 }
 const english=renderTestFileResultV1(result,"en"),german=renderTestFileResultV1(result,"de");
 expect(english).toContain("FAILED  b.ts");
 expect(german).toContain("FEHLGESCHLAGEN  b.ts");
 expect(english).toContain("\n  error: boom");
 expect(german).toContain("\n  Fehler: boom");
 expect(english).toContain("SKIPPED (not passed)");
 expect(english).not.toEqual(german);
 const plan={version:1 as const,files:[{file:"a.ts",mode:"suite" as const,runner:"bun-test" as const,environment:"node" as const,table:"build",suite:"s",owner:"build",typecheck:"strict" as const,budgetMs:300000,python:true,launcher:"g",runsOnHost:false}]},planCheck=validator("Plan");
 expect(planCheck(plan),JSON.stringify(planCheck.errors?.[0])).toBe(true);
 expect(validateTestFileDocumentV1("Plan",plan)).toEqual([]);
 expect(renderTestFilePlanV1(plan,"en")).toContain("managed Python, launcher g, skipped on this host");
 expect(renderTestFilePlanV1(plan,"de")).toContain("verwaltetes Python, Starter g, auf diesem Rechner übersprungen");
});

test("the JSON verdict goes to its own channel when the environment names a file: nothing reaches the standard output, the file is whole, and a failing file exits 1 with a failed verdict in the file",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-test-file-verdict-")),channel=join(directory,"nested","verdict.json"),lines:string[]=[],call=(file:string,environment:NodeJS.ProcessEnv)=>runTestFileCliV1(root,["--json",file],{...process.env,SEMIO_LANGUAGE:"en",...environment},line=>{lines.push(line);},{notice:()=>{}});
 try{
  expect(await call(here+"/🟢️passing/🟦️.ts",{[policy.result.variable]:channel})).toBe(0);
  expect(lines,"the verdict never travels on the standard output").toEqual([]);
  const verdict=JSON.parse(readFileSync(channel,"utf8"));
  expect(validateTestFileDocumentV1("Result",verdict)).toEqual([]);
  expect(verdict.status).toBe("passed");
  expect(existsSync(channel+".part")).toBe(false);
  writeFileSync(channel+".part","neighbor");
  expect(await call(here+"/🔴️failing/🟦️.ts",{[policy.result.variable]:channel})).toBe(1);
  expect(JSON.parse(readFileSync(channel,"utf8")).status).toBe("failed");
  expect(readFileSync(channel+".part","utf8")).toBe("neighbor");
  expect(await call(here+"/🟢️passing/🟦️.ts",{})).toBe(0);
  expect(JSON.parse(lines.join("\n")).status,"without the variable the verdict is the standard output").toBe("passed");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a dry run prints the plan and runs nothing, in JSON and in text, and a refusal exits 2 with the text in the resolved language",async()=>{
 const lines:string[]=[],notices:string[]=[],file=here+"/🟢️passing/🟦️.ts",call=(args:string[],language:string)=>runTestFileCliV1(root,args,{...process.env,SEMIO_LANGUAGE:language},line=>{lines.push(line);},{notice:line=>{notices.push(line);}});
 expect(await call(["--dry-run","--json",file],"en")).toBe(0);
 expect(validateTestFileDocumentV1("Plan",JSON.parse(lines[0]!))).toEqual([]);
 expect(JSON.parse(lines[0]!).files[0]).toMatchObject({mode:"suite",table:"build",suite:"build-test-file"});
 expect(await call(["--dry-run",file],"de")).toBe(0);
 expect(lines[1]).toContain("Typprüfung none");
 expect(await call(["--dry-run"],"de")).toBe(2);
 expect(notices[0]).toContain("Erwartet: repo test-file");
 expect(await call(["--dry-run","nope.ts"],"en")).toBe(2);
 expect(notices[1]).toContain("No such file: nope.ts");
});

test("files run one by one as their suite runner runs them: a passing and a failing fixture give a passed and a failed row with counts and the failure's tail, bail leaves the rest unrun, and the sequential envelopes do not interfere",async()=>{
 const passing=here+"/🟢️passing/🟦️.ts",failing=here+"/🔴️failing/🟦️.ts";
 const both=await run(["--json",passing,failing]);
 expect(both.code).toBe(1);
 expect(validateTestFileDocumentV1("Result",both.json)).toEqual([]);
 expect(both.json.files.map(row=>[row.status,row.suite])).toEqual([["passed","build-test-file"],["failed","build-test-file"]]);
 expect(both.json.files[0]).toMatchObject({pass:1,fail:0});
 expect(both.json.files[1]!.tail).toContain("the failing fixture fails on purpose");
 expect(both.json.files[1]!.error).toContain("build-test-file");
 expect(both.json.counts).toEqual({passed:1,failed:1,skipped:0,notRun:0});
 const bailed=await run(["--json","--bail",failing,passing]);
 expect(bailed.code).toBe(1);
 expect(bailed.json.files.map(row=>row.status)).toEqual(["failed","not-run"]);
 expect(bailed.json.bail).toBe(true);
 const ok=await run(["--json",passing]);
 expect(ok.code).toBe(0);
 expect(ok.json.status).toBe("passed");
},600000);

test.skipIf(process.platform==="win32")("cancelling a run with SIGINT ends it with exit code 130, prints no result and leaves no test child behind",async()=>{
 const sleeping=join(root,here,"😴️sleeping","🟦️.ts"),driver=join(root,here,"🚀️drive","🟦️.ts"),child=Bun.spawn([process.execPath,driver,root,"--json",sleeping],{stdout:"pipe",stderr:"pipe",env:{...process.env,SEMIO_LANGUAGE:"en"}});
 const decoder=new TextDecoder(),reader=child.stderr.getReader();
 let seen="";
 while(!seen.includes("[test-file] 1/1")){const chunk=await reader.read();if(chunk.done)break;seen+=decoder.decode(chunk.value);}
 await Bun.sleep(4000);
 child.kill("SIGINT");
 const code=await child.exited,output=await new Response(child.stdout).text();
 expect(code).toBe(130);
 expect(output).toBe("");
 if(process.platform!=="win32")expect(spawnSync("pgrep",["-f",sleeping],{encoding:"utf8"}).status).toBe(1);
},120000);

test("a file below a provider root runs the plain route and the provider supplies the Cargo preparation custody storage of the checkout it is given, the one the project scripts' contract targets run under: valid under the storage schema in both validators and inside that checkout's own cache and lease partitions (a private checkout is its own root, never the live root of the lane the test runs in)",async()=>{
 const file=policy.providers[0]!.root+"/🧪️tests/🟦️.ts",route=routeTestFilesV1(root,[file],readTestFileTablesV1(root))[0]!;
 expect(route.mode).toBe("plain");
 const checkout=mkdtempSync(join(tmpdir(),"tf-provider-")),liveRoot=process.env[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment];
 delete process.env[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment];
 const provided=await providedTestEnvironmentV1(policy.providers[0]!.provider,checkout).finally(()=>{if(liveRoot!==undefined)process.env[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment]=liveRoot;}),value=JSON.parse(provided.SEMIO_CARGO_PREPARATION_STORAGE!);
 try{
  expect(Object.keys(provided)).toEqual(["SEMIO_CARGO_PREPARATION_STORAGE"]);
  expect(new Ajv({strict:false}).compile(storageSchema)(value)).toBe(true);
  expect(validateJsonSchemaSubset(storageSchema,value)).toEqual([]);
  expect(value.version).toBe(1);
  for(const key of ["directory","leaseDirectory","program"]){expect(isAbsolute(value[key]),key).toBe(true);expect(value[key].startsWith(checkout+"/"),key).toBe(true);}
  expect(value.directory.startsWith(join(checkout,".cache")),"the storage lies in the checkout's cache partition").toBe(true);
  expect(value.program.endsWith("📜️script.ts")).toBe(true);
 }finally{rmSync(checkout,{recursive:true,force:true});}
});

test("a file that outlives the deadline of its envelope is a failed row with the deadline as its error, not a crash of the run, and the rest of the run goes on",async()=>{
 const shortPolicy={...policy,plain:{...policy.plain,budgetMs:1000},elapsedSlackMs:0} as never,sleeping=here+"/😴️sleeping/🟦️.ts",passing=here+"/🟢️passing/🟦️.ts",tables=new Map() as ReturnType<typeof readTestFileTablesV1>;
 const {runTestFileRoutesV1}=await import("../🏃️run/🟦️.ts"),routes=routeTestFilesV1(root,[sleeping,passing],tables,policy as never);
 const result=await runTestFileRoutesV1(root,routes,{bail:false,json:true,language:"en"},{policy:shortPolicy,tables,notice:()=>{}});
 expect(result.files.map(row=>row.status)).toEqual(["failed","passed"]);
 expect(result.files[0]!.error).toContain("deadline");
 expect(result.status).toBe("failed");
},120000);

test("a file is born under the declared selection of its suite's own contract target: the arguments are the neutral run of `test-<suite>` of the table's project, the capabilities declare exactly that launch, a third-party schema validator admits them, and the process project declares the target",async()=>{
 const tables=readTestFileTablesV1(root),{createBuildBootstrapCapabilitiesV1}=await import("../../📥️caller/📤️child/🟦️.ts"),callerSchema=(await import("../../🧬️schema/📥️caller.json")).default,admits=ajv.compile(callerSchema as never),processTargets=Object.keys((JSON.parse(readFileSync(join(root,"🧰️framework/🔨️modules/🏃️process/📋️project.json"),"utf8")) as {targets:Record<string,unknown>}).targets);
 const environment={...process.env,SEMIO_BUILD_MODE:"prototype",SEMIO_WORKSPACE_ROOT:root} as NodeJS.ProcessEnv;delete environment.SEMIO_SCRIPT_CAPABILITIES;
 for(const id of ["build-door","caching-suite-table","process-conditional-retirement"]){
  const route=routeTestFilesV1(root,[(corpus.routes as {id:string;file:string}[]).find(row=>row.id===id)!.file],tables,undefined,"darwin")[0]!,owner=policy.tables.find(row=>row.id===route.table)!,args=testFileEnvelopeArgumentsV1(owner.project,route.suite);
  expect(args).toEqual(["run",owner.project+":test-"+route.suite]);
  if(route.table==="process")expect(processTargets).toContain("test-"+route.suite);
  const capabilities=await createBuildBootstrapCapabilitiesV1(root,args,environment) as unknown as {selection:string[];arguments:string[];launches:string[][]};
  expect(capabilities.selection).toEqual(["repo",...args]);
  expect(capabilities.arguments).toEqual(["repo",...args]);
  expect(capabilities.launches[0]).toEqual(["repo",...args]);
  expect(admits(capabilities),JSON.stringify(admits.errors?.slice(0,2))).toBe(true);
 }
},120000);

test("a signed suite admits its exact nested run target and refuses every other selection",async()=>{
 const {readProcessTestTableV1,processTestSuiteLaunchesV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts"),{createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),{createNativeBuildCallerCapabilitiesV1,readOwnedBuildInvocationV1}=await import("../../📥️caller/🟦️.ts");
 const target="@semio-tech/framework-os-dev:dev-cad-react-prototype",launch={command:"run",arguments:[target],paths:[]},table=readProcessTestTableV1({version:1,suites:[{id:"cad-law",budgetMs:300000,typecheck:"none",files:["fixture.ts"],launches:[launch]}],codeSuites:[],helpers:[]});
 const issued=processTestSuiteLaunchesV1(table.suites[0]!,root),base=createNativeBuildCallerCapabilitiesV1(root,["run","fixture:test"],"nx",{...process.env,SEMIO_BUILD_MODE:"prototype"});
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"signed-run-law",maximumElapsedMilliseconds:10000},{...base,launches:[...base.launches,...issued]},Date.now()),async invocation=>{
  expect(()=>readOwnedBuildInvocationV1(root,invocation,["run",target])).not.toThrow();
  for(const args of [["run",target,"--exclude-dependencies"],["run","@semio-tech/framework-os-dev:dev-other-react-prototype"],["run",target,"--","--port","1"],["cargo","--","check"]]) expect(()=>readOwnedBuildInvocationV1(root,invocation,args)).toThrow("undeclared-original-repo-build-selection");
 });
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"signed-run-refusal",maximumElapsedMilliseconds:10000},base,Date.now()),async invocation=>expect(()=>readOwnedBuildInvocationV1(root,invocation,["run",target])).toThrow("undeclared-original-repo-build-selection"));
});

test("the signed CAD publication reader admits only its declared catalog and exact command",async()=>{
 const {readProcessTestTableV1,processTestSuiteLaunchesV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts"),{createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),{createNativeBuildCallerCapabilitiesV1,readOwnedBuildInvocationV1}=await import("../../📥️caller/🟦️.ts");
 const table=readProcessTestTableV1({version:1,suites:[{id:"cad-reader-law",budgetMs:300000,typecheck:"none",files:["fixture.ts"],launches:[{command:"cad-reference",arguments:[],paths:[]}]}],codeSuites:[],helpers:[]});
 const issued=processTestSuiteLaunchesV1(table.suites[0]!,root),args=issued[0]!.slice(1),base=createNativeBuildCallerCapabilitiesV1(root,["run","fixture:test"],"nx",{...process.env,SEMIO_BUILD_MODE:"prototype"});
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"signed-cad-reader-law",maximumElapsedMilliseconds:10000},{...base,launches:[...base.launches,...issued]},Date.now()),async invocation=>{
  expect(()=>readOwnedBuildInvocationV1(root,invocation,args)).not.toThrow();
  for(const other of [[...args.slice(0,-1),join(root,"other-catalog")],args.map(value=>value==="cad"?"other":value),[...args,"--extra"],args.map(value=>value==="--configuration=prototype"?"--configuration=release":value)])expect(()=>readOwnedBuildInvocationV1(root,invocation,other)).toThrow("undeclared-original-repo-build-selection");
 });
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"unsigned-cad-reader-law",maximumElapsedMilliseconds:10000},base,Date.now()),async invocation=>expect(()=>readOwnedBuildInvocationV1(root,invocation,args)).toThrow("undeclared-original-repo-build-selection"));
});

test("a suite row's declared nested launches reach every file under both runners and admit exactly their own argument shape: the same fixture sees its launch admitted when the row declares it and refused when it does not, under the suite runner and under `repo test-file`, and no other shape is ever admitted",async()=>{
 const {readProcessTestTableV1,processTestSuiteLaunchesV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts"),{runProcessTestSuiteV1}=await import("../../../../../../../🔨️modules/🏃️process/🧪️testing/🗂️suites/🏃️run/🟦️.ts"),{withProcessTestOutputV1}=await import("../../../../../../../🔨️modules/🏃️process/🧪️testing/🗂️suites/🏃️run/🟦️.ts"),{createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),{createBuildBootstrapCapabilitiesV1}=await import("../../📥️caller/📤️child/🟦️.ts"),{testFileNarrowedSuiteV1}=await import("../🟦️.ts");
 const owner=policy.tables.find(row=>row.id==="build")!,tableRoot=join(root,owner.root),fixture="🔬️test-file/🧪️tests/🧫️fixtures/🚀️launches/🟦️.ts",manifest="🔬️test-file/🧪️tests/🧫️fixtures/🚀️launches/Cargo.toml";
 const launch={command:"cargo" as const,arguments:["--store=shared","--configuration=release","--","check","--manifest-path"],paths:[manifest]},expected=["repo","cargo",...launch.arguments,join(tableRoot,manifest)];
 const row=(launches:boolean)=>({id:"build-test-file",budgetMs:300000,typecheck:"none" as const,files:[fixture],...(launches?{launches:[launch]}:{})}),tableOf=(launches:boolean)=>readProcessTestTableV1({version:1,suites:[row(launches)],codeSuites:[],helpers:[]});
 expect(processTestSuiteLaunchesV1(row(true),tableRoot)).toEqual([expected]);
 expect(processTestSuiteLaunchesV1(row(false),tableRoot)).toEqual([]);
 expect(processTestSuiteLaunchesV1(testFileNarrowedSuiteV1(tableOf(true).suites[0]!,fixture),tableRoot)).toEqual([expected]);
 const suites=(await import("../../../../../../../🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json")).default as any,accepts=ajv.compile({$schema:suites.$schema,definitions:suites.definitions,$ref:"#/definitions/Table"} as never),declaredTable=JSON.parse(readFileSync(join(root,"🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🔣️.json"),"utf8"));
 expect(accepts(tableOf(true)),JSON.stringify(accepts.errors?.[0])).toBe(true);expect(accepts(declaredTable),JSON.stringify(accepts.errors?.[0])).toBe(true);
 expect(declaredTable.suites.filter((suite:any)=>suite.launches).map((suite:any)=>suite.id).sort()).toEqual(["component-reclaim","native-artifacts","native-component-closure","native-component-failures","native-component-jobs","native-component-real","native-component-retry","native-component-seal","native-component-streaming","native-jobserver","native-queued-cancellation"]);
 for(const suite of declaredTable.suites)for(const entry of suite.launches??[])for(const path of entry.paths)expect(existsSync(join(root,"🧰️framework/🔨️modules/🏃️process",path)),path).toBe(true);
 const bad=JSON.parse(JSON.stringify(tableOf(true)));
 for(const mutate of [(value:any)=>{value.suites[0].launches[0].command="run";},(value:any)=>{value.suites[0].launches[0].extra=1;},(value:any)=>{value.suites[0].launches[0].paths=[1];},(value:any)=>{value.suites[0].launches=[];},(value:any)=>{delete value.suites[0].launches[0].arguments;}]){const copy=JSON.parse(JSON.stringify(bad));mutate(copy);expect(()=>readProcessTestTableV1(copy)).toThrow();}
 const environment={...process.env,SEMIO_BUILD_MODE:"prototype",SEMIO_WORKSPACE_ROOT:root} as NodeJS.ProcessEnv;for(const name of policy.strip)delete environment[name];
 const bySuite=async(launches:boolean)=>{
  process.env.SEMIO_FIXTURE_LAUNCH=launches?"declared":"undeclared";
  const table=tableOf(launches),capabilities=await createBuildBootstrapCapabilitiesV1(root,testFileEnvelopeArgumentsV1(owner.project,"build-test-file"),environment);let failure:unknown;
  try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"law",maximumElapsedMilliseconds:400000},capabilities,Date.now()),invocation=>withProcessTestOutputV1(root,owner.route,output=>runProcessTestSuiteV1({invocation,root:tableRoot,checkout:root,table,suite:"build-test-file",owner:owner.owner,output,environment:{...environment,SEMIO_FIXTURE_LAUNCH:process.env.SEMIO_FIXTURE_LAUNCH}})));}catch(error){failure=error;}
  return failure;
 };
 const byFile=async(launches:boolean)=>{
  process.env.SEMIO_FIXTURE_LAUNCH=launches?"declared":"undeclared";
  const tables=new Map([["build",tableOf(launches)],...[...readTestFileTablesV1(root)].filter(([id])=>id!=="build")]),routes=routeTestFilesV1(root,[owner.root+"/"+fixture],tables,undefined,"darwin");
  const {runTestFileRoutesV1}=await import("../🏃️run/🟦️.ts");
  return (await runTestFileRoutesV1(root,routes,{bail:false,json:true,language:"en"},{tables,notice:()=>{}})).files[0]!;
 };
 try{
  expect(await bySuite(true)).toBeUndefined();
  expect((await byFile(true)).status).toBe("passed");
  expect(await bySuite(false)).toBeUndefined();
  expect((await byFile(false)).status).toBe("passed");
 }finally{delete process.env.SEMIO_FIXTURE_LAUNCH;}
},900000);

test("a Python oracle runs with the check arguments its own usage declares, found from its directory upwards, and a module runs as the oracle that owns it, as the independent Python reading agrees on every vector",()=>{
 const vectors=corpus.oracleArguments as readonly {id:string;file:string;text:string;exists:string[];expected?:string[];refusal?:string}[],base=resolve("/checkout"),theirs=python(["oracle-arguments",join(import.meta.dir,"..","🔣️.json")],vectors.map(row=>({file:row.file,text:row.text,exists:row.exists}))) as unknown[];
 const absolute=(path:string)=>resolve(base,path),relativeOf=(path:string)=>relative(base,path).split(sep).join("/");
 for(const [at,row] of vectors.entries()){
  const exists=(path:string)=>row.exists.includes(relativeOf(path)),failed=refusal(()=>testFileOracleArgumentsV1(base,row.file,row.text,undefined,exists));
  expect(failed,row.id).toBe(row.refusal);
  if(row.expected!==undefined)expect(testFileOracleArgumentsV1(base,row.file,row.text,undefined,exists),row.id).toEqual(row.expected.map((value,index)=>index===0?value:absolute(value)));
  expect(theirs[at],row.id).toEqual(row.refusal!==undefined?{refusal:row.refusal}:row.expected as never);
 }
 const owners=corpus.oracleOwners as readonly {id:string;file:string;entries:string[];expected?:string;refusal?:string}[],owned=python(["oracle-owners"],owners.map(row=>({file:row.file,entries:row.entries}))) as unknown[];
 for(const [at,row] of owners.entries()){
  const read=(path:string)=>row.entries.includes(path)?"if __name__ == \"__main__\": pass":"x=1";
  expect(refusal(()=>testFileOracleOwnerV1(row.file,read)),row.id).toBe(row.refusal);
  if(row.expected!==undefined)expect(testFileOracleOwnerV1(row.file,read),row.id).toBe(row.expected);
  expect(owned[at],row.id).toEqual(row.refusal!==undefined?{refusal:row.refusal}:row.expected as never);
 }
});

test("Python oracles route as oracles to the owning entry point, run under the locked workspace interpreter with their declared arguments: a passing and a failing oracle give a passed and a failed row with the failure's tail, and bail leaves the rest unrun",async()=>{
 const passing=here+"/🐍️passing/🐍️.py",failing=here+"/🐍️failing/🐍️.py",tables=new Map() as ReturnType<typeof readTestFileTablesV1>,routes=routeTestFilesV1(root,[passing,passing,failing],tables);
 expect(routes.map(row=>[row.file,row.mode,row.suite,row.python,row.table])).toEqual([[passing,"oracle","python",true,null],[failing,"oracle","python",true,null]]);
 expect(validateTestFileDocumentV1("Plan",{version:1,files:routes})).toEqual([]);
 const both=await run(["--json",passing,failing]);
 expect(both.code).toBe(1);
 expect(validateTestFileDocumentV1("Result",both.json)).toEqual([]);
 expect(both.json.files.map(row=>[row.status,row.mode,row.suite])).toEqual([["passed","oracle","python"],["failed","oracle","python"]]);
 expect(both.json.files[1]!.tail).toContain("the failing oracle disagrees on purpose");
 expect(both.json.files[1]!.error).toContain("test-file-oracle");
 const bailed=await run(["--json","--bail",failing,passing]);
 expect(bailed.json.files.map(row=>row.status)).toEqual(["failed","not-run"]);
},600000);

test.skipIf(process.platform==="win32")("cancelling a run of a Python oracle with SIGINT ends it with exit code 130, prints no result and leaves no oracle child behind",async()=>{
 const sleeping=join(root,here,"🐍️sleeping","🐍️.py"),driver=join(root,here,"🚀️drive","🟦️.ts"),child=Bun.spawn([process.execPath,driver,root,"--json",sleeping],{stdout:"pipe",stderr:"pipe",env:{...process.env,SEMIO_LANGUAGE:"en"}});
 const decoder=new TextDecoder(),reader=child.stderr.getReader();
 let seen="";
 while(!seen.includes("[test-file] 1/1")){const chunk=await reader.read();if(chunk.done)break;seen+=decoder.decode(chunk.value);}
 await Bun.sleep(4000);
 child.kill("SIGINT");
 const code=await child.exited,output=await new Response(child.stdout).text();
 expect(code).toBe(130);
 expect(output).toBe("");
 expect(spawnSync("pgrep",["-f",sleeping],{encoding:"utf8"}).status).toBe(1);
},120000);

/** 📨️ The same file gets the envelope of its caller from `repo test-file` and from the suite runner under the orchestrator of `repo test`: a declared `SEMIO_ORCHESTRATOR_BUDGET_MS` is the Original budget of both; without one the suite runner is unbounded and `repo test-file` grants the finite budget its genuine births require (the funded timeout plus the elapsed slack), never the budget of the suite row. */
test("identical envelope: a file run by test-file and by the suite runner under the orchestrator is born with the same Original budget, whatever the suite row declares",async()=>{
 const {runTestFileRoutesV1,fundTestFileRouteV1}=await import("../🏃️run/🟦️.ts"),{testFileOriginalBudgetMs}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts"),{nxBootstrapEnvelopeV1}=await import("../../../⚡️caching/🚀️bootstrap/📜️script.ts"),{runProcessTestSuiteV1,processTestCheckoutV1,withProcessTestOutputV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🏃️run/🟦️.ts"),{createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),{issueRepositoryScriptProvidersV1}=await import("../../../🏃️process/🔌️providers/🟦️.ts"),{createBuildBootstrapCapabilitiesV1}=await import("../../📥️caller/📤️child/🟦️.ts");
 const fixture=here+"/📨️envelope/🟦️.ts",tables=new Map() as ReturnType<typeof readTestFileTablesV1>,saved={budget:process.env.SEMIO_ORCHESTRATOR_BUDGET_MS,expect:process.env.SEMIO_TEST_ENVELOPE_EXPECT};
 try{
  for(const budget of [undefined,"7200000"]){
   if(budget===undefined)delete process.env.SEMIO_ORCHESTRATOR_BUDGET_MS;else process.env.SEMIO_ORCHESTRATOR_BUDGET_MS=budget;
   const orchestrator=nxBootstrapEnvelopeV1(root,["nx","run","x:y"],Object.fromEntries(Object.entries(process.env).filter(([name])=>!["SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_SCRIPT_POLICY","SEMIO_SCRIPT_CAPABILITIES"].includes(name))),Date.now());
   expect(orchestrator.policy.maximumElapsedMilliseconds).toBe(budget===undefined?0:Number(budget));
   const finite=testFileOriginalBudgetMs(fundTestFileRouteV1("plain",policy.plain.budgetMs,policy as never).milliseconds,policy.elapsedSlackMs);
   if(budget===undefined)expect(finite).toBeGreaterThan(0);
   process.env.SEMIO_TEST_ENVELOPE_EXPECT=JSON.stringify({maximumElapsedMilliseconds:budget===undefined?finite:orchestrator.policy.maximumElapsedMilliseconds});
   const routes=routeTestFilesV1(root,[fixture],tables,policy as never),viaTestFile=await runTestFileRoutesV1(root,routes,{bail:false,json:true,language:"en"},{policy:policy as never,tables,notice:()=>{}});
   expect(viaTestFile.files.map(row=>row.status),String(viaTestFile.files[0]?.error)+String(viaTestFile.files[0]?.tail)).toEqual(["passed"]);
   process.env.SEMIO_TEST_ENVELOPE_EXPECT=JSON.stringify({maximumElapsedMilliseconds:orchestrator.policy.maximumElapsedMilliseconds});
   const row={id:"plain",budgetMs:1000,typecheck:"none" as const,files:["📨️envelope/🟦️.ts"]},table={version:1 as const,suites:[row],codeSuites:[],helpers:[]},tableRoot=resolve(root,dirname(fixture)),checkout=processTestCheckoutV1(tableRoot,root),environment={...process.env,SEMIO_WORKSPACE_ROOT:checkout} as NodeJS.ProcessEnv;
   issueRepositoryScriptProvidersV1(environment);
   const capabilities=await createBuildBootstrapCapabilitiesV1(checkout,testFileEnvelopeArgumentsV1(policy.plain.project,row.id),environment);
   let ran=false;
   await withScriptProcessEnvelope(createScriptProcessEnvelope(orchestrator.policy,capabilities,Date.now()),async invocation=>{await withProcessTestOutputV1(checkout,policy.plain.route,output=>runProcessTestSuiteV1({invocation,root:tableRoot,checkout,table:{...table,suites:[{...row,files:["🟦️.ts"]}]},suite:row.id,owner:policy.plain.owner,output,environment}));ran=true;});
   expect(ran).toBe(true);
  }
 }finally{
  if(saved.budget===undefined)delete process.env.SEMIO_ORCHESTRATOR_BUDGET_MS;else process.env.SEMIO_ORCHESTRATOR_BUDGET_MS=saved.budget;
  if(saved.expect===undefined)delete process.env.SEMIO_TEST_ENVELOPE_EXPECT;else process.env.SEMIO_TEST_ENVELOPE_EXPECT=saved.expect;
 }
},300000);

test("a declared nested build reserves planner memory before its test child starts",()=>{
 const environment={SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"16384",SEMIO_HOST_CAPACITY_DIRECTORY:join(root,"missing-test-file-capacity-fixture")};
 const ordinary=prepareTestFileCapacityV1("cad-managed-browser",environment)!;
 const floor=hostSchema.definitions.HostPolicy.const.sliceHostElasticity.minimumMegabytes;
 using oracle=new Database(":memory:");
 for(const row of corpus.nestedGraphCapacity){
  const nested=prepareTestFileCapacityV1("cad-managed-browser",environment,row.arguments.length?row.arguments:undefined)!;
  const reference=oracle.query<{minimum:number},[number,string,number]>("SELECT ?1 + (?2 = 'run') * ?3 AS minimum");
  const expected=reference.get(ordinary.request.minimumMegabytes,row.arguments[0]??"",floor)!.minimum;
  expect(nested.request.minimumMegabytes).toBe(expected);
  expect(nested.request.fixedMegabytes).toBeGreaterThanOrEqual(expected);
  expect(nested.request.minimumMegabytes>ordinary.request.minimumMegabytes).toBe(row.graph);
 }
});

test("test-file learns a declared nested minimum even after a failed browser run",async()=>{
 using oracle=new Database(":memory:");
 const peak=oracle.query<{megabytes:number|null},[string,number,number|null,number]>(
  "SELECT CASE WHEN ?4 = 1 THEN NULL WHEN ?3 > ?2 THEN ?3 WHEN ?1 = 'ok' THEN ?2 END AS megabytes");
 for(const row of corpus.nestedGraphLearning){
  const directory=mkdtempSync(join(tmpdir(),"test-file-need-")),suite="cad-managed-browser",now=Date.now();
  const hold:NonNullable<TestFileCapacityPortsV1["hold"]>=async(options,body)=>{
   try{return await body({environment:{},plan:{memoryMegabytes:row.peakMegabytes}} as never);}
   finally{await options.learn?.({status:row.status as "failed"|"ok",jobs:1,peakMegabytes:row.peakMegabytes,activeMilliseconds:100,peakAtMilliseconds:50,endedAtMs:now,pressured:row.pressured,...row.needMegabytes===null?{}:{needMegabytes:row.needMegabytes}});}
  };
  try{
   const admit=createTestFileCapacityV1({directory,totalMegabytes:16384,now:()=>now,hold});
   const run=admit(suite,{SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"16384"},async()=>{if(row.status==="failed")throw Error("browser exited");},["run","@semio-tech/framework-os-dev:dev-cad-react-prototype"]);
   if(row.status==="failed")await expect(run).rejects.toThrow("browser exited");else await run;
   const observed=readHostEstimateStoreV1(directory).classes["test-file:"+suite]?.samples[0]?.peakMegabytes;
   expect(observed??null,row.name).toBe(peak.get(row.status,row.peakMegabytes,row.needMegabytes,row.pressured?1:0)!.megabytes);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});

test("nested repository commands open the physical machine state, and no child inherits the verdict channel",()=>{
 const name=MACHINE_STATE_PROTOCOL_V1.environment;
 expect(policy.childScrub).toEqual([name,policy.result.variable]);
 const ordinary={SEMIO_LANGUAGE:"en",PATH:"/bin"};
 const environment={...ordinary,[name]:"/live/.cache",[policy.result.variable]:"/verdict.json"};
 const database=new Database(":memory:");
 try{
  const scrub=database.query<{value:string},[string,string,string,string,string]>("SELECT CASE WHEN ?1 IN ('cargo','case') OR (?1='suite' AND EXISTS (SELECT 1 FROM json_each(?5) WHERE value='run')) THEN json_remove(?2, ?3) ELSE json_remove(?2, ?3, ?4) END AS value");
  for(const row of corpus.childEnvironment){
   const launches=("launchCommands" in row ? row.launchCommands ?? [] : []).map(command=>command==="run"
    ? {command:"run",arguments:["@semio-tech/framework-os-dev:dev-cad-react-prototype"],paths:[]} as const
    : {command:"cad-reference",arguments:[],paths:[]} as const);
   const child=testFileChildEnvironmentV1(environment,policy,row.mode as Parameters<typeof testFileChildEnvironmentV1>[2],{launches});
   expect(child,row.mode).toEqual(row.machineState?{...ordinary,[name]:(environment as Record<string,string>)[name]}:ordinary);
   expect(child,row.mode).toEqual(JSON.parse(scrub.get(row.mode,JSON.stringify(environment),`$.${policy.result.variable}`,`$.${name}`,JSON.stringify(launches?.map(row=>row.command)??[]))!.value));
  }
 }finally{database.close();}
 expect(testFileChildEnvironmentV1({PATH:"/bin"})).toEqual({PATH:"/bin"});
});

test("the policy declares how a project names its Vitest configs, and the project schema admits exactly that declaration",()=>{
 const check=validator("Policy"),copy=JSON.parse(JSON.stringify(policy));
 expect(policy.vitest).toMatchObject({id:"vitest",projectFile:"📋️project.json",declaration:"vitestConfigs"});
 delete copy.vitest;expect(check(copy)).toBe(false);
 copy.vitest={...policy.vitest,projectLocations:[]};expect(check(copy)).toBe(false);
 const projectSchema=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📋️project/🔣️.json"),"utf8")),validate=ajv.compile(projectSchema.properties.metadata.properties.semio.properties.vitestConfigs);
 expect(validate((["{projectRoot}/🎚️config/🟦️.ts","{projectRoot}/../../🧪️tests/🎚️config/🟦️.ts"])),JSON.stringify(validate.errors?.[0])).toBe(true);
 for(const bad of [[],["🎚️config/🟦️.ts"],["{projectRoot}/🎚️config/*.ts"],["{projectRoot}/🎚️config/🟦️.json"],"{projectRoot}/🟦️.ts"])expect(validate(bad),JSON.stringify(bad)).toBe(false);
 expect(policy.vitest.projectLocations).toContain(".");
 expect(()=>readTestFilePolicyV1({...policy,vitest:{...policy.vitest,projectFile:"a/b.json"}})).toThrow();
});

test("a Vitest selection includes exactly the files Python's glob selects for the same patterns, including patterns that climb out of the config root",()=>{
 const include=["a/*/🟦️.ts","b/**/x.ts","../../c/*.ts","e/🟦️.tsx","🛍️layout/🟦️.ts"],files=["a/m/🟦️.ts","a/m/n/🟦️.ts","a/🟦️.ts","b/x.ts","b/p/q/x.ts","b/p/y.ts","../../c/k.ts","../../c/k/j.ts","e/🟦️.tsx","e/🟦️.ts","🛍️layout/🟦️.ts","🛍️layout/z/🟦️.ts"],theirs=python(["glob-selection"],{include,files}) as boolean[];
 const mine=files.map(file=>testFileVitestSelectsV1({root:"w/r",include,exclude:[],environment:"node" as const},unix.normalize(unix.join("w/r",file))));
 expect(mine).toEqual(theirs);
 expect(theirs.filter(Boolean).length).toBeGreaterThan(5);
 expect(testFileVitestSelectsV1({root:"w/r",include:["./🟦️.ts","b/**"],exclude:["b/skip/**"],environment:"node" as const},"w/r/🟦️.ts")).toBe(true);
 expect(testFileVitestSelectsV1({root:"w/r",include:["b/**"],exclude:["b/skip/**"],environment:"node" as const},"w/r/b/skip/x.ts")).toBe(false);
 expect(testFileVitestSelectsV1({root:"w/r",include:["**"],exclude:[],environment:"node" as const},"w/r")).toBe(false);
});

test("a file is owned by the Vitest config a project above it declares and that includes it: read from the project file alone, loaded once per config, refused when the declaration cannot be honoured",async()=>{
 const base=mkdtempSync(join(tmpdir(),"test-file-vitest-"));
 try{
  const put=(file:string,text:string)=>{mkdirSync(dirname(join(base,file)),{recursive:true});writeFileSync(join(base,file),text);},package_="mod/📦️packages/🟦️typescript",config="../../🧪️tests/🎚️config/🟦️.ts";
  put(package_+"/📋️project.json",JSON.stringify({name:"@t/mod",metadata:{semio:{vitestConfigs:["{projectRoot}/"+config]}}}));
  put("mod/🧪️tests/🎚️config/🟦️.ts","");put("mod/a/🧪️tests/🟦️.ts","");put("mod/c/🧪️tests/🟦️.ts","");put("mod/b/🟦️.ts","");put("other/🧪️tests/🟦️.ts","");put("other/📋️project.json",JSON.stringify({name:"@t/other"}));
  const loads:string[]=[],load=async(checkout:string,project:string,name:string)=>{loads.push(checkout===base?project+"|"+name:"wrong checkout");return {root:package_,include:["../../a/🧪️tests/🟦️.ts","../../a/**/🟨️.ts"],exclude:[],environment:"dom" as const};};
  const owners=await readTestFileVitestOwnersV1(base,["mod/a/🧪️tests/🟦️.ts","mod/b/🟦️.ts","other/🧪️tests/🟦️.ts","mod/a/🧪️tests/🟦️.ts".replace("a/","c/")],policy as never,load);
  expect(Object.fromEntries(owners)).toEqual({"mod/a/🧪️tests/🟦️.ts":{root:package_,config,environment:"dom"}});
  expect(loads).toEqual([package_+"|"+config]);
  expect(testFileVitestDeclarationsV1(base,"mod/a/🧪️tests/🟦️.ts",policy as never).map(row=>row.project)).toEqual([package_]);
  expect(testFileVitestDeclarationsV1(base,"other/🧪️tests/🟦️.ts",policy as never)).toEqual([]);
  const fail=async(run:()=>Promise<unknown>)=>{try{await run();return undefined;}catch(error){return String((error as {key?:string}).key).replace(/^test-file\./u,"");}};
  expect(await fail(()=>readTestFileVitestOwnersV1(base,["mod/a/🧪️tests/🟦️.ts"],policy as never,async()=>{throw Error("boom\nsecond");}))).toBe("vitest.config-invalid");
  put(package_+"/📋️project.json",JSON.stringify({name:"@t/mod",metadata:{semio:{vitestConfigs:["{projectRoot}/🎚️absent/🟦️.ts"]}}}));
  expect(await fail(()=>readTestFileVitestOwnersV1(base,["mod/a/🧪️tests/🟦️.ts"],policy as never,load))).toBe("vitest.config-missing");
  put(package_+"/📋️project.json","{");
  expect(await fail(()=>readTestFileVitestOwnersV1(base,["mod/a/🧪️tests/🟦️.ts"],policy as never,load))).toBe("vitest.project-invalid");
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a file a declared Vitest config includes routes to vitest with that config, a suite table still outranks it, and every other file keeps its route",()=>{
 const tables=readTestFileTablesV1(root),panel="✏️s/🧪️tests/🏘️plugin-composition/🗺️gismap-inference-panel/🟦️.tsx",owner={root:"✏️s/🧪️tests/🏘️plugin-composition",config:"🎚️renderer-contract/🟦️.ts",environment:"dom" as const},vitestSource=()=>"import {it} from \"vitest\";",domSource=()=>"// @vitest-environment jsdom\nimport {it} from \"vitest\";",owners=new Map([[panel,owner],[policy.tables[0]!.root+"/🧪️tests/🟦️.ts",owner]]);
 const [route]=routeTestFilesV1(root,[panel],tables,undefined,"darwin",vitestSource,owners);
 expect(route).toEqual({file:panel,mode:"vitest",runner:"vitest",environment:"dom",table:null,suite:"vitest",owner:"test-file",typecheck:"none",budgetMs:policy.vitest.budgetMs,python:false,launcher:null,runsOnHost:true,vitestRoot:owner.root,vitestConfig:owner.config});
 expect(validateTestFileDocumentV1("Plan",{version:1,files:[route]})).toEqual([]);
 expect(renderTestFilePlanV1({version:1,files:[route!]},"en")).toContain("vitest vitest, typecheck none");
 expect(renderTestFilePlanV1({version:1,files:[route!]},"de")).toContain("Vitest-Konfiguration "+owner.root+"/"+owner.config);
 expect(refusal(()=>routeTestFilesV1(root,[panel],tables,undefined,"darwin",domSource)),"a Vitest file that needs a DOM and no config includes").toBe("runner.vitest-unowned");
 expect(routeTestFilesV1(root,[panel],tables,undefined,"darwin",vitestSource)[0],"a Vitest file that needs nothing special runs under Bun").toMatchObject({mode:"plain",runner:"vitest",environment:"node"});
 const apiSource=()=>"import {it,vi} from \"vitest\";\nvi.mock(\"node:fs\",async(original)=>({...await original()}));";
 expect(refusal(()=>routeTestFilesV1(root,[panel],tables,undefined,"darwin",apiSource)),"a Vitest file that needs Vitest-only API (an importOriginal mock factory) is refused unowned instead of failing under Bun").toBe("runner.undeclared");
 expect(routeTestFilesV1(root,[panel],tables,undefined,"darwin",apiSource,owners)[0],"the same file owned by a config runs under Vitest").toMatchObject({mode:"vitest",vitestConfig:owner.config});
 expect(routeTestFilesV1(root,[panel],tables,undefined,"darwin",()=>"import {vi,it} from \"vitest\";\nvi.mock(\"node:fs\");")[0],"a plain vi.mock without a factory keeps running under Bun").toMatchObject({mode:"plain"});
 const tabled=policy.tables[0]!.root+"/🔬️test-file/🧪️tests/🟦️.ts";
 expect(routeTestFilesV1(root,[tabled],tables,undefined,"darwin",()=>"",new Map([[tabled,owner]]))[0]).toMatchObject({mode:"suite",table:"build"});
 expect(refusal(()=>routeTestFilesV1(root,[tabled],tables,undefined,"darwin",vitestSource,new Map([[tabled,owner]]))),"a suite table runs Bun files only").toBe("runner.undeclared");
});

test("a Rust or Go file never loads a Vitest config, so a machine without the Vitest package still routes it",async()=>{
 let loads=0;
 const owners=await readTestFileVitestOwnersV1(root,["✏️s/🔌️plugins/📐️cad/🧪️tests/🦀️.rs","x/🐹️.go"],policy as never,async()=>{loads++;throw Error("must not load");});
 expect(loads).toBe(0);
 expect(owners.size).toBe(0);
});

test("a Bun test file never loads a foreign Vitest config, so a foreign config that cannot load refuses no Bun file",async()=>{
 const bun="🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🧪️tests/🚦️status/🟦️.ts",loads:string[]=[];
 const foreign=(policy as {vitest:{foreignProjects:string[]}}).vitest.foreignProjects,owners=await readTestFileVitestOwnersV1(root,[bun],policy as never,async(_root,project)=>{loads.push(project);if(foreign.includes(project))throw Error("foreign config must not load");return {root:project,include:[],exclude:[],environment:"node" as const};});
 expect(loads.filter(project=>foreign.includes(project))).toEqual([]);
 expect(owners.size).toBe(0);
 expect(testFileBunSourceV1("import {test} from \"bun:test\";",policy as never)).toBe(true);
 expect(testFileBunSourceV1("import {it} from \"vitest\";",policy as never)).toBe(false);
 expect(testFileBunSourceV1("import {it} from \"vitest\";\nimport {test} from \"bun:test\";",policy as never)).toBe(false);
});

test("a foreign Vitest config that cannot load never hides a later foreign config that owns the file, and refuses when none owns it",async()=>{
 const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔗️AgentBridge/🧪️tests/🛠️tool-call-lifecycle/🟦️.ts",foreign=(policy as {vitest:{foreignProjects:string[]}}).vitest.foreignProjects;
 const selecting=async(_root:string,project:string)=>{if(project===foreign[0])throw Error("foreign config cannot load");return {root:".",include:project===foreign[1]?["**/*.ts"]:[],exclude:[],environment:"dom" as const};};
 const owners=await readTestFileVitestOwnersV1(root,[file],policy as never,selecting);
 expect(owners.get(file)?.root).toBe(foreign[1]);
 await expect(readTestFileVitestOwnersV1(root,[file],policy as never,async(_root,project)=>{if(project===foreign[0])throw Error("foreign config cannot load");return {root:".",include:[],exclude:[],environment:"node" as const};})).rejects.toThrow();
});

test("mixed native and TypeScript paths resolve only the TypeScript Vitest owner",async()=>{
 const native="✏️s/🔌️plugins/📐️cad/🧪️tests/🦀️.rs",go="x/🐹️.go",typescript="fixture/example.test.ts";
 const base=mkdtempSync(join(tmpdir(),"test-file-mixed-")),loads:string[]=[];
 const load=async(_root:string,project:string,config:string)=>{loads.push(project+"/"+config);return {root:".",include:[typescript],exclude:[],environment:"node" as const};};
 try{
 mkdirSync(join(base,"fixture"),{recursive:true});writeFileSync(join(base,"fixture","example.test.ts"),"import {it} from \"vitest\";");writeFileSync(join(base,"cfg.ts"),"");writeFileSync(join(base,"📋️project.json"),JSON.stringify({name:"@t/mixed",metadata:{semio:{vitestConfigs:["{projectRoot}/cfg.ts"]}}}));
 const owners=await readTestFileVitestOwnersV1(base,[native,go,typescript],policy as never,load);
 expect(loads).toHaveLength(1);
 expect([...owners.keys()]).toEqual([typescript]);

 mkdirSync(dirname(join(base,native)),{recursive:true});writeFileSync(join(base,native),"");
 const oldPolicy={...policy,runners:policy.runners.map(runner=>runner.id==="vitest"?{...runner,extensions:[...runner.extensions,".rs",".go"]}:runner)};
 await expect(readTestFileVitestOwnersV1(base,[native],oldPolicy as never,async()=>{throw Error("missing vitest");})).rejects.toMatchObject({key:"test-file.vitest.config-invalid"});
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the project's own declaration routes the gismap composition files that its renderer config includes to Vitest and leaves the Bun laws plain, as the project's test target runs them",async()=>{
 const base="✏️s/🧪️tests/🏘️plugin-composition",files=[base+"/🗺️gismap-inference-panel/🟦️.tsx",base+"/🗺️gismap-mounted-probe/🟦️.ts",base+"/🛍️layout-canvas-catalogue/🟦️.ts",base+"/🗺️gismap-shell-history-route/🟦️.ts","✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/📦️packages/🟦️typescript/🧪️tests/🪶️sqlite/🟦️.ts"];
 const owners=await readTestFileVitestOwnersV1(root,files,policy as never);
 expect(files.map(file=>owners.get(file)?.config)).toEqual(["🎚️renderer-contract/🟦️.ts","🎚️renderer-contract/🟦️.ts","🎚️renderer-contract/🟦️.ts",undefined,undefined]);
 expect(owners.get(files[0]!)?.root).toBe(base);
 const lines:string[]=[],code=await runTestFileCliV1(root,["--dry-run","--json",...files.slice(0,4)],{...process.env,SEMIO_LANGUAGE:"en"},line=>{lines.push(line);},{notice:()=>{}});
 expect(code).toBe(0);
 const plan=JSON.parse(lines[0]!) as {files:{file:string;mode:string;vitestConfig?:string}[]};
 expect(validateTestFileDocumentV1("Plan",plan)).toEqual([]);
 expect(plan.files.map(row=>row.mode)).toEqual(["vitest","vitest","vitest","plain"]);
});

test("the MCP schema suite is owned by its declared Vitest config with an absolute include",async()=>{
 const module="🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp",file=module+"/🧪️tests/🔬️schema/🟦️.ts";
 const owners=await readTestFileVitestOwnersV1(root,[file],policy as never);
 expect(owners.get(file)).toEqual({root:module+"/📦️packages/🟦️typescript",config:"../../🧪️tests/🎚️config/🟦️.ts",environment:"node"});
},60000);

test("the dev module's Vitest config owns its suites, so the config suite that mocks `node:fs` with an importOriginal factory runs under Vitest, never Bun",async()=>{
 const dev="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev",files=[dev+"/🧪️tests/🧹️config/🟦️.ts",dev+"/🧪️tests/🎯️source-closure/🟦️.ts"];
 const owners=await readTestFileVitestOwnersV1(root,files,policy as never);
 for(const file of files)expect(owners.get(file),file).toEqual({root:dev+"/📦️packages/🟦️typescript",config:"../../🧪️tests/🎚️config/🟦️.ts",environment:"node"});
});

test("every component test of the OS renderer is owned by the DOM Vitest config the OS package declares, so `repo test-file` runs it in a DOM instead of plain bun",async()=>{
 const elements="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements",files=[elements+"/🛠️ShellHelpers/🧪️tests/🧩️component/🟦️.ts",elements+"/🔎️ShellSearch/🧪️tests/🧩️component/🟦️.tsx"];
 const owners=await readTestFileVitestOwnersV1(root,files,policy as never);
 for(const file of files)expect(owners.get(file)).toEqual({root:"🧰️framework/🛍️products/💻️os/📦️packages/🟦️typescript",config:"../../🧪️tests/🧩️dom-components/🎚️config/🟦️.ts",environment:"dom"});
});

test("every vitest file of the framework UI (`*.test.tsx` and `🧪️tests/*.tsx`) is owned by the framework DOM Vitest config, so `repo test-file` runs it in a DOM instead of plain bun",async()=>{
 const tree="🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests",files=[tree+"/drag-places.test.tsx",tree+"/⌨️roving-tabindex.tsx",tree+"/🧩️component/🟦️.tsx"];
 const owners=await readTestFileVitestOwnersV1(root,files,policy as never);
 for(const file of files)expect(owners.get(file)).toEqual({root:"🧰️framework/📦️packages/🟦️typescript",config:"../../🧪️tests/🧩️dom-components/🎚️config/🟦️.ts",environment:"dom"});
});

test("a run of a file that declares tests but ran none is never a pass, while a helper without tests is", () => {
 const suite="import { expect, test } from \"bun:test\";\ntest(\"a\", () => {});\n",helper="export const fixture = 1;\n",silent=testFileBunCountsV1("bun test\n\n 0 pass\n 0 fail\nRan 0 tests across 1 file.");
 expect(silent).toEqual({pass:0,fail:0});
 expect(testFileDeclaresTestsV1(suite)).toBe(true);
 expect(testFileDeclaresTestsV1("describe(\"x\", () => {});")).toBe(true);
 expect(testFileDeclaresTestsV1("import * as v from \"vitest\";")).toBe(true);
 expect(testFileDeclaresTestsV1(helper)).toBe(false);
 expect(testFileDeclaresTestsV1("const text = \"test(\";")).toBe(false);
 expect(testFileRanNothingV1("plain",silent,suite)).toBe(true);
 expect(testFileRanNothingV1("suite",silent,suite)).toBe(true);
 expect(testFileRanNothingV1("plain",silent,helper)).toBe(false);
 expect(testFileRanNothingV1("plain",{pass:1,fail:0},suite)).toBe(false);
 expect(testFileRanNothingV1("plain",undefined,suite)).toBe(false);
 expect(testFileRanNothingV1("vitest",silent,suite)).toBe(false);
});

test("a local run holds a capacity grant of its suite while its child runs, the grant's environment reaches the child, and a grant that is refused leaves the file not run, as a fault of the runner, instead of running the child without one",async()=>{
 const tables=new Map() as ReturnType<typeof readTestFileTablesV1>,{runTestFileRoutesV1}=await import("../🏃️run/🟦️.ts"),routes=routeTestFilesV1(root,[here+"/🛂️grant/🟦️.ts"],tables),events:string[]=[];
 const granted=await runTestFileRoutesV1(root,routes,{bail:false,json:true,language:"en"},{tables,notice:()=>{},capacity:async (suite,_environment,body)=>{events.push("grant "+suite);try{return await body({environment:{SEMIO_TEST_FILE_GRANT:"held"},megabytes:768});}finally{events.push("release");}}});
 expect(granted.files.map(row=>row.status)).toEqual(["passed"]);
 expect(events).toEqual(["grant "+routes[0]!.suite,"release"]);
 const refused=await runTestFileRoutesV1(root,routes,{bail:false,json:true,language:"en"},{tables,notice:()=>{},capacity:async ()=>{throw Error("no capacity");}});
 expect(refused.files.map(row=>[row.status,row.notRun])).toEqual([["not-run","fault"]]);
 expect(refused.files[0]!.error).toContain("no capacity");
},120000);

test("a cargo-routed file declares the nested repo cargo launch its original envelope must own, once, and no other route declares one",async()=>{
 const {testFileDeclareLaunchesV1}=await import("../🏃️run/🟦️.ts"),base={launches:[["repo","run","plain:cargo-test"]]},selection={crate:"c",kind:"test" as const,target:"t",manifest:"c/Cargo.toml",program:"repo" as const,arguments:["cargo","--store=shared","--configuration=prototype","--","test","-p","c","--test","t"]};
 const declared=await testFileDeclareLaunchesV1(base,{file:"lib.rs",mode:"cargo",table:null,selection},"/fixture",{});
 expect(declared.launches).toHaveLength(2);
 expect(declared.launches[1]).toEqual(["repo",...selection.arguments,"--message-format=json-render-diagnostics"]);
 expect((await testFileDeclareLaunchesV1(declared,{file:"lib.rs",mode:"cargo",table:null,selection},"/fixture",{})).launches).toHaveLength(2);
 expect((await testFileDeclareLaunchesV1(base,{file:"test.ts",mode:"plain",table:null,selection:undefined},"/fixture",{})).launches).toEqual(base.launches);
});

test("a cargo-routed test file books at least the orchestration its nested cargo reserves, grown by the unit count its class last planned",async()=>{
 const {testFileCargoFloorV1}=await import("../🛂️capacity/🟦️.ts"),{BUILD_HOST_CAPACITY_POLICY_V1:capacityPolicy}=await import("../../🌡️host-capacity/🎛️control/🟦️.ts"),{writeCargoUnitsHintV1,cargoOrchestrationMegabytesV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts"),{buildCapacityAskV1}=await import("../../🌡️host-capacity/🟦️.ts"),{parseBuildInvocationV1}=await import("../../🧭️invocation/🟦️.ts"),cargo=capacityPolicy.operations.find(row=>row.name==="cargo")!,plain=capacityPolicy.operations.find(row=>row.name==="test-file")!;
 const directory=mkdtempSync(join(tmpdir(),"test-file-hint-")),args=["cargo","--store=shared","--configuration=prototype","--","test","-p","c","--test","t"];
 try{
  expect(testFileCargoFloorV1(capacityPolicy,directory,args,{})).toBeGreaterThanOrEqual(cargoOrchestrationMegabytesV1(cargo.fixedMegabytes,undefined));
  expect(testFileCargoFloorV1(capacityPolicy,directory,args,{})).toBeGreaterThan(plain.fixedMegabytes);
  writeCargoUnitsHintV1(directory,buildCapacityAskV1(parseBuildInvocationV1(args,{}).args,{},capacityPolicy)!.lineage,100000);
  expect(testFileCargoFloorV1(capacityPolicy,directory,args,{})).toBeGreaterThanOrEqual(cargoOrchestrationMegabytesV1(cargo.fixedMegabytes,100000));
  expect(testFileCargoFloorV1(capacityPolicy,directory,args,{})).toBeGreaterThan(cargo.fixedMegabytes);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a suite books the peak its earlier local runs measured, never below the minimum nor above the machine's share, and the declared size while it has measured too little (through the one gate need function)",async()=>{
 const {BUILD_HOST_CAPACITY_POLICY_V1:capacityPolicy}=await import("../../🌡️host-capacity/🎛️control/🟦️.ts"),{recordHostOutcomeV1,sizeGateRequestV1,sizeHostRequestV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts"),lineage=["test-file","test-file:plain"],operation=capacityPolicy.operations.find(row=>row.name==="test-file")!;
 const declared=sizeHostRequestV1(capacityPolicy,{id:"test-file-1",operation:"test-file",host:{totalMegabytes:16384}})!;
 type Store=Parameters<typeof recordHostOutcomeV1>[1];
 const learned=(peak:number,runs:number)=>Array.from({length:runs}).reduce<Store>((store,_,index)=>recordHostOutcomeV1(capacityPolicy,store,lineage,{operation:"test-file",jobs:1,peakMegabytes:peak,defaultMegabytes:operation.fixedMegabytes,activeMilliseconds:1000,peakAtMilliseconds:500,endedAtMs:1000+index,keepPeak:true}),{version:1,classes:{}}),booking=(store:Store,capacity:number)=>sizeGateRequestV1(capacityPolicy,store,"tests",{id:"test-file-1",operation:"test-file",priority:declared.priority},capacity,2000,{declared,lineage,strategy:"peak"}).fixedMegabytes;
 expect(booking({version:1,classes:{}},16384)).toBe(operation.fixedMegabytes);
 expect(booking(learned(2000,1),16384)).toBe(operation.fixedMegabytes);
 expect(booking(learned(2000,4),16384)).toBeGreaterThanOrEqual(2000);
 expect(booking(learned(100,4),16384)).toBe(operation.minimumMegabytes!);
 expect(booking(learned(20000,4),4000)).toBeLessThanOrEqual(Math.floor(4000*capacityPolicy.estimates.maximumShareBasisPoints/10000));
});

test("CAD native test plans disclose the funded Cargo preparation separately",()=>{
 using db=new Database(":memory:");
 const elapsed=db.query("select (?1+?2)/1000 as seconds");
 const files=routeTestFilesV1(root,nativePhasePlans.map(row=>row.file),new Map(),policy as never);
 expect(files).toHaveLength(nativePhasePlans.length);
 for(const [index,row] of nativePhasePlans.entries()){
  const route=files[index]!;
  expect(route).toMatchObject({mode:"cargo",suite:row.suite,file:row.file,budgetMs:row.budgetMs,preparationMs:row.preparationMs});
  expect(elapsed.get(route.preparationMs??0,route.budgetMs)).toEqual({seconds:row.totalSeconds});
 }
 expect(validator("Plan")({version:1,files})).toBe(true);
});

test("feature and adapter changes select one exact repository case",()=>{
 const feature=JSON.parse(readFileSync(join(import.meta.dir,"case-selection.json"),"utf8"));
 const directory=[feature.owner,policy.affected.testDirectory,feature.name].join("/");
 const paths=feature.members.map((name:string)=>directory+"/"+name);
 const routes=routeTestFilesV1(root,resolveTestFilesV1(root,root,paths),new Map());
 expect(routes).toHaveLength(1);
 const route=routes[0]!;
 expect(route.mode).toBe("case");
 expect(route.file).toBe(directory+"/"+feature.feature);
 expect(route.caseTarget?.project).toBe(feature.project);
 expect(route.caseTarget?.arguments).toEqual([feature.entry,"cases",feature.owner,feature.level,"--case",feature.name]);
 const valid=validator("Plan");
 expect(valid({version:1,files:routes})).toBe(true);
 const {caseTarget,...ordinary}=route;
 for(const invalid of [ordinary,{...route,mode:"cargo"},{...route,runner:"cargo-test"},{...route,caseTarget:{...caseTarget,arguments:["run",feature.project+":test","--","quick","--case",feature.name]}}]){
  const plan={version:1,files:[invalid]};
  expect(valid(plan)).toBe(false);
  expect(validateTestFileDocumentV1("Plan",plan).length).toBeGreaterThan(0);
 }
});

test("a config that imports an installed package is evaluated in an isolated child and selects what vite itself resolves",async()=>{
 const base=mkdtempSync(join(tmpdir(),"vitest-selection-"));
 try{
  mkdirSync(join(base,"project"));
  writeFileSync(join(base,"project","vitest.config.ts"),'import {defineConfig} from "vitest/config";\nexport default defineConfig({test:{include:["a/**/*.test.ts"],exclude:["a/skip/**"],environment:"jsdom"}});\n');
  symlinkSync(resolve(import.meta.dir,"../../../../../../../../node_modules"),join(base,"node_modules"));
  const selection=await loadTestFileVitestSelectionV1(base,"project","vitest.config.ts"),{loadConfigFromFile}=await import("vite"),oracle=await loadConfigFromFile({command:"serve",mode:"test",isSsrBuild:false,isPreview:false},join(base,"project","vitest.config.ts"),join(base,"project"),"silent",undefined,"runner");
  const test=(oracle!.config as {test:{include:string[];exclude:string[];environment:string}}).test;
  expect(selection.include).toEqual(test.include);expect(selection.exclude).toEqual(test.exclude);expect(selection.environment).toBe("dom");expect(selection.root).toBe("project");
 }finally{rmSync(base,{recursive:true,force:true});}
},60000);

test("the level of a case run is the explicit flag, else a valid SEMIO_TEST_LEVEL, else quick, and it replaces the level word of the case target",()=>{
 const parsed=(args:string[])=>testFileArgumentsV1([...args,"a.ts"]);
 expect(testFileLevelV1(parsed(["--level=long"]),{})).toBe("long");
 expect(testFileLevelV1(parsed(["--level=quick"]),{SEMIO_TEST_LEVEL:"long"})).toBe("quick");
 expect(testFileLevelV1(parsed([]),{SEMIO_TEST_LEVEL:"long"})).toBe("long");
 expect(testFileLevelV1(parsed([]),{SEMIO_TEST_LEVEL:"exhaustive"})).toBe("quick");
 expect(testFileLevelV1(parsed([]),{})).toBe("quick");
 const target=["./domain/📜️script.ts","cases","owner","quick","--case","slug"];
 expect(testFileCaseArgumentsV1(target,"long")).toEqual(["./domain/📜️script.ts","cases","owner","long","--case","slug"]);
 expect(testFileCaseArgumentsV1(target,"quick")).toEqual(target);
 expect(target[3]).toBe("quick");
});

test("the terminal report of a case counts at the level it ran at",()=>{
 for(const level of ["quick","long"])expect(testFileCaseCountsV1(`[test] level=${level} cases=1 executed=2 passed=2 failed=0 errored=0 parity=1/1`)).toEqual({pass:2,fail:0});
 expect(testFileCaseCountsV1("[test] level=exhaustive cases=1 executed=2 passed=2 failed=0 errored=0 parity=1/1")).toBeUndefined();
});

test("the plan of a case shows the level it will run at, and every level source of the shared fixture resolves the same way",()=>{
 const feature=JSON.parse(readFileSync(join(import.meta.dir,"case-selection.json"),"utf8"));
 for(const row of feature.levels as {flag:string|null;environment:string|null;expected:string}[]){
  const options=row.flag===null?{}:{level:row.flag as "quick"|"long"};
  expect<string>(testFileLevelV1(options,row.environment===null?{}:{SEMIO_TEST_LEVEL:row.environment}),JSON.stringify(row)).toBe(row.expected);
 }
 const directory=[feature.owner,policy.affected.testDirectory,feature.name].join("/");
 const routes=routeTestFilesV1(root,resolveTestFilesV1(root,root,[directory+"/"+feature.feature]),new Map());
 expect(routes[0]!.caseTarget?.arguments[3]).toBe("quick");
 for(const level of ["quick","long"] as const){
  const shown=testFileRoutesAtLevelV1(routes,level);
  expect(shown[0]!.caseTarget?.arguments[3],level).toBe(level);
  expect(shown[0]!.caseTarget?.arguments.filter((word,at)=>at!==3)).toEqual(routes[0]!.caseTarget!.arguments.filter((word,at)=>at!==3));
  expect(validator("Plan")({version:1,files:shown}),level).toBe(true);
  expect(renderTestFilePlanV1({version:1,files:shown},"en")).toContain(level==="long"?"long":"quick");
 }
 const plain=routeTestFilesV1(root,[policy.providers[0]!.root+"/🧪️tests/🟦️.ts"],readTestFileTablesV1(root));
 expect(testFileRoutesAtLevelV1(plain,"long")).toEqual(plain);
});
