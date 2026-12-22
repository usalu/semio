import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./serial-growth.json" with {type:"json"};
import schema from "../🧬️schema/serial-growth.json" with {type:"json"};
import {preparedSerialCompilerGrowthV1} from "../serial-growth.ts";

test("serial growth matches the declared exact request and resource policy",()=>{
 const db=new Database(":memory:");
 try{
  const policy=schema.definitions.Policy.const;
  expect(new Ajv().validate(schema.definitions.Fixture,fixture)).toBe(true);
  for(const row of fixture.cases){
   const oracle=Boolean(db.query("select ?1=?2 and ?3=?4 and exists (select 1 from json_each(?5) where json_extract(value,'$.variant')=?6 and (json_extract(value,'$.renderer') is null or json_extract(value,'$.renderer')=?7) and (json_extract(value,'$.profile') is null or json_extract(value,'$.profile')=?8) and (json_extract(value,'$.retained') is null or (length(?9)=64 and ?9 not glob '*[^0-9a-f]*')))").values(row.jobs,policy.jobs,row.offload,policy.offload,JSON.stringify(policy.variants),row.variant,row.renderer,row.profile,"sourceCutDigest" in row?row.sourceCutDigest:null)[0]![0]);
   expect(oracle).toBe(row.enabled);
   expect(preparedSerialCompilerGrowthV1(row,{CARGO_BUILD_JOBS:row.jobs,SEMIO_OFFLOAD:row.offload})).toBe(oracle);
  }
 }finally{db.close();}
});
