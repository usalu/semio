import {cadBrowserPhasesV1} from "./📜️phases.ts";
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️budget.json" with {type:"json"};
import {processTestSuiteRunBudgetV1,readProcessTestTableV1} from "../../../../../../🔨️modules/🏃️process/🧪️testing/🗂️suites/🟦️.ts";

test("preparation and execution budgets retain their distinct bounds",()=>{
 using db=new Database(":memory:");for(const row of cases){const suite=readProcessTestTableV1({version:1,suites:[{id:"budget",budgetMs:row.executionMs,preparationMs:row.preparationMs,typecheck:"none",files:["fixture.ts"]}],codeSuites:[],helpers:[]}).suites[0]!;const oracle=db.query("select ? + ? as total").get(row.preparationMs,row.executionMs) as {total:number};expect(processTestSuiteRunBudgetV1(suite,row.executionMs)).toBe(row.totalMs);expect(oracle.total).toBe(row.totalMs);}
 expect(()=>readProcessTestTableV1({version:1,suites:[{id:"budget",budgetMs:1800000,preparationMs:14400001,typecheck:"none",files:["fixture.ts"]}],codeSuites:[],helpers:[]})).toThrow();
});


test("preparation expires independently and execution starts a fresh deadline",async()=>{
 const first=cadBrowserPhasesV1(new AbortController().signal,15,100);await Bun.sleep(30);expect(first.preparation.aborted).toBe(true);expect(()=>first.beginExecution()).toThrow();first.dispose();
 const second=cadBrowserPhasesV1(new AbortController().signal,100,15),execution=second.beginExecution();expect(execution.aborted).toBe(false);await Bun.sleep(30);expect(execution.aborted).toBe(true);expect(second.preparation.aborted).toBe(false);second.dispose();
 const parent=new AbortController(),third=cadBrowserPhasesV1(parent.signal,100,100),running=third.beginExecution();parent.abort();expect(running.aborted).toBe(true);third.dispose();
});
