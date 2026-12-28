import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {testFileImportedRunnerV1} from "../../../🧭️runner/🟦️.ts";
import authoredPolicy from "../../../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const here=import.meta.dir,python=testPythonV1();
let root=here;while(!existsSync(join(root,"MODULE.bazel"))&&dirname(root)!==root)root=dirname(root);
const schema=join(root,"🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json"),policyFile=process.env.SEMIO_TEST_CHECKOUT_LAWS_POLICY??join(root,authoredPolicy.home);
const policy:typeof authoredPolicy=policyFile===join(root,authoredPolicy.home)?authoredPolicy:JSON.parse(readFileSync(policyFile,"utf8"));
const reads=(text:string):boolean=>new RegExp(fixture.rule.git,"u").test(text)&&new RegExp("[\"'](?:"+fixture.rule.verbs.map(verb=>verb.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&")).join("|")+")[\"']","u").test(text)&&!new RegExp(fixture.rule.creates,"u").test(text);
const oracle=(extra:Record<string,unknown>={}):{cases:boolean[];files?:string[]}=>{
 if(python===null)throw Error("A Python 3 interpreter is required for the independent implementation");
 const run=spawnSync(python,["-I",join(here,"🐍️.py")],{input:JSON.stringify({rule:fixture.rule,cases:fixture.cases,schema,policy:policyFile,...extra}),encoding:"utf8",maxBuffer:1<<26});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};
const skip=["node_modules","target","dist",".cache","🗑️generated"];
const walk=(directory:string,found:string[]):void=>{
 for(const entry of readdirSync(directory,{withFileTypes:true})){
  if(skip.includes(entry.name))continue;
  const path=join(directory,entry.name);
  if(entry.isDirectory())walk(path,found);else if(entry.isFile()&&entry.name.endsWith(".ts")&&(path+"/").includes("/🧪️tests/")&&!entry.name.startsWith("."))found.push(path);
 }
};

test("which test sources read the tracked file set of the checkout: the rule, the language-agnostic table and the independent Python implementation agree",()=>{
 expect(fixture.cases.map(row=>reads(row.text))).toEqual(fixture.cases.map(row=>row.reads));
 expect(oracle().cases).toEqual(fixture.cases.map(row=>row.reads));
});

test("every test file of the framework that reads the git index of the checkout declares the tracked-checkout need, so a land overlay never counts it red, and no file declares it without reading the index",()=>{
 const paths:string[]=[];walk(join(root,"🧰️framework"),paths);
 const found=paths.filter(path=>{const text=readFileSync(path,"utf8");return testFileImportedRunnerV1(text,policy as never)!=="none"&&reads(text);}).map(path=>relative(root,path).split("\\").join("/")).sort();
 const exempt=fixture.exempt.map(row=>row.file),declared=policy.needs.files.filter(row=>(row as {conditions?:string[]}).conditions?.includes("tracked-checkout")).map(row=>row.file).sort();
 expect(exempt.filter(file=>!found.includes(file)),"an exemption that reads no index any more").toEqual([]);
 expect(found.filter(file=>!exempt.includes(file)&&!declared.includes(file)),"reads the git index without declaring tracked-checkout").toEqual([]);
 expect(declared.filter(file=>exempt.includes(file)||!reads(readFileSync(join(root,file),"utf8"))),"declares tracked-checkout without reading the index").toEqual([]);
 expect(declared.length).toBeGreaterThan(30);
 expect(oracle({root,skip}).files).toEqual(found);
},120000);
