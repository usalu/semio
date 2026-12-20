import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import cases from "./silent-gate-owner.json";

test("silent gate diagnostics use their ledger owner through the job facade",()=>{
 const facade=readFileSync(new URL("./🦀️.rs",import.meta.url),"utf8"),db=new Database(":memory:");
 expect((facade.match(/pub use semio_framework_job_context_ledger::\{[^}]*\bStepLedger\b/g)??[]).length).toBe(1);
 expect(facade).not.toContain("pub use semio_framework_job_context_ledger::StepLedger;");
 for(const row of cases){const source=readFileSync(row.path,"utf8");for(const [method,count] of [["clear_silent_gate",row.clear],["silent_gate_text",row.text]] as const){
  const actual=[...source.matchAll(new RegExp(`semio_framework_job::StepLedger::${method}\\(`,"g"))].length;
  expect((db.query("select ? = ? as correct").get(actual,count) as {correct:number}).correct).toBe(1);
  expect(source).not.toContain(`semio_framework_job::StepContext::${method}(`);
 }}db.close();
});
