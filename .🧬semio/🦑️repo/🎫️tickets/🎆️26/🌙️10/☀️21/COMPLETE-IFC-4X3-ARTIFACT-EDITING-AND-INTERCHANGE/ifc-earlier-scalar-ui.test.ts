import {expect,test} from "bun:test";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-earlier-scalar-ui-cases.json";
import schema from "./ifc-earlier-scalar-ui.schema.json";
import {parseScalarDraft} from "./ifc-earlier-property-scalar-ui.ts";
test("scalar draft language-neutral vectors validate",()=>expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true));
for(const item of cases)test(item.type+" "+JSON.stringify(item.input),()=>expect(parseScalarDraft(item.type,item.input)).toEqual(item.expect));
test("long input rejects before regular-expression matching",()=>expect(parseScalarDraft("IFCINTEGER","9".repeat(100000))).toBe(null));
