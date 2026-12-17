import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "./original-query-result.schema.json";
import fixture from "./original-query-result.json";
test("original query terminal result schema",()=>{const validate=new Ajv({strict:true}).compile(schema);for(const row of fixture.results)expect(validate(row)).toBe(true);for(const row of fixture.invalid)expect(validate(row)).toBe(false);expect(new TextEncoder().encode(JSON.stringify(fixture.results[2])).length).toBe(fixture.maximumBytes);});
