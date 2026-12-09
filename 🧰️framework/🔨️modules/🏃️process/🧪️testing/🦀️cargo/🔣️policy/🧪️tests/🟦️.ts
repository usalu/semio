import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readCargoTestPolicyV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const serialized=(value:unknown):Record<string,string>=>({SEMIO_CARGO_TEST_POLICY:JSON.stringify(value)});

test("every stored policy equals the Ajv-admitted document and the SQLite-extracted budget of its level",()=>{
 const ajv=new Ajv({strict:true}),admit=ajv.compile(schema),db=new Database(":memory:");
 try{
  for(const policy of fixture.policies){
   expect(admit(policy),policy.level).toBe(true);
   expect(readCargoTestPolicyV1(serialized(policy))).toEqual(policy as unknown as ReturnType<typeof readCargoTestPolicyV1>);
   const found=db.query("select json_extract(?1,'$.assertionBudgets.'||json_extract(?1,'$.level')) as budget").get(JSON.stringify(policy)) as {budget:number};
   expect(readCargoTestPolicyV1(serialized(policy)).assertionBudgets[policy.level as keyof typeof policy.assertionBudgets],policy.level).toBe(found.budget);
  }
 }finally{db.close();}
});

test("the level and the coverage flag of the environment override the stored policy",()=>{
 const base=fixture.policies[0]!;
 for(const row of fixture.overrides){
  const environment={...serialized({...base,coveragePath:"/owner/report.lcov"}),...(row.level===null?{}:{SEMIO_TEST_LEVEL:row.level}),...(row.coverage===null?{}:{SEMIO_COVERAGE:row.coverage})},policy=readCargoTestPolicyV1(environment);
  expect<string>(policy.level,row.name).toBe(row.expectedLevel??base.level);
  expect(policy.coverageEnabled,row.name).toBe(row.expectedCoverage??base.coverageEnabled);
 }
});

test("an absent, unknown or out-of-range policy is refused exactly as the schema refuses it",()=>{
 const ajv=new Ajv({strict:true}),admit=ajv.compile(schema),base=fixture.policies[0]!;
 for(const row of fixture.refusals){
  if("environment" in row){expect(()=>readCargoTestPolicyV1(row.environment as Record<string,string>),row.name).toThrow(row.message);continue;}
  const mutated={...base,...row.mutation};
  expect(admit(mutated),row.name).toBe(false);
  expect(()=>readCargoTestPolicyV1(serialized(mutated)),row.name).toThrow();
 }
});
