/** 🎯️ Explicit case execution must name a case that matches discovery. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { caseSelectionProblem } from "../../🔍️discovery/🎛️selection/🟦️.ts";
import fixture from "../🧫️fixtures/🎯️case-selection/🔣️.json";

const reference = new Ajv().compile(fixture.schema);

for (const row of fixture.cases) {
  test(row.name, () => {
    expect(reference(row.selection)).toBe(row.accepted);
    const problem = caseSelectionProblem(row.arguments, row.selection.matched);
    expect(problem === undefined).toBe(row.accepted);
    if (row.problem !== undefined) expect(problem).toContain(row.problem);
  });
}

test("an explicitly selected parity run requires executed evidence for every case and oracle",async()=>{
 const {testRunExitCode}=await import("../../📈️reporting/🟦️.ts");
 const accepts=new Ajv().compile(fixture.executionEvidence.schema);
 for(const row of fixture.executionEvidence.cases){
  const summary={passed:row.passed,failed:0,errored:0,problems:[],oracleUnavailable:Array.from({length:row.unavailable},()=>({caseDir:"case",oracle:"reference",missing:["reference"]}))};
  expect(testRunExitCode(summary,row.unexercised)).toBe(accepts(row)?0:1);
  expect(testRunExitCode({...summary,failed:1},row.unexercised)).toBe(1);
 }
});
