import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createReleaseCompilerUnitProgressV1} from "../🟦️.ts";
import schema from "../🧬️schema/release-progress.json" with {type:"json"};
import fixture from "./unit-progress.json" with {type:"json"};

test("unit outcomes are counted against SQLite and flushed once at settlement",()=>{
 const ajv=new Ajv({strict:true,allowUnionTypes:true});expect(ajv.validate({definitions:schema.definitions,$ref:"#/definitions/UnitFixture"},fixture),JSON.stringify(ajv.errors)).toBe(true);expect(fixture.intervalMilliseconds).toBe(schema.definitions.Protocol.const.intervalMilliseconds);
 let now=fixture.start;const progress=createReleaseCompilerUnitProgressV1("diagnostics",()=>now)!,db=new Database(":memory:");
 try{
  const oracle=db.query<{restored:number;compiled:number;failed:number},[string]>(`select coalesce(sum(json_extract(value,'$.exit')=0 and json_type(value,'$.cache')='object'),0) restored, coalesce(sum(json_extract(value,'$.exit')=0 and json_type(value,'$.cache') is null),0) compiled, coalesce(sum(json_extract(value,'$.exit')<>0),0) failed from json_each(?1)`);
  for(const sample of fixture.samples){now=sample.at;const rows=fixture.units.slice(0,sample.length),event=progress.observe(rows,sample.settled);if(sample.expected===null){expect(event).toBeUndefined();continue;}const value=oracle.get(JSON.stringify(rows))!;expect([value.restored,value.compiled,value.failed].join(":")).toBe(sample.expected);expect(event).toEqual({resource:schema.definitions.Protocol.const.unitPrefix+sample.expected,mode:"shared",elapsedMs:sample.at-fixture.start});}
  expect(createReleaseCompilerUnitProgressV1(undefined)).toBeUndefined();expect(createReleaseCompilerUnitProgressV1("compiler-records")).toBeUndefined();
 }finally{db.close();}
});
