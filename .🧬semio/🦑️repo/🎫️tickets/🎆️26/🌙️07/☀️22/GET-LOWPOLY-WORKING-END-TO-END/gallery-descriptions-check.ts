import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { resolve } from "node:path";

const { TreeItem } = await import(resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🍃️item/🟦️.tsx"));

const root = "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧱️gallery/";
const rows = JSON.parse(readFileSync(root + "🔣️descriptions.json", "utf8"));
const schema = JSON.parse(readFileSync(root + "🧬️descriptions.schema.json", "utf8"));
const validate = new Ajv().compile(schema);
assert.equal(validate(rows), true, JSON.stringify(validate.errors));
assert.deepEqual(Object.keys(rows).sort(), ["tree", "house", "car", "character", "crate", "forest-pavilion", "market-square", "hexagonal-cut-concrete-forest-left"].sort());
for (const [id, row] of Object.entries(rows) as [string, { en: string; de: string }][]) {
  assert.notEqual(row.en, row.de);
  for (const locale of ["en", "de"] as const) {
    assert.notEqual(row[locale], id);
    assert.ok(Buffer.byteLength(row[locale]) <= 512);
    const markup = renderToStaticMarkup(React.createElement(TreeItem, { id, label: id, description: row[locale] }));
    assert.ok(markup.includes(row[locale]) && markup.includes("tree-description"), id + ":" + locale);
  }
}
console.log("Eight examples have valid EN/DE descriptions rendered by TreeItem");
