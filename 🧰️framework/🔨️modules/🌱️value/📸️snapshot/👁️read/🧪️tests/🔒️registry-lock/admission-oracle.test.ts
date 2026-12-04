import { expect, test } from "bun:test";
import { semioSchemaAjvV1 } from "@semio-tech/schema-ts/oracles/validator";
import fixture from "./admission-cases.json" with { type: "json" };
import schema from "./admission-schema.json" with { type: "json" };

test("the admission boundary fixture matches the independent schema and lifecycle model", () => {
  expect(semioSchemaAjvV1({ strict: true }).compile(schema)(fixture)).toBe(true);
  const transient = new Set(["busy", "full"]);
  const terminal = new Set(["generation-exhausted", "released", "revoked", "exhausted"]);
  for (const row of [...fixture.lease, ...fixture.authority]) {
    expect(transient.has(row.state) || terminal.has(row.state)).toBe(true);
    expect(row.kind).toBe(transient.has(row.state) ? "ownershipLimit" : "invariantViolated");
  }
});
