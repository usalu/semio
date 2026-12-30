import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./scoped-wake-quiescence.json";
import schema from "./scoped-wake-quiescence.schema.json";
test("wake retirement waits for the exact owner and every delivered callback",()=>{expect(new Ajv().validate(schema,fixture)).toBe(true);for(const row of fixture.cases)expect(row.same&&row.senderGone&&row.outstanding===0).toBe(row.retire)});
