import { describe, expect, test } from "vitest";
import Ajv2020 from "ajv/dist/2020.js";
import companions from "./🧫️fixtures/obj-companions.schema.json";
import schema from "./🧫️fixtures/obj-source-extension.schema.json";
import fixture from "./🧫️fixtures/obj-source-extension.cases.json";

const validate = new Ajv2020({ allErrors: true, strict: true }).addSchema(companions, "obj-companions.schema.json").compile(schema);
describe("SEMIO_obj_source extension", () => {
  for (const row of fixture.cases) test(row.name, () => expect(validate(row.value), JSON.stringify(validate.errors)).toBe(row.valid));
});
