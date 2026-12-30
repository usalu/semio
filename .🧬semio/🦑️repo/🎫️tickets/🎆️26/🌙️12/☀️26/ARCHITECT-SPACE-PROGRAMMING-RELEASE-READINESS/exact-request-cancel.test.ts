import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./exact-request-cancel.json";
import schema from "./exact-request-cancel.schema.json";
test("only funded exact original inert requests are marked",()=>{expect(new Ajv().validate(schema,fixture)).toBe(true);for(const row of fixture.cases)expect(row.inert&&row.recognized&&row.source&&row.funded).toBe(row.marked)});
