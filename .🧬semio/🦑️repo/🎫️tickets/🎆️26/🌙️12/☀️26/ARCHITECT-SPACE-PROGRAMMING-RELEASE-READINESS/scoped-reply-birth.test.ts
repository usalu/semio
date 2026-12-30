import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./scoped-reply-birth.json";
import schema from "./scoped-reply-birth.schema.json";
test("a preborn reply stays in source custody until matching issue",()=>{expect(new Ajv().validate(schema,fixture)).toBe(true);for(const row of fixture.cases){const transferred=row.grant&&row.same&&row.settled&&row.registry;expect({transferred,held:!transferred}).toEqual({transferred:row.transferred,held:row.held})}});
