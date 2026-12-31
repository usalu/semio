/** 🧪 Cross-checks the native depth unit response against an independent JSON Schema parser. */
import Ajv from "ajv";
import {expect, test} from "bun:test";
import schema from "./IFC-DEPTH-LENGTH-UNIT.schema.json";
import cases from "./IFC-DEPTH-LENGTH-UNIT-CASES.json";
import {depthLengthSymbol,nativeDepthConversion,readDepthLengthUnit} from "./ifc-depth-length-unit.ts";

test("unit metadata matches the language-neutral depth wire contract",()=>{
  const valid=new Ajv({strict:true}).compile(schema);
  for(const entry of cases.accepted){
    expect(valid(entry.wire)).toBe(true);
    const unit=readDepthLengthUnit(entry.wire);
    expect(unit).toEqual(entry.wire);
    if(!unit)throw Error("unit refused");
    expect(depthLengthSymbol(unit)).toBe(entry.symbol);
  }
  for(const entry of cases.refused){
    expect(valid(entry)).toBe(false);
    expect(readDepthLengthUnit(entry)).toBeUndefined();
  }
  expect(nativeDepthConversion("INCH","127","5000")?.symbol).toBe("in");
  expect(nativeDepthConversion(" Feet ","381","1250")?.symbol).toBe("ft");
  expect(nativeDepthConversion("Not an inch","127","5000")).toBeUndefined();
  expect(nativeDepthConversion("inch","104857600000000001","4128251968503937000")).toBeUndefined();
});
