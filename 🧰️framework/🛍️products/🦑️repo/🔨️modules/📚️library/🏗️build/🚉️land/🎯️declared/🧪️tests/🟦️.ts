import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {readTestFilePolicyV1} from "../../../🔬️test-file/🟦️.ts";
import {landDeclaredTestsV1} from "../../🔬️gates/🟦️.ts";
import {landTestSourceV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const here=import.meta.dir,policy=readTestFilePolicyV1(),python=testPythonV1();
let root=here;while(!existsSync(join(root,"MODULE.bazel"))&&dirname(root)!==root)root=dirname(root);
const schema=join(here,"../../../../../../../../🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json"),policyFile=join(here,"../../../🔬️test-file/🔣️.json");
const oracle=():boolean[]=>{
 if(python===null)throw Error("A Python 3 interpreter is required for the independent implementation");
 const run=spawnSync(python,["-I",join(here,"🐍️.py")],{input:JSON.stringify({schema,policy:policyFile,cases:fixture.cases}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};
const write=(base:string,path:string,text:string)=>{mkdirSync(dirname(join(base,path)),{recursive:true});writeFileSync(join(base,path),text);};
const entry=(path:string)=>({path,op:"write" as const,base:null,after:"0".repeat(64),area:"x"});
const staged=(files:Readonly<Record<string,string>>)=>({stage:{version:1 as const,id:"g",lane:"L",title:"",bases:{},deletes:[]},entries:Object.keys(files).map(entry),bytes:new Map(Object.entries(files).map(([path,text])=>[path,new TextEncoder().encode(text)]))});
const scratch=(body:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-land-declared-"));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};

test("which written sources under a tests folder are test files: the rule, the language-agnostic table and the independent Python implementation agree",()=>{
 const rows=fixture.cases;
 expect(rows.map(row=>landTestSourceV1(row.path,row.text,new Set(row.helpers),policy))).toEqual(rows.map(row=>row.test));
 expect(oracle()).toEqual(rows.map(row=>row.test));
});

test("a stage that edits a helper below a tests folder selects the entry test beside it and never runs the helper itself as a test file, while a written test file selects itself",scratch(directory=>{
 write(directory,"member/🧪️tests/🟦️.ts","import {test} from \"bun:test\";\n");
 const helper="member/🧷️sidecars/🧪️tests/🧬️child.ts",test_="member/🧪️tests/🧬️law/🟦️.ts";
 write(directory,"member/🧷️sidecars/🧪️tests/🟦️.ts","import {test} from \"bun:test\";\n");
 expect(landDeclaredTestsV1(directory,staged({[helper]:"process.exit(0);\n"}))).toEqual(["member/🧷️sidecars/🧪️tests/🟦️.ts"]);
 expect(landDeclaredTestsV1(directory,staged({[test_]:"import {test} from \"bun:test\";\n",[helper]:"process.exit(0);\n"}))).toEqual([test_,"member/🧷️sidecars/🧪️tests/🟦️.ts"]);
 expect(landDeclaredTestsV1(directory,staged({"member/🧪️tests/🧰️harness/🟦️.ts":"export const harness=1;\n"}))).toEqual(["member/🧪️tests/🟦️.ts"]);
 write(directory,"member/🧪️tests/🧰️onDisk/🟦️.ts","import {test} from \"bun:test\";\n");
 const unread={...staged({}),entries:[entry("member/🧪️tests/🧰️onDisk/🟦️.ts"),entry("member/🧪️tests/🧰️gone/🟦️.ts")]};
 expect(landDeclaredTestsV1(directory,unread)).toEqual(["member/🧪️tests/🟦️.ts","member/🧪️tests/🧰️onDisk/🟦️.ts"]);
}));

test("a file the suite table of its area names a helper is no test file even when it imports the test API",scratch(directory=>{
 const rules=readTestFilePolicyV1(),row=rules.tables[0]!,helper=row.root+"/🧪️tests/🧫️child/🟦️.ts",other=row.root+"/🧪️tests/🧫️law/🟦️.ts",text="import {test} from \"bun:test\";\n";
 for(const table of rules.tables)write(directory,table.table,JSON.stringify({...JSON.parse(readFileSync(join(root,table.table),"utf8")),helpers:table.id===row.id?["🧪️tests/🧫️child/🟦️.ts"]:[]}));
 write(directory,row.root+"/🧪️tests/🟦️.ts",text);
 expect(landDeclaredTestsV1(directory,staged({[helper]:text,[other]:text}))).toEqual([row.root+"/🧪️tests/🟦️.ts",other]);
}));
