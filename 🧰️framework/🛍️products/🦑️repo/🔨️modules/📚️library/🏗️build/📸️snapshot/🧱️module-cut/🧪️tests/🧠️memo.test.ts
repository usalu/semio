import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {readModuleMemoV1,unresolvedImportsOfCutV1,writeModuleMemoV1,type ModuleSpecifierMemoV1} from "../🟦️.ts";
import cases from "./memo.json" with {type:"json"};

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-memo-")));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const rows=(found:readonly {path:string;import?:string}[])=>found.map(row=>({path:row.path,import:row.import}));

test("the unresolved imports of a cut equal the independent pattern oracle, with and without a memo",scratch(directory=>{
 const oracle=JSON.parse(spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🧠️memo.py"),join(import.meta.dir,"memo.json"),join(directory,"oracle")],{encoding:"utf8"}).stdout) as Record<string,unknown>;
 for(const row of cases.cases){
  const root=join(directory,"cut",row.id.replace(/ /gu,"-"));
  for(const [path,text] of Object.entries(row.files))put(root,path,text);
  const files=Object.keys(row.files).sort();
  expect(rows(unresolvedImportsOfCutV1(root,files)),row.id).toEqual(row.expected);
  expect(oracle[row.id],row.id).toEqual(row.expected);
  const memo:ModuleSpecifierMemoV1=new Map();
  expect(rows(unresolvedImportsOfCutV1(root,files,memo)),row.id).toEqual(row.expected);
  expect(rows(unresolvedImportsOfCutV1(root,files,memo)),row.id).toEqual(row.expected);
  expect([...memo.keys()].sort()).toEqual(files);
 }
}));

test("a memo skips the files whose identity did not move, rereads the ones that did, and forgets the ones the cut lost",scratch(directory=>{
 put(directory,"a/🟦️.ts","import \"./gone.ts\";\n");put(directory,"b/🟦️.ts","export const b=1;\n");
 const memo:ModuleSpecifierMemoV1=new Map();
 expect(rows(unresolvedImportsOfCutV1(directory,["a/🟦️.ts","b/🟦️.ts"],memo))).toEqual([{path:"a/🟦️.ts",import:"./gone.ts"}]);
 if(process.getuid?.()!==0){
  chmodSync(join(directory,"a/🟦️.ts"),0o000);
  expect(rows(unresolvedImportsOfCutV1(directory,["a/🟦️.ts","b/🟦️.ts"],memo)),"unchanged identity: not read again").toEqual([{path:"a/🟦️.ts",import:"./gone.ts"}]);
  expect(rows(unresolvedImportsOfCutV1(directory,["a/🟦️.ts","b/🟦️.ts"],new Map())),"without the memo the unreadable file is skipped").toEqual([]);
  chmodSync(join(directory,"a/🟦️.ts"),0o644);
 }
 put(directory,"a/gone.ts","export {};\n");
 expect(rows(unresolvedImportsOfCutV1(directory,["a/🟦️.ts","b/🟦️.ts"],memo)),"the memo keeps specifiers, the target is checked live").toEqual([]);
 rmSync(join(directory,"a/gone.ts"));writeFileSync(join(directory,"a/🟦️.ts"),"import \"./other.ts\";\nexport const longer=1;\n");
 expect(rows(unresolvedImportsOfCutV1(directory,["a/🟦️.ts","b/🟦️.ts"],memo)),"a rewritten file is read again").toEqual([{path:"a/🟦️.ts",import:"./other.ts"}]);
 unresolvedImportsOfCutV1(directory,["b/🟦️.ts"],memo);
 expect([...memo.keys()]).toEqual(["b/🟦️.ts"]);
}));

test("a memo is saved only when it changed, read back as saved, and a torn or foreign file is an empty memo",scratch(directory=>{
 const file=join(directory,"lane.imports.json"),memo:ModuleSpecifierMemoV1=new Map([["a/🟦️.ts",["1:2:3",["./x.ts","../y.ts"]]]]);
 expect(writeModuleMemoV1(file,memo,new Map())).toBe(true);
 const read=readModuleMemoV1(file);
 expect([...read]).toEqual([...memo]);
 expect(writeModuleMemoV1(file,read,readModuleMemoV1(file))).toBe(false);
 for(const text of ["","{","[]","{\"version\":2,\"rows\":[]}","{\"version\":1,\"rows\":[[1,\"a\",[]]]}","{\"version\":1,\"rows\":[[\"a\",\"b\",[1]]]}"]){
  writeFileSync(file,text);
  expect(readModuleMemoV1(file).size,text).toBe(0);
 }
 expect(readModuleMemoV1(join(directory,"missing.json")).size).toBe(0);
}));
