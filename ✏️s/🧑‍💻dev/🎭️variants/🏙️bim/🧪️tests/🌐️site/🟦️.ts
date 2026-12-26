import { test } from "bun:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import { renderEditorPageV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📄️pages/🟦️.ts";
import { readEmbeddedSiteV1, siteExampleV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🟦️.ts";
import { resolveBootQueryAppRole, resolveBootQueryExampleId } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔗️boot-query/🟦️.ts";
import { loadDevContribution } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import schema from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

const workspace = resolve(import.meta.dir, "../../../../../..");

test("the BIM site declares its editor and accessible pictures", () => {
  const contribution = loadDevContribution(workspace, { devContribution: fixture.contribution })!;
  assert.ok(contribution.site);
  const siteFile = join(workspace, contribution.site);
  const site = JSON.parse(readFileSync(siteFile, "utf8"));
  const validate = new Ajv({ strict: false }).compile({ ...schema, $id: "bim-site-test" });
  assert.equal(validate(site), true, JSON.stringify(validate.errors));
  assert.deepEqual(site.editors.map((editor: { variant: string }) => editor.variant), fixture.variants);
  for (const picture of [site.icon, ...site.editors.map((editor: { picture: string }) => editor.picture)]) {
    assert.match(readFileSync(join(dirname(siteFile), picture), "utf8"), /role="img"[^>]*aria-labelledby="title[\s\S]*<title id="title">[^<]+<\/title>/u);
  }
});

test("the root loading page keeps its languages, explicit example, and viewer role", () => {
  const contribution = loadDevContribution(workspace, { devContribution: fixture.contribution })!;
  const site = JSON.parse(readFileSync(join(workspace, contribution.site!), "utf8"));
  const html = renderEditorPageV1('<html lang="en"><head><title>Shell</title></head><body><div id="root"></div></body></html>', site, "bim");
  const { window } = new JSDOM(html, { url: "https://bim.semio-tech.com/?example=house&role=viewer" });
  assert.equal(window.document.documentElement.hasAttribute("lang"), false);
  const languages = [...window.document.querySelectorAll('[data-site-loading] [role="status"] [lang]')].map(span => span.getAttribute("lang"));
  assert.deepEqual(languages, ["en", "de"]);
  const example = siteExampleV1(readEmbeddedSiteV1(window.document));
  assert.equal(example, "demo");
  assert.equal(resolveBootQueryExampleId(window.location.search, example), "house");
  assert.equal(resolveBootQueryAppRole(window.location.search, undefined), "viewer");
});
