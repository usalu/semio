import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv from "ajv";

test("Stdio CAD native freshness checks the assembled JSON projection", () => {
  const contract = JSON.parse(readFileSync(new URL("./stdio-cad-json-freshness.json", import.meta.url), "utf8"));
  const schema = { type: "object", required: ["assembled", "cases"], properties: { assembled: { type: "object", required: ["label"], properties: { label: { type: "string" } } }, cases: { type: "array", minItems: 3, items: { type: "object", required: ["json", "fresh"], properties: { json: { type: "string" }, fresh: { type: "boolean" } } } } } };
  expect(new Ajv().validate(schema, contract)).toBe(true);
  for (const row of contract.cases) {
    let value; try { value = JSON.parse(row.json); } catch { value = undefined; }
    expect(value !== undefined && JSON.stringify(value) === JSON.stringify(contract.assembled)).toBe(row.fresh);
  }
  const macro = readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧬️generated-test-contracts/🦀️.rs"), "utf8");
  const implementation = readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🛂️describe/🦀️.rs"), "utf8");
  expect(macro).toMatch(/descriptor_json_freshness_fault\(&assembled,\s*&committed_json\)/);
  expect(implementation).toMatch(/pub fn descriptor_json_freshness_fault[\s\S]*?CanonicalDescriptorValue::catalog_json/);
});
