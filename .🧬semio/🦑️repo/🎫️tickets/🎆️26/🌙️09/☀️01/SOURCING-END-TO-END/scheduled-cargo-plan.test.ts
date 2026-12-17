import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./scheduled-cargo-plan.json";
import {planScheduledCargoV1,scheduledCargoWorkV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts";
import {cargoPlanInWorkerV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🦀️fingerprint/🟦️.ts";
test("the scheduled worker combines the Cargo fingerprint and the existing reservation",async()=>{
 const db=new Database(":memory:"),sql=db.query("select json_extract(?1,'$[0]')='--' and json_extract(?1,'$[1]')='metadata' as script");
 for(const row of cases){
  expect(Boolean((sql.get(JSON.stringify(row.args)) as {script:number}).script)).toBe(row.script);
  const plan=await planScheduledCargoV1('/nonexistent','/nonexistent',row.args,{});
  const work=await scheduledCargoWorkV1('/nonexistent','/nonexistent',row.args,{});
  expect(plan.class==='script').toBe(row.script);expect(plan.estimate).toEqual(work.estimate);
  expect(plan.fingerprint).toMatch(/^unresolved:[a-f0-9-]{36}$/u);
 }
 db.close();
});
test("the worker transports a valid plan through its real entry",async()=>{
 const plan=await cargoPlanInWorkerV1('/nonexistent','/nonexistent',['--','metadata'],{});
 expect(plan.class).toBe('script');expect(plan.fingerprint).toMatch(/^unresolved:[a-f0-9-]{36}$/u);
 expect(Number.isSafeInteger(plan.estimate.floorMegabytes)).toBe(true);
});
