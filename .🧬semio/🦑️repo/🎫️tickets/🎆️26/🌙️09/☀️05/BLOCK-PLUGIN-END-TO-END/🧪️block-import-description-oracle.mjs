import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const { Validator } = createRequire(process.cwd() + "/package.json")("jsonschema");
const fixture = JSON.parse(readFileSync(new URL("./🔣️block-import-description.json", import.meta.url), "utf8"));
const schema = { type: "object", required: ["archiveFormats", "meshFormats", "description", "editors"], properties: {
  archiveFormats: { type: "array", minItems: 1, items: { type: "string" }, uniqueItems: true },
  meshFormats: { type: "array", minItems: 1, items: { type: "string" }, uniqueItems: true },
  description: { type: "object", required: ["en", "de"], properties: { en: { type: "string", minLength: 1 }, de: { type: "string", minLength: 1 } } },
  editors: { type: "array", minItems: 2, maxItems: 2, items: { type: "string" }, uniqueItems: true },
} };
assert.ok(new Validator().validate(fixture, schema).valid);
const exchange = readFileSync("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🦀️.rs", "utf8");
const declaration = /pub const IMPORT_EXTENSIONS:[^=]+?=\s*\[([^\]]+)\]/u.exec(exchange)?.[1];
assert.ok(declaration, "missing import extension declaration");
const extensions = [...declaration.matchAll(/"\.([a-z0-9]+)"/gu)].map(match => match[1]).sort();
assert.deepEqual(extensions, [...fixture.archiveFormats, ...fixture.meshFormats].map(value => value.toLowerCase()).sort());
const descriptionPattern = /\.action_describe\("openImportSnapshot",\s*LocalizedLabel::native\(("(?:[^"\\]|\\.)*"),\s*("(?:[^"\\]|\\.)*")\)\)/gu;
for (const path of fixture.editors) {
  const source = readFileSync(path, "utf8");
  const matches = [...source.matchAll(descriptionPattern)];
  assert.equal(matches.length, 1, `expected exactly one description: ${path}`);
  const labels = process.argv.includes("--proposed") ? [fixture.description.en, fixture.description.de] : matches[0].slice(1).map(JSON.parse);
  for (const [index, label] of labels.entries()) {
    for (const format of fixture.meshFormats) assert.ok(label.toLowerCase().includes(format.toLowerCase()), `${path} ${index === 0 ? "en" : "de"} omits ${format}`);
    assert.ok(label.includes("JSON") && label.includes("ZIP") && /text/iu.test(label), `${path} omits a snapshot format`);
  }
}
console.log(`3D and 5D ${process.argv.includes("--proposed") ? "proposed" : "live"} descriptions cover the shared picker formats in both languages`);
