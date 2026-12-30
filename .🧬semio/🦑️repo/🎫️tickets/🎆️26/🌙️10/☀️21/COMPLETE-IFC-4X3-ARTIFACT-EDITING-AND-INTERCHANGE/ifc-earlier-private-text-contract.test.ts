import {expect,test} from "bun:test";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-earlier-private-text-cases.json";
import schema from "./ifc-earlier-private-text.schema.json";
test("neutral text cases satisfy closed schema and encoded bounds",()=>{const valid=new Ajv({strict:true}).compile(schema);expect(valid(cases)).toBe(true);expect(valid({...cases,extra:true})).toBe(false);expect(cases.cases.map(c=>[c.id,c.encodedBytes,c.expected])).toEqual([["empty",0,"accept"],["multiline",43,"accept"],["limit",32767,"accept"],["over-limit",32768,"refuse"]]);});
