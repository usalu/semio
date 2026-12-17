import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import{testPythonV1}from"../../../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import corpus from"./🔣️.json"with{type:"json"};
import{observeCompilerLaneJournalV1}from"../🟦️.ts";
test("compiler lane observations match the independent SQLite oracle",()=>{const python=testPythonV1();if(python===null)throw Error("Python required");const run=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});expect(run.status).toBe(0);const oracle=JSON.parse(run.stdout);const actual=corpus.map(row=>observeCompilerLaneJournalV1(row.rows));expect(actual).toEqual(oracle);expect(actual).toEqual(corpus.map(row=>row.expected));});
