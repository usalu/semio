import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./job-completion-collision.json";
import schema from "./job-completion-collision.schema.json";
test("only an issued same-instance job slot accepts request-job completion",()=>{expect(new Ajv().validate(schema,fixture)).toBe(true);for(const row of fixture.cases)expect(row.origin==="request"&&row.slot==="job"&&row.sameInstance).toBe(row.deliver)});
