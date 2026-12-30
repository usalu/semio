import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "./ifc2x3-multimember-event.schema.json";
import cases from "./ifc2x3-multimember-event-cases.json";
test("independent JSON schema validates bounded ordered membership envelopes",()=>{const validate=new Ajv().compile(schema);for(const row of cases)expect(validate(row.event)).toBe(row.valid)});
