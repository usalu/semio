/** 🔢 Verifies stable IFC numeric validation codes with an independent decimal oracle. */
import { expect,test } from "bun:test";
import Decimal from "decimal.js";
import { resolve } from "node:path";
import vectors from "./ifc-numeric-feedback-cases.json";

const {editPropertyScalar}=await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/properties.ts"));
const types={9910:"IFCINTEGER",9911:"IFCPOSITIVELENGTHMEASURE",9912:"IFCNORMALISEDRATIOMEASURE"} as const;

test("locale-aware property checks preserve the reason for refusing invalid input",()=>{
  for(const row of vectors.cases){
    const type=types[row.id as keyof typeof types];
    const decimal=row.input.replace(",",".");
    const apply=()=>editPropertyScalar({kind:type==="IFCINTEGER"?"integer":"real",type},row.input,row.lang);
    expect(apply).toThrow(row.code);
    switch(row.code){
      case "property.numeric-length": expect(decimal.length).toBeGreaterThan(128); break;
      case "property.integer": expect(new Decimal(decimal).isInteger()).toBe(false); break;
      case "property.integer-range": expect(new Decimal(decimal).gt("9223372036854775807")).toBe(true); break;
      case "property.real": expect(()=>new Decimal(decimal)).toThrow(); break;
      case "property.real-range": expect(new Decimal(decimal).gt(Number.MAX_VALUE)).toBe(true); break;
      case "property.real-underflow": expect(new Decimal(decimal).lt(Number.MIN_VALUE)).toBe(true); break;
      case "property.positive-length": expect(new Decimal(decimal).lte(0)).toBe(true); break;
    }
  }
});
