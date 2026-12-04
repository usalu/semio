import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {testFileVitestChildEnvironmentV1,testFileVitestEnvironmentV1} from "../🏃️run/🟦️.ts";
import {repositoryVitestPolicyV1} from "../../../🏃️process/📋️context/🔣️policy/🟦️.ts";
import vectors from "./vitest-level-vectors.json";
import schema from "./vitest-level-vectors.schema.json";

test("test-file policy and child share one effective Vitest level",()=>{
 expect(new Ajv({allowUnionTypes:true}).validate(schema,vectors)).toBe(true);
 const db=new Database(":memory:");
 for(const row of vectors){
  const env={...row.env,SEMIO_TEST_LEVEL:row.env.SEMIO_TEST_LEVEL??undefined};
  const effective=testFileVitestEnvironmentV1(env);
  const oracle=db.query("select case when ? in (?, ?, ?, ?) then ? else ? end as level").get(env.SEMIO_TEST_LEVEL??null,"fundamental","quick","long","exhaustive",env.SEMIO_TEST_LEVEL??null,"long") as {level:string};
  expect(Object.values(oracle)[0],row.id).toBe(row.level);
  expect(effective.SEMIO_TEST_LEVEL,row.id).toBe(row.level);
  expect(repositoryVitestPolicyV1(import.meta.dir,effective).budgetMs,row.id).toBe(row.budget);
  expect(effective.SEMIO_TEST_BUDGET_MS,row.id).toBe(row.env.SEMIO_TEST_BUDGET_MS);
  const child=testFileVitestChildEnvironmentV1(effective,{SEMIO_TEST_LEVEL:"fundamental",SEMIO_TEST_BUDGET_MS:"15000",SEMIO_VITEST_POLICY:"issued"});
  expect(child.SEMIO_TEST_LEVEL,row.id).toBe(row.level);
  expect(child.SEMIO_TEST_BUDGET_MS,row.id).toBe(row.env.SEMIO_TEST_BUDGET_MS);
  expect(child.SEMIO_VITEST_POLICY,row.id).toBe("issued");
 }
 db.close();
});
