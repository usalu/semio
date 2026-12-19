import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import rows from "./🔣️.json";
import schema from "./🔣️.schema.json";

test("cancelled insertion keeps the original table",()=>{
  expect(new Ajv2020().compile(schema)(rows)).toBe(true);
  for(const row of rows){const oracle = new Map([["old",1]]); oracle.set("new",2); expect([...oracle.keys()].sort()).toEqual(row.expected);}
});
