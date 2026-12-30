import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./scoped-issuance-hash.json";
import schema from "./scoped-issuance-hash.schema.json";
test("a scoped hash stays owned until funded exact issue",()=>{expect(new Ajv().validate(schema,fixture)).toBe(true);for(const row of fixture.cases){const issued=row.grant&&row.matching&&row.settled&&row.registry;expect({issued,retained:!issued}).toEqual({issued:row.issued,retained:row.retained})}});
