/** 🔬 Checks ratio limits even when the binary editor number rounds to an endpoint. */
import { expect,test } from "bun:test";
import Decimal from "decimal.js";
import { resolve } from "node:path";
import vectors from "./ifc-ratio-boundary-cases.json";

const {editPropertyScalar}=await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/properties.ts"));

test("normalized ratio admission respects the original decimal before rounding",()=>{
  for(const vector of vectors.cases){
    const value=new Decimal(vector.input.replace(",","."));
    expect(value.lt(0)||value.gt(1)).toBe(vector.rejected);
    const apply=()=>editPropertyScalar({kind:"real",type:vectors.type},vector.input,vector.language);
    if(vector.rejected)expect(apply).toThrow("property.normalized-ratio");
    else expect(apply).not.toThrow();
  }
});
