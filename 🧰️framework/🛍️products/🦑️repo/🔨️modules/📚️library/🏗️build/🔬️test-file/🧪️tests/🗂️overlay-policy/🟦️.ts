/** 🛂️ Law: a file is judged by the policy and schema of the checkout it runs in, else by the tool's own. A land overlay holds the staged ones, so a staged test file is judged by the staged needs and a need its overlay cannot meet leaves it not verified, on the coordinator or on a worker alike (both run the one `repo test-file` command in the overlay). The needs port is a stub: nothing a staged file declares is ever run. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {runTestFileCliV1} from "../../⌨️command/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {TEST_FILE_TOOL_FILES_V1,readCheckoutTestFilePolicyV1,testFileNeedV1,type TestFileNeedV1} from "../../🟦️.ts";
import {testFileTextV1} from "../../📖️texts/🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};

type Staged={needs?:readonly unknown[];conditions?:Record<string,unknown>;kinds?:readonly string[]|null;extra?:boolean;raw?:string}|null;
type Case={id:string;staged:Staged;file:string};
const cases=corpus.cases as readonly Case[],scratch=mkdtempSync(join(tmpdir(),"semio-overlay-policy-")),first=(policy.needs.files as readonly TestFileNeedV1[])[0]!;
afterAll(()=>{rmSync(scratch,{recursive:true,force:true});});
const KIND=(value:any)=>value.definitions.Policy.properties.needs.properties.conditions.additionalProperties.properties.kind;

const textOf=(staged:NonNullable<Staged>):string=>{
 if(staged.raw!==undefined)return staged.raw;
 const document:any=JSON.parse(JSON.stringify(policy));
 document.needs.files=(staged.needs??[]).map(row=>row==="@tool-first"?first:row);
 document.needs.conditions={...document.needs.conditions,...staged.conditions};
 if(staged.extra)document.unexpected=true;
 return JSON.stringify(document);
};
const checkout=(id:string,staged:Staged):string=>{
 const root=join(scratch,id);
 mkdirSync(root,{recursive:true});
 if(staged===null)return root;
 for(const [file,text] of [[TEST_FILE_TOOL_FILES_V1.policy,textOf(staged)],...staged.kinds===undefined||staged.kinds===null?[]:[[TEST_FILE_TOOL_FILES_V1.schema,(()=>{const copy:any=JSON.parse(JSON.stringify(schema));KIND(copy).enum.push(...staged.kinds);return JSON.stringify(copy);})()]]] as [string,string][]){
  mkdirSync(dirname(join(root,file)),{recursive:true});
  writeFileSync(join(root,file),text);
 }
 return root;
};
const mine=(row:Case):unknown=>{
 const file=row.file==="@tool-first"?first.file:row.file;
 try{return {need:testFileNeedV1(file,readCheckoutTestFilePolicyV1(checkout(row.id,row.staged)))??null};}
 catch(error){return {refusal:String((error as {key?:string}).key).replace(/^test-file\./u,"")};}
};

test("the policy that judges a file is the checkout's own, else the tool's, and an invalid or schema-violating one is refused, as the independent Python reading agrees on every case",()=>{
 const result=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"..","..","🔣️.json"),join(import.meta.dir,"..","..","🧬️schema","🔣️.json")],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const theirs=JSON.parse(result.stdout) as unknown[],ours=cases.map(mine);
 cases.forEach((row,at)=>{expect(JSON.parse(JSON.stringify(ours[at])),row.id).toEqual(theirs[at]);});
 expect(theirs.filter(answer=>(answer as {refusal?:string}).refusal!==undefined).length).toBeGreaterThanOrEqual(4);
 expect(theirs.filter(answer=>(answer as {need?:unknown}).need===null).length).toBeGreaterThanOrEqual(1);
 expect(theirs.filter(answer=>(answer as {need?:unknown}).need!==null&&(answer as {need?:unknown}).need!==undefined).length).toBeGreaterThanOrEqual(3);
});

test("the tool finds its policy and schema in a checkout where the checkout of this very tool holds them, and refuses an invalid policy in both languages with the exit code of a refusal",async()=>{
 const live=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
 expect(existsSync(join(live,TEST_FILE_TOOL_FILES_V1.policy))).toBe(true);
 expect(existsSync(join(live,TEST_FILE_TOOL_FILES_V1.schema))).toBe(true);
 expect(readCheckoutTestFilePolicyV1(live).version).toBe(policy.version);
 const broken=cases.find(row=>row.id==="text-that-is-not-json-is-refused")!,root=checkout("broken",broken.staged),notices:string[]=[];
 expect(await runTestFileCliV1(root,["--json","--","x/new.test.ts"],{SEMIO_TEST_FILE_OFFLOAD:"never"},()=>{},{directory:root,notice:line=>notices.push(line)})).toBe(2);
 expect(notices.join("\n")).toContain(TEST_FILE_TOOL_FILES_V1.policy);
 const en=testFileTextV1("en","policy.invalid",{file:"p.json",reason:"r"}),de=testFileTextV1("de","policy.invalid",{file:"p.json",reason:"r"});
 expect(en).toContain("p.json");expect(de).toContain("p.json");expect(en).not.toBe(de);
});

test("a staged test file whose staged need its overlay cannot meet is not verified and never run, while the tool's own policy would have run it",async()=>{
 const row=cases[1]!,root=checkout("cli",row.staged),file="x/new.test.ts",written:string[]=[],notices:string[]=[];
 for(const table of policy.tables){mkdirSync(dirname(join(root,table.table)),{recursive:true});writeFileSync(join(root,table.table),JSON.stringify({version:1,suites:[{id:"staged",budgetMs:300000,typecheck:"none",files:["../x/other.test.ts"],platforms:["darwin","linux","win32"]}],codeSuites:[],helpers:[]}));}
 mkdirSync(join(root,"x"),{recursive:true});writeFileSync(join(root,file),'import {test} from "bun:test";\nthrow new Error("a staged file whose need is unmet must never run");\n');
 const unmet=async()=>false,needs={platform:process.platform,present:async()=>[],provision:async()=>undefined,system:unmet,condition:unmet},run={needs};
 const code=await runTestFileCliV1(root,["--json","--",file],{SEMIO_TEST_FILE_OFFLOAD:"never"},line=>written.push(line),{directory:root,notice:line=>notices.push(line),run});
 expect(code,notices.join("\n")).toBe(0);
 const result=JSON.parse(written.join("\n")) as {status:string;files:{file:string;status:string;unverified?:{kind:string;id:string}[]}[]};
 expect(result.files).toHaveLength(1);
 expect(result.files[0]).toMatchObject({file,status:"skipped",unverified:[{kind:"condition",id:"overlay-gap"}]});
 expect(notices.join("\n")).toContain(file);
 expect(testFileNeedV1(file)).toBeUndefined();
});
