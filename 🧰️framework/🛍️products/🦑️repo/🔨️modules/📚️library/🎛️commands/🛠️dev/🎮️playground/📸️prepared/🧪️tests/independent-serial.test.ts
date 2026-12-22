import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./independent-serial.json" with {type:"json"};
import schema from "../🧬️schema/serial-growth.json" with {type:"json"};
import {preparedIndependentSerialGrowthV1} from "../serial-growth.ts";

test("independent boot requires explicit declared eligibility and serial resources",()=>{
 const shape={type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["variant","renderer","profile","jobs","offload","independent"],additionalProperties:false,properties:{variant:{type:"string"},renderer:{type:"string"},profile:{type:"string"},jobs:{type:"string"},offload:{type:"string"},sourceCutDigest:{type:"string"},independent:{type:"boolean"}}}}}};
 expect(new Ajv({strict:true}).validate(shape,fixture)).toBe(true);
 const db=new Database(":memory:"),policy=schema.definitions.Policy.const;
 try{for(const row of fixture.cases){
  const expected=Boolean(db.query("select ?1=?2 and ?3=?4 and exists (select 1 from json_each(?5) where json_extract(value,'$.variant')=?6 and (json_extract(value,'$.renderer') is null or json_extract(value,'$.renderer')=?7) and (json_extract(value,'$.profile') is null or json_extract(value,'$.profile')=?8) and (json_extract(value,'$.retained') is null or (length(?9)=64 and ?9 not glob '*[^0-9a-f]*')))").values(row.jobs,policy.jobs,row.offload,policy.offload,JSON.stringify(policy.independentVariants),row.variant,row.renderer,row.profile,"sourceCutDigest" in row?row.sourceCutDigest:null)[0]![0]);
  expect(expected).toBe(row.independent);
  expect(preparedIndependentSerialGrowthV1(row,{CARGO_BUILD_JOBS:row.jobs,SEMIO_OFFLOAD:row.offload})).toBe(expected);
 }}finally{db.close();}
});
