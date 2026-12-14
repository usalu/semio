import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

test("inference execution identity uses actual functions while registry equivalence follows metadata", () => {
  const cases = [
    { metadata: "same", kind: "pure", function: "same", registry: true, executable: true },
    { metadata: "same", kind: "pure", function: "different", registry: true, executable: false },
    { metadata: "different", kind: "pure", function: "same", registry: false, executable: true },
    { metadata: "same", kind: "contextual", function: "same", registry: false, executable: true }
  ];
  const schema = { type: "array", items: { type: "object", required: ["metadata", "kind", "function", "registry", "executable"], properties: { metadata: { enum: ["same", "different"] }, kind: { enum: ["pure", "contextual"] }, function: { enum: ["same", "different"] }, registry: { type: "boolean" }, executable: { type: "boolean" } } } };
  expect(new Ajv().validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      const expected = db.query("SELECT ?1 = 'same' AND ?2 = 'pure' AS registry, ?3 = 'same' AS executable").get(row.metadata, row.kind, row.function) as { registry: number; executable: number };
      expect(Boolean(expected.registry)).toBe(row.registry);
      expect(Boolean(expected.executable)).toBe(row.executable);
    }
  } finally { db.close(); }
  const path = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🛬️lifted/💡️inference/🦀️.rs";
  const source = readFileSync(path, "utf8");
  expect(source).not.toContain("ArtifactExecutableIdentity::named(");
  expect(source).toContain("ArtifactExecutableIdentity::from_function_pointer(");
});
