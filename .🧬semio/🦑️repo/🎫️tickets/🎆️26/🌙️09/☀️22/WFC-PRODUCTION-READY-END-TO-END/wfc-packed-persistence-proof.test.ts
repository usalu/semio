import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./wfc-packed-persistence-cases.json" with { type: "json" };
import journey from "./wfc-browser-cases.json" with { type: "json" };
import { packedPersistenceProof } from "./wfc-packed-persistence-proof.ts";

test("packed persistence requires a changed seed and the exact reopened document", () => {
  const ajv = new Ajv();
  for (const row of cases) {
    const oracle = ajv.compile({ type: "object", required: ["before", "edited", "reopened"], properties: { before: { type: "object", required: ["schema", "seed"], properties: { schema: { const: "s.wfc." + row.variant }, seed: { not: { const: row.seed } } } }, edited: { type: "object", required: ["schema", "seed"], properties: { schema: { const: "s.wfc." + row.variant }, seed: { const: row.seed } } }, reopened: { const: row.edited } } });
    expect(oracle(row), row.name).toBe(row.expected);
    expect(packedPersistenceProof(row.variant, row.before, row.edited, row.reopened, row.seed), row.name).toBe(row.expected);
  }
});

test("every packed route reuses its declared journey seed form", () => {
  const routes = ["bitmap", "grid2d", "wfc2d", "grid3d", "wfc3d"];
  expect(journey.variants.map(row => row.variant)).toEqual(routes);
  expect(cases.filter(row => row.expected).map(row => row.variant)).toEqual(routes);
  for (const row of journey.variants) {
    const form = row.forms.find(form => "seed" in form.args);
    expect(form?.action).toBe(row.variant === "grid3d" ? "changeSeed" : "change-seed");
    expect(Number(form?.args.seed)).toBe(4001);
  }
});
