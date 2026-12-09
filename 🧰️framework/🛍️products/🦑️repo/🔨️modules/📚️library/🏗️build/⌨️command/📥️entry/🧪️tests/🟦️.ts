import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{testPythonV1}from"../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import{capturedAuxiliaryRoleV1}from"../🟦️.ts";
import vector from"./🔣️.json";
const vectorPath=fileURLToPath(new URL("./🔣️.json",import.meta.url)),oraclePath=fileURLToPath(new URL("./🐍️oracle.py",import.meta.url));

/** 🧪️ The captured entry serves a worker role only for exactly that one argument, as the language-agnostic vector and its Python oracle say. */
test("the captured entry selects its auxiliary role exactly as the vector and the Python oracle do",()=>{
 const result=spawnSync(testPythonV1()??"python3",["-I",oraclePath,vectorPath],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const oracle=JSON.parse(result.stdout) as (string|null)[];
 vector.cases.forEach((row,index)=>{
  expect<string|null>(capturedAuxiliaryRoleV1(row.args)??null,row.name).toBe(row.expect);
  expect(oracle[index]??null,row.name+" (oracle)").toBe(row.expect);
 });
});
