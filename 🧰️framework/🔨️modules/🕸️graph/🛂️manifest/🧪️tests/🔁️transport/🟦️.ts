/** 🔁️ Checks the property value transport against an independent JSON Schema validator. */
import { test, expect } from "bun:test";
import Ajv from "ajv";
import value from "../../../../🌱️value/🧬️schema/🔣️.json";
import property from "../../🌱️value/🧬️schema/🔣️.json";
import fixture from "../🧫️fixtures/🔁️transport/🔣️.json";

const ajv = new Ajv({ strict: false }).addSchema(value).addSchema(property);

test("the transport admits the exact and the plain form, the exact definition only its own", () => {
  const exact = ajv.compile({ $ref: property.$id });
  const transport = ajv.compile({ $ref: `${property.$id}#/$defs/PropertyValueTransport` });
  for (const row of fixture.cases) {
    expect(exact(row.value), row.name).toBe(row.exact);
    expect(transport(row.value), row.name).toBe(row.transport);
  }
});
