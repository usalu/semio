import {test, expect} from "bun:test";
import fixture from "./dwg-classes-work-bound.json" with {type:"json"};
test("empty-section padding alone can exhaust the input-derived snapshot allowance",()=>{
 for(const c of fixture.cases){
  const turns=Math.ceil(c.declaredBytes/c.paddingQuantum),allowance=2*(4*c.inputBytes+4096);
  expect(turns).toBe(c.expectedPaddingTurns);
  expect(allowance).toBe(c.expectedAllowance);
  expect(turns>allowance).toBe(c.exceeds);
 }
});
