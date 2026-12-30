import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "./ifc2x3-shared-fork-command.schema.json";
import vectors from "./ifc2x3-shared-fork-command-cases.json";
test("independent JSON schema validates neutral fork command envelopes",()=>{const validate=new Ajv().compile(schema);for(const row of vectors)expect(validate(row.command)).toBe(row.valid)});
