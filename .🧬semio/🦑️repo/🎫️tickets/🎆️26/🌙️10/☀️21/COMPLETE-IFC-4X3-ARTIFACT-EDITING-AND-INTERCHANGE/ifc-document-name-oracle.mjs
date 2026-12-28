import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Decimal from "decimal.js";

const vector = async path => JSON.parse(await readFile(new URL(path, import.meta.url), "utf8"));
const documentName = await vector("./ifc-document-name.json");
const editions = await vector("./ifc-edition-preview.json");
const { IfcAPI, FILE_NAME, REAL } = createRequire(resolve(process.argv[3], "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();

function normalize(value) {
  if (Array.isArray(value)) return value.map(normalize);
  if (!value || typeof value !== "object") return value;
  if (value.type === REAL && typeof value.value === "string") return { ...value, value: new Decimal(value.value).valueOf() };
  return Object.fromEntries(Object.entries(value).map(([key, member]) => [key, normalize(member)]));
}

function records(model) {
  const rows = api.GetAllLines(model);
  const ids = Array.from({ length: rows.size() }, (_, offset) => rows.get(offset));
  return new Map(ids.map(id => [id, normalize(api.GetRawLineData(model, id))]));
}

const cases = [
  { schema: "IFC4X3_ADD2", fixture: process.argv[2], output: "prototype-document-name.ifc", replacement: documentName.edited },
  ...editions.map(edition => ({ ...edition, output: "ifc-header-" + edition.schema + ".ifc", replacement: "Header-" + edition.schema + ".ifc" })),
];
try {
  for (const { schema, fixture, output, replacement } of cases) {
    const source = api.OpenModel(await readFile(fixture));
    const edited = api.OpenModel(await readFile(new URL("./🗑️generated/" + output, import.meta.url)));
    assert.equal(api.GetModelSchema(source), schema);
    assert.equal(api.GetModelSchema(edited), schema);
    const original = api.GetHeaderLine(source, FILE_NAME);
    const changed = api.GetHeaderLine(edited, FILE_NAME);
    assert.notEqual(original.arguments[0].value, replacement);
    original.arguments[0].value = replacement;
    assert.deepEqual(changed, original);
    const before = records(source);
    assert.deepEqual(records(edited), before);
    console.log(JSON.stringify({ schema, documentName: replacement, records: before.size }));
    api.CloseModel(source);
    api.CloseModel(edited);
  }
} finally {
  api.Dispose();
}
