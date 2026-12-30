import {test,expect} from "bun:test";
import cases from "./ifc2x3-count-cases.json";
import {parseCountNumber} from "./ifc2x3-count-number.ts";
test("IFC NUMBER exact form and signed-zero vectors",()=>{for(const c of cases.numericCases){const result=parseCountNumber(c.input);expect(result.kind).toBe(c.kind);expect(result.token).toBe(c.token)}for(const input of cases.invalid)expect(()=>parseCountNumber(input)).toThrow()});
