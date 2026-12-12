import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {requirePinnedTestToolV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {cargoMemoryTargetV1,readMemoryPeakEstimateV1,readMemoryPeakEstimatesV1,recordMemoryPeakV1,targetMemoryMegabytesV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import cases from "./🧫️fixtures/🔣️.json";

test("target reservations match the schema, fixtures and SQLite oracle",()=>{
 const policy=schema.definitions.Policy.const, ajv=new Ajv({strict:false});
 expect(ajv.validate({...schema,$ref:"#/definitions/Cases"},cases),JSON.stringify(ajv.errors)).toBe(true);
 const oracle=spawnSync(requirePinnedTestToolV1("python"),["-I",join(import.meta.dir,"🐍️oracle/🐍️.py")],{input:JSON.stringify({policy,cases}),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=cases.map(row=>row.expectedMegabytes);
 expect(JSON.parse(oracle.stdout)).toEqual(expected);
 expect(cases.map(row=>targetMemoryMegabytesV1(row.history,row.fallbackMegabytes))).toEqual(expected);
});

test("only an exact target shares history across equivalent invocations",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-memory-"));
 try{
  const target=cargoMemoryTargetV1(["cargo","test","-p","x","--profile=prototype","--test","small"],root)!;
  expect(cargoMemoryTargetV1(["repo","cargo","--store=shared","--configuration=prototype","--","test","--package=x","--test=small","--","filter"],root)).toEqual(target);
  expect(cargoMemoryTargetV1(["cargo","metadata"],root)).toBeUndefined();
  for(const args of [["check","-p","x"],["test","-p","y"],["test","-p","x","--release"],["test","-p","x","--profile=prototype","--test","large"]]){
   expect(cargoMemoryTargetV1(["cargo",...args],root)).not.toEqual(target);
  }
  recordMemoryPeakV1(root,target,700,1);
  recordMemoryPeakV1(root,target,900,2);
  const estimate={target,samples:2,p90Megabytes:900,reservedMegabytes:1080};
  expect(readMemoryPeakEstimateV1(root,target)).toEqual(estimate);
  expect(readMemoryPeakEstimatesV1(root)).toEqual([estimate]);
  const ajv=new Ajv({strict:false});
  expect(ajv.validate({...schema,$ref:"#/definitions/Estimate"},estimate),JSON.stringify(ajv.errors)).toBe(true);
  expect(readMemoryPeakEstimateV1(root,{...target,kind:"build"})).toBeUndefined();
 } finally {rmSync(root,{recursive:true,force:true});}
});
