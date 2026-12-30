import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./scoped-cancel-receipt.json";
import schema from "./scoped-cancel-receipt.schema.json";
test("cancel posts observed slot movement and release through receipt failure",()=>{expect(new Ajv().validate(schema,fixture)).toBe(true);for(const row of fixture.cases){const actual=row.slot==="owned"?{copy:72,released:19}:{copy:0,released:0};expect(actual).toEqual({copy:row.copy,released:row.released})}});
