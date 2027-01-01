/** 🔁️ Checks the property value transport against an independent JSON Schema validator. */
import { test, expect } from "bun:test";
import Ajv from "ajv";
import value from "../../../../🌱️value/🧬️schema/🔣️.json";
import property from "../../🌱️value/🧬️schema/🔣️.json";
import {parsePropertyValue,parsePropertyValueJson,propertyValueToJson} from "../../🌱️value/🟦️.ts";
import fixture from "../🧫️fixtures/🔁️transport/🔣️.json";

const ajv = new Ajv({ strict: false }).addSchema(value).addSchema(property);

test("the transport admits the exact and the plain form, the exact definition only its own", () => {
  const exact = ajv.compile({ $ref: property.$id });
  const transport = ajv.compile({ $ref: `${property.$id}#/$defs/PropertyValueTransport` });
  for (const row of fixture.cases) {
    expect(exact(row.value), row.name).toBe(row.exact);
    expect(transport(row.value), row.name).toBe(row.transport);
  }
});

test("exact values round trip without retyping reserved-looking text",()=>{
 for(const row of fixture.cases.filter(row=>row.exact)){
  const parsed=parsePropertyValueJson(row.value);
  expect(propertyValueToJson(parsePropertyValue(parsed))).toEqual(row.value);
 }
 for(const invalid of [{kind:"integer",value:"+"},{kind:"integer",value:"1e2"},{kind:"bytes",value:[256]},{kind:"bytes",value:[-1]},{kind:"bytes",value:[1.5]}]){
  expect(()=>parsePropertyValueJson(invalid)).toThrow();
  expect(ajv.compile({$ref:property.$id})(invalid)).toBe(false);
 }
 const source=new Uint8Array([0,255]),copy=parsePropertyValue({kind:"bytes",value:source});source[0]=1;
 expect(copy).toEqual({kind:"bytes",value:new Uint8Array([0,255])});
});
