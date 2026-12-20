import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { hubSchemaExport } from "../../../../../../../🌎️hub/🤝️integration-harness/🟦️.ts";
import fixture from "./hub-schema-roots-fixture.json" with { type: "json" };

test("schema validators retain each checkout's catalog and references", () => {
  const generated = join(import.meta.dir, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const scratch = mkdtempSync(join(generated, "schema-roots-"));
  const catalogPath = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️schema-catalog.json";
  const prefix = "https://json.schemas.assets.semio-tech.com/";
  const write = (root: string, path: string, value: unknown) => { const file = join(root, path); mkdirSync(join(file, ".."), { recursive: true }); writeFileSync(file, JSON.stringify(value)); };
  try {
    for (const row of fixture.cases) {
      const root = join(scratch, row.root), scopePath = `modules/${row.root}`, dependency = `${prefix}hub/dependency/schema.json`;
      write(root, catalogPath, { scopes: { "hub.sample": { path: scopePath, formats: { "🔣️jsonschema": "schema.json" }, dependsOn: ["hub.dependency"] }, "hub.dependency": { path: "dependency", formats: { "🔣️jsonschema": "schema.json" }, dependsOn: [] } } });
      write(root, `${scopePath}/schema.json`, { $schema: "http://json-schema.org/draft-07/schema#", $id: `${prefix}hub/sample/schema.json`, $defs: { Value: { $ref: `${dependency}#/$defs/Value` } } });
      write(root, "dependency/schema.json", { $schema: "http://json-schema.org/draft-07/schema#", $id: dependency, $defs: { Value: { type: row.type }, Recursive: { $ref: `${prefix}hub/sample/schema.json#/$defs/Value` } } });
      const validate = hubSchemaExport(root, "schema://hub.sample/Value"), oracle = new Ajv().compile({ type: row.type });
      for (const value of [row.valid, row.invalid]) expect(validate(value)).toBe(oracle(value));
      expect(validate(row.valid)).toBe(true);
      expect(validate(row.invalid)).toBe(false);
    }
    for (const row of fixture.cases) expect(hubSchemaExport(join(scratch, row.root), "schema://hub.sample/Value")(row.valid)).toBe(true);
  } finally { rmSync(scratch, { recursive: true, force: true }); }
});
