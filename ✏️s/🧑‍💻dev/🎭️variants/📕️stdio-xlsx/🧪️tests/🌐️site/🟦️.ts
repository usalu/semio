import { test } from "bun:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import Ajv from "ajv";
import { loadDevContribution } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import schema from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

/** 🌐️ The published XLSX site: a valid English and German declaration with titled pictures, and unsupported-browser texts that name the same browsers.
 * @see ../../🌐️site/🔣️.json */
const workspace = resolve(import.meta.dir, "../../../../../..");
const contribution = loadDevContribution(workspace, { devContribution: fixture.contribution })!;
const siteFile = join(workspace, contribution.site!);
const site = JSON.parse(readFileSync(siteFile, "utf8"));

test("the XLSX site declaration is valid and its pictures are accessible", () => {
  const validate = new Ajv({ strict: false }).compile({ ...schema, $id: "xlsx-site-test" });
  assert.equal(validate(site), true, JSON.stringify(validate.errors));
  assert.deepEqual(site.editors.map((editor: { variant: string }) => editor.variant), fixture.variants);
  assert.deepEqual(site.engines, fixture.engines);
  for (const picture of [site.icon, ...site.editors.map((editor: { picture: string }) => editor.picture)]) {
    const file = join(dirname(siteFile), picture);
    assert.ok(existsSync(file), picture);
    assert.match(readFileSync(file, "utf8"), /role="img"[^>]*aria-labelledby="title[\s\S]*<title id="title">[^<]+<\/title>/u, picture);
  }
});

test("every unsupported-browser text names the supporting browsers", () => {
  for (const file of fixture.unsupportedTexts) {
    const texts = JSON.parse(readFileSync(join(workspace, file), "utf8"));
    for (const language of ["en", "de"]) {
      const text: string = (texts.languages ?? texts)[language].unsupported;
      for (const browser of fixture.browsers) assert.ok(text.includes(browser), `${file} ${language}: ${browser}`);
    }
  }
});
