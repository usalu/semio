import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./serial-growth.json" with {type:"json"};
import schema from "../🧬️schema/serial-growth.json" with {type:"json"};
import {preparedSerialCompilerGrowthV1,preparedIndependentSerialGrowthV1} from "../serial-growth.ts";

test("serial growth matches the declared exact request and resource policy",()=>{
 const db=new Database(":memory:");
 try{
  const policy=schema.definitions.Policy.const;
  expect(new Ajv().validate({type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["variant","renderer","profile","jobs","offload","enabled","split"],additionalProperties:false,properties:{variant:{type:"string"},renderer:{type:"string"},profile:{type:"string"},jobs:{type:"string"},offload:{type:"string"},enabled:{type:"boolean"},split:{type:"boolean"}}}}}},fixture)).toBe(true);
  for(const row of fixture.cases){
   const oracle=Boolean(db.query("select ?1=?2 and ?3=?4 and exists (select 1 from json_each(?5) where json_extract(value,'$.variant')=?6 and (json_extract(value,'$.renderer') is null or json_extract(value,'$.renderer')=?7) and (json_extract(value,'$.profile') is null or json_extract(value,'$.profile')=?8))").values(row.jobs,policy.jobs,row.offload,policy.offload,JSON.stringify(policy.variants),row.variant,row.renderer,row.profile)[0]![0]);
   expect(oracle).toBe(row.enabled);
   expect(preparedSerialCompilerGrowthV1(row,{CARGO_BUILD_JOBS:row.jobs,SEMIO_OFFLOAD:row.offload})).toBe(oracle);
   const splitOracle=oracle&&Boolean(db.query("select exists (select 1 from json_each(?1) where json_extract(value,'$.variant')=?2 and (json_extract(value,'$.renderer') is null or json_extract(value,'$.renderer')=?3) and (json_extract(value,'$.profile') is null or json_extract(value,'$.profile')=?4))").values(JSON.stringify(policy.independentVariants),row.variant,row.renderer,row.profile)[0]![0]);
   expect(splitOracle).toBe(row.split);
   expect(preparedIndependentSerialGrowthV1(row,{CARGO_BUILD_JOBS:row.jobs,SEMIO_OFFLOAD:row.offload})).toBe(splitOracle);
  }
 }finally{db.close();}
});
