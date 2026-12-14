import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "../🧬️schema.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import {cargoWorkspaceProgressLabelV1, type CargoWorkspaceProgressV1} from "../🟦️.ts";

test("cargo phases have distinct public labels without private paths",()=>{
 const valid=new Ajv2020().compile(schema);
 expect(new Set(cases.map(row=>row.operation)).size).toBe(schema.enum.length);
 for(const row of cases){
  expect(valid(row.operation)).toBe(true);
  const actual=cargoWorkspaceProgressLabelV1({operation:row.operation as CargoWorkspaceProgressV1["operation"],path:"private-path",completedOperations:row.count});
  expect(actual).toBe(row.label);expect(actual).not.toContain("private-path");
 }
 expect(valid("unknown")).toBe(false);
});
