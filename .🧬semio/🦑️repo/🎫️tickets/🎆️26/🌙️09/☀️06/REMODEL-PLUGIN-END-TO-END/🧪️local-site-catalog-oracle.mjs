import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Ajv from "ajv";
import { join } from "pathe";

const leaf = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧭️selection";
const { localSiteCatalogRootV1 } = await import(resolve(leaf, "🟦️.ts"));
const cases = JSON.parse(await readFile(resolve(leaf, "🧪️tests/🧫️cases.json"), "utf8"));
const products = "/products";
const catalog = (variant) => join(products, "browser/release/static-sites", variant, "session");
const catalogs = { session: catalog("remodel"), other: catalog("draw"), relative: "browser/release/static-sites/remodel/session" };
const ajv = new Ajv();
for (const fixture of cases) {
  const values = {
    variant: fixture.variant ?? "remodel",
    renderer: fixture.renderer ?? "react",
    profile: fixture.profile ?? "release",
    catalog: catalogs[fixture.catalog],
    hub: fixture.hub,
  };
  const expected = ajv.validate({
    type: "object",
    required: ["catalog"],
    properties: {
      variant: { type: "string", maxLength: 64, pattern: "^[a-z0-9]+(?:-[a-z0-9]+)*$" },
      renderer: { const: "react" },
      profile: { const: "release" },
      catalog: { const: catalog(values.variant) },
      hub: { const: "" },
    },
  }, values);
  assert.equal(expected, fixture.accepted, fixture.name);
  const select = () => localSiteCatalogRootV1(products, values.variant, values.renderer, values.profile, values.catalog, values.hub);
  if (expected) assert.equal(select(), catalog(values.variant), fixture.name);
  else assert.throws(select, undefined, fixture.name);
}
console.log(`${cases.length} catalog decisions agree with Ajv and pathe`);
