import {expect,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {ADMISSION_CHAIN_V1,admitV1} from "../🟦️.ts";

const python=testPythonV1(),oracle=join(import.meta.dirname,"🐍️.py"),fixturePath=join(import.meta.dirname,"🧫️fixtures","🔣️.json");

test("the admission rule matches the shared vectors in any listing order",()=>{
 expect(ADMISSION_CHAIN_V1).toBe(16);
 for(const vector of fixture.admission)for(const events of [vector.events,[...vector.events].reverse()]){
  const found=admitV1(events as never);
  expect(found.verdicts,vector.name).toEqual(vector.verdicts);expect(found.head,vector.name).toEqual(vector.head);expect(found.chain,vector.name).toEqual(vector.chain);
 }
});

test("the admission rule agrees with the independent Python oracle",()=>{
 if(python===null)return;
 const result=Bun.spawnSync([python,"-I",oracle,"admission",fixturePath],{stdout:"pipe",stderr:"pipe"});
 expect(result.exitCode,result.stderr.toString()).toBe(0);
});
