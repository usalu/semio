import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync} from "node:fs";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import {requireTestToolV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import policy from "../🔣️.json";
import {readTestFileTablesV1,routeTestFilesEachV1} from "../🟦️.ts";
import {testFileDeclaredV1,testFileFactsV1,testFileRulesV1} from "../🧭️runner/🟦️.ts";
import table from "./file-shape-routes.json";
import schema from "./file-shape-routes.schema.json";

const oracle=join(import.meta.dir,"..","🧭️runner","🧪️tests","🐍️oracle","🐍️.py"),root=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const rules=policy as never,factsOf=(row:typeof table.shapes[number])=>testFileFactsV1(row.text,row.owner as "nobody"|"config",row.owner==="config"?(row as {config?:"node"|"dom"|"browser"}).config:undefined,policy as never);

test("the file shape table is valid against its schema",()=>{
 const ajv=new Ajv({allowUnionTypes:true});
 expect(ajv.validate(schema,table),JSON.stringify(ajv.errors)).toBe(true);
});

test("every file shape routes to the runner the table says, or is refused with the key it says, as the independent Python reading of the rules says",()=>{
 const cases=table.shapes.map(row=>({id:row.id,file:row.file,facts:factsOf(row)}));
 const result=spawnSync(requireTestToolV1("python"),[oracle,"resolution"],{encoding:"utf8",input:JSON.stringify({rules:policy,cases}),maxBuffer:1<<28});
 expect(result.status,result.stderr).toBe(0);
 const theirs=JSON.parse(result.stdout) as {rules:string[];declared:Record<string,unknown>|null}[];
 for(const [at,row] of table.shapes.entries()){
  const declared=testFileDeclaredV1(row.file,cases[at]!.facts,rules)??null;
  expect(testFileRulesV1(row.file,cases[at]!.facts,rules).map(rule=>rule.id),row.id).toEqual(theirs[at]!.rules);
  expect(declared,row.id).toEqual(theirs[at]!.declared as never);
  const expected=row.expected as {runner?:string;environment?:string;declaration?:string;refusal?:string};
  if(expected.refusal!==undefined)expect(declared,row.id).toBeNull();
  else expect(declared,row.id).toMatchObject({runner:expected.runner,environment:expected.environment,declaration:expected.declaration});
 }
});

test("a batch routes each file on its own: refused files are reported with their key and never hide the routes of the others",()=>{
 const tables=readTestFileTablesV1(root);
 for(const batch of table.batches){
  const owners=new Map(Object.entries(batch.owners).map(([file,owner])=>[file,owner as {root:string;config:string;environment:"node"|"dom"|"browser"}]));
  const files=Object.keys(batch.files),routed=routeTestFilesEachV1(root,files,tables,policy as never,"darwin",file=>(batch.files as Record<string,string>)[file]!,owners);
  expect(routed.routes.map(route=>({file:route.file,mode:route.mode,runner:route.runner})),batch.id).toEqual(batch.expected.routes as never);
  expect(routed.refusals.map(row=>({file:row.file,key:String((row.error as {key?:string}).key).replace(/^test-file\./u,"")})),batch.id).toEqual(batch.expected.refusals);
 }
});
