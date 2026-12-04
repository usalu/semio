import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv from "ajv";

const contract = JSON.parse(readFileSync(new URL("./stdio-cad-descriptor-presence.json", import.meta.url), "utf8"));
const schema = { type: "object", additionalProperties: false, required: ["plugin", "requiredFiles", "cases"], properties: { plugin: { const: "stdio-cad" }, requiredFiles: { const: ["🛂️.descriptor.semio", "🔣️.json"] }, cases: { type: "array", minItems: 3, items: { type: "object", additionalProperties: false, required: ["packReadable", "jsonReadable", "accepted"], properties: { packReadable: {type: "boolean"}, jsonReadable: {type: "boolean"}, accepted: {type: "boolean"} } } } } };

test("Stdio CAD committed descriptor presence is mandatory", () => {
  expect(new Ajv().validate(schema, contract)).toBe(true);
  const source = readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧬️generated-test-contracts/🦀️.rs"), "utf8");
  const roster = source.match(/const DESCRIPTOR_MIGRATED_PLUGINS: &\[&str\] = &\[([^\]]+)\]/)?.[1];
  expect(roster).toBeDefined();
  expect(roster!.match(/"stdio-cad"/g)?.length).toBe(1);
  expect(source).toMatch(/if plugin_id == "stdio-cad" \{[\s\S]*?\/\.\.\/\.\.\/🔣️\.json[\s\S]*?std::fs::read\(json_path\)\.unwrap_or_else/);
  expect(source).toMatch(/Err\(_\) => \{\s*assert!\(!DESCRIPTOR_MIGRATED_PLUGINS\.contains\(&plugin_id\.as_str\(\)\)/);
  const directory = resolve("🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component");
  for (const name of contract.requiredFiles) expect(readFileSync(resolve(directory, name)).length).toBeGreaterThan(0);
  for (const row of contract.cases) expect(row.packReadable && row.jsonReadable).toBe(row.accepted);
});
