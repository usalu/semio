/** 🧪️ Contract: a `cargo` command's used sources are known before it runs, from the manifests alone: the local crate closure of the named packages with every manifest it read, the lock files above them and the cargo configuration, so the verdict and the publication guard cover the selected closure instead of the whole checkout (independent oracle `./🐍️.py`, a Python TOML reader that walks the path dependencies).
 * @see ../🟦️.ts `snapshotUsedOfOperationV1` */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {VERDICT_REUSE_FILE_SYSTEM_V1,VERDICT_REUSE_POLICY_V1,importClosureOfFileV1} from "../../../../🔁️verdict-reuse/🟦️.ts";
import {landBareResolverV1} from "../../../../🚉️land/🧭️resolver/🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import editHealthBudget from "./edit-health-budget.json" with {type:"json"};
import {snapshotCargoSelectionV1,snapshotEditHealthScopeV1,snapshotUsedOfOperationV1} from "../🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),oracle=JSON.parse(Bun.spawnSync([requireTestToolV1("python"),"-I",join(here,"🐍️.py"),join(here,"🔣️.json")]).stdout.toString()) as Record<string,string[]>;
const order=(left:string,right:string)=>Buffer.compare(Buffer.from(left),Buffer.from(right));

test("the used sources of cargo equal the independent walk of the path dependencies, and an unselected command stays unrecorded",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-cargo-used-")));
 try{
  for(const [path,text] of Object.entries(fixture.files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
  for(const row of fixture.cases){
   const request={root,cwd:resolve(root,row.cwd),operation:row.operation,arguments:["cargo","--",...row.operation.slice(1)]};
   const used=snapshotUsedOfOperationV1(request);
   expect(used,row.id).toEqual(oracle[row.id]!.slice().sort(order));
   expect(used.every(path=>!path.startsWith("other/")),row.id).toBe(true);
   expect(snapshotCargoSelectionV1(request)===undefined,row.id).toBe(row.packages===null);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the edit health proof of a cargo command is the shared selection: the crate directories of both lanes, with the test dependencies of every crate Cargo loads",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-cargo-health-")));
 try{
  for(const [path,text] of Object.entries(fixture.files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
  const scope=snapshotEditHealthScopeV1({root,cwd:join(root,"✏️s"),operation:["cargo","check","-p","a"]});
  expect(scope).toEqual({version:1,proof:"cargo-packages",lanes:{typescript:{files:[],directories:["ext/d","✏️s/a","✏️s/b"],above:false},rust:{files:[],directories:["ext/d","✏️s/a","✏️s/b"]}}});
  expect(snapshotEditHealthScopeV1({root,cwd:join(root,"✏️s"),operation:["cargo","check"]})).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a named-tests edit-health scope stays exact for a resolved closure and widens to the owning member directories, never the whole repo, for an unresolved, dynamic or unreadable one",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-test-scope-")));
 try{
  const files:Record<string,string>={
   "pkg/a/lib.ts":"export const a=1;\n","pkg/a/🧪️tests/exact.ts":'import {a} from "../lib.ts";\nimport {b} from "../../b/other.ts";\nexport const x=a+b;\n',
   "pkg/a/🧪️tests/missing.ts":'import {a} from "../lib.ts";\nimport {b} from "../../b/other.ts";\nimport "./absent.ts";\nexport const x=a+b;\n',
   "pkg/a/🧪️tests/dynamic.ts":'import {a} from "../lib.ts";\nimport {b} from "../../b/other.ts";\nexport const load=(name:string)=>import(name);\nexport const x=a+b;\n',
   "pkg/b/other.ts":"export const b=1;\n",
  };
  for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
  const scopeOf=(test:string)=>snapshotEditHealthScopeV1({root,cwd:root,operation:["test-file",`pkg/a/🧪️tests/${test}.ts`]});
  const exact=scopeOf("exact");
  expect(exact?.proof).toBe("named-tests");
  expect(exact?.lanes.typescript?.directories).toEqual(["pkg/a"]);
  expect(exact?.lanes.rust).toEqual({files:[],directories:[],above:false});
  for(const name of["missing","dynamic"]){
   const widened=scopeOf(name);
   expect(widened?.proof,name).toBe("named-tests-widened");
   expect(widened?.lanes.typescript?.directories,name).toEqual(["pkg/a","pkg/b"]);
   expect(widened?.lanes.typescript?.files,name).toContain("pkg/a/lib.ts");
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

for(const row of editHealthBudget)test(`edit-health source discovery has one budget: ${row.name}`,()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-test-budget-"))),db=new Database(":memory:");
 const maximum=VERDICT_REUSE_POLICY_V1.maximumClosureFiles,total=maximum+row.above;
 try{
  const expected=db.query<{proof:string},[number,number]>("SELECT CASE WHEN ?1 > ?2 THEN 'named-tests-widened' ELSE 'named-tests' END AS proof").get(total,maximum)!.proof;
  expect(row.expected).toBe(expected);
  const roots:string[]=[];
  for(let index=0;index<row.roots;index++){
   const folder=`pkg/${index}/🧪️tests`,length=Math.floor(total/row.roots)+(index<total%row.roots?1:0);
   mkdirSync(join(root,folder),{recursive:true});
   roots.push(`${folder}/0.ts`);
   for(let file=0;file<length;file++)writeFileSync(join(root,folder,`${file}.ts`),file+1<length?`import "./${file+1}.ts";\n`:"export {};");
  }
  const scope=snapshotEditHealthScopeV1({root,cwd:root,operation:["test-file",...roots]});
  expect(scope?.proof).toBe(expected);
  expect(scope?.lanes.rust).toEqual({files:[],directories:[],above:false});
  if(total>maximum)expect(scope?.lanes.typescript).toBeUndefined();
  else expect(scope?.lanes.typescript?.files).toHaveLength(total);
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("a typecheck is proven to read nothing of the Rust lane, so a broken crate of a peer never makes it wait, and never hides a TypeScript lane",()=>{
 const scope=snapshotEditHealthScopeV1({root:"/nowhere",cwd:"/nowhere",operation:["typecheck","a.ts"]});
 expect(scope).toEqual({version:1,proof:"typescript-only",lanes:{rust:{files:[],directories:[],above:false}}});
 expect(scope?.lanes.typescript).toBeUndefined();
});

test("the used sources of a test file include the Vitest configs that may own it with their imports and project files",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-vitest-used-")));
 try{
  const project="p/📦️packages/🟦️typescript";
  for(const [path,text] of Object.entries({[project+"/📋️project.json"]:JSON.stringify({metadata:{semio:{vitestConfigs:["{projectRoot}/config.ts"]}}}),[project+"/config.ts"]:'import "./dep.ts";',[project+"/dep.ts"]:"export {};","p/t/x.ts":'import {test} from "vitest";test("x",()=>{});'})){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
  const used=snapshotUsedOfOperationV1({root,cwd:root,operation:["test-file"],arguments:["p/t/x.ts"]});
  for(const path of ["p/t/x.ts",project+"/📋️project.json",project+"/config.ts",project+"/dep.ts"])expect(used).toContain(path);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the snapshot used module closure pulls no test runner and resolves without node_modules escapes",()=>{
 const module=resolve(here,"..","🟦️.ts"),root=resolve(here,"../../../../../../../../../..");
 const closure=importClosureOfFileV1(module,root,{...VERDICT_REUSE_FILE_SYSTEM_V1,resolveBare:landBareResolverV1([root])},{...VERDICT_REUSE_POLICY_V1,maximumClosureFiles:Number.MAX_SAFE_INTEGER});
 expect(closure.files.some(file=>file.includes("/node_modules/"))).toBe(false);
 expect(closure.externals.filter(name=>/^vitest(\/|$)/u.test(name))).toEqual([]);
 const runner=/(?:from\s*|import\s*\(\s*|require\s*\(\s*)["']vitest(?:\/[^"']*)?["']/u;
 expect(closure.files.filter(file=>runner.test(readFileSync(file,"utf8")))).toEqual([]);
});

test("the artifact package provider closure, the launcher readiness workspace root, pulls no test runner",()=>{
 const root=resolve(here,"../../../../../../../../../.."),module=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🧩️artifact-package/🔌️provider/🟦️.ts");
 const closure=importClosureOfFileV1(module,root,{...VERDICT_REUSE_FILE_SYSTEM_V1,resolveBare:landBareResolverV1([root])},{...VERDICT_REUSE_POLICY_V1,maximumClosureFiles:Number.MAX_SAFE_INTEGER});
 expect(closure.files.some(file=>file.includes("/node_modules/"))).toBe(false);
 expect(closure.externals.filter(name=>/^vitest(\/|$)/u.test(name))).toEqual([]);
});
