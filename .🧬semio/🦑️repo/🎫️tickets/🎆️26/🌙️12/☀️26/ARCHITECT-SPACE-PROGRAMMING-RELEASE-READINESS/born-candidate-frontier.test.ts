import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./born-candidate-frontier.json";
import schema from "./born-candidate-frontier.schema.json";
test("born-candidate settlement funds metadata without allocating again",()=>{expect(new Ajv().validate(schema,fixture)).toBe(true);for(const row of fixture.cases){expect(row.capacity).toBe(0);expect(row.availableItems>=row.items&&row.availableWork>=row.work).toBe(row.mayAdvance)}});
