/** ⚖️ Checks the language-neutral authority vector for native beam resizing. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import schema from "./ifc-native-beam-resize-authority.schema.json";
import vector from "./ifc-native-beam-resize-authority-cases.json";

const validator = new Ajv({ strict: true });
validator.addFormat("ifc-entity-id", value => /^[1-9][0-9]{0,19}$/u.test(value) && BigInt(value) <= 18446744073709551615n);
const validate = validator.compile(schema);

test("beam resize authority shape is strict and bounds entity IDs and dimensions", () => {
  expect(vector.schemaVersion).toBe(1);
  for (const row of vector.cases) expect(Boolean(validate(row.command)), row.name).toBe(row.validShape);
});

test("valid wire shapes still distinguish the expected document revision and app instance", () => {
  for (const row of vector.authority) {
    expect(validate(row.command), row.name).toBe(true);
    const matches = row.command.expectedRevision === vector.canonicalRevision && row.command.instanceId === vector.instanceId;
    expect(matches, row.name).toBe(row.accept);
  }
});
