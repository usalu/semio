import {expect, test} from "bun:test";
import Ajv from "ajv";
import schema from "./parametric-command.schema.json";
import fixture from "./parametric-command.fixture.json";
const validate = new Ajv().compile(schema);
test("parametric proposed command argument boundary", () => { for (const law of fixture) expect(validate(law.value), JSON.stringify(law.value)).toBe(law.valid); });
