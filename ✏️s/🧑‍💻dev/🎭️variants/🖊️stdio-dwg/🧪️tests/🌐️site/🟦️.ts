import { expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import schema from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json";
import contribution from "../../🧬️schema/🔣️.json";
import site from "../../🌐️site/🔣️.json";

/** 🌐️ The DWG site declaration satisfies the site schema (our validator agrees with Ajv), shows only declared variants and owns every picture it names, in English and German. */
test("DWG site declaration is complete", () => {
  const { $schema: _draft, "x-semio-host-limits": _limits, ...portable } = schema as Record<string, unknown>;
  const independent = new Ajv({ strict: false }).compile(portable);
  expect(independent(site)).toBe(true);
  expect(validateJsonSchemaSubset(schema, site)).toEqual([]);
  const broken = { ...site, title: { en: site.title.en } };
  expect(independent(broken)).toBe(false);
  expect(validateJsonSchemaSubset(schema, broken)).not.toEqual([]);
  for (const editor of site.editors) expect(contribution.components.variants).toContain(editor.variant);
  for (const picture of [site.icon, ...site.editors.map((editor) => editor.picture)]) expect(existsSync(join(import.meta.dirname, "../../🌐️site", picture))).toBe(true);
});
