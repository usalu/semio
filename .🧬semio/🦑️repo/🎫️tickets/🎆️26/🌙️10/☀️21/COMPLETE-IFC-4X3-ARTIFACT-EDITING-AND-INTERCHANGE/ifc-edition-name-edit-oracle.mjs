import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Decimal from "decimal.js";

const vector = async path => JSON.parse(await readFile(new URL(path, import.meta.url), "utf8"));
const expected = await vector("./ifc-edition-preview.json");
const names = await vector("./ifc-edition-name-edit.json");
const capture = process.argv[3];
const { IfcAPI, REAL } = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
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

try {
  for (const { schema, fixture, entityId, label } of expected) {
    const original = api.OpenModel(await readFile(fixture));
    const filename = "ifc-edited-" + schema + ".ifc";
    const download = capture ? resolve(capture, filename) : new URL("./🗑️generated/" + filename, import.meta.url);
    const edited = api.OpenModel(await readFile(download));
    const id = Number(entityId);
    assert.equal(api.GetModelSchema(original), schema);
    assert.equal(api.GetModelSchema(edited), schema);
    assert.equal(api.GetLine(original, id).Name.value, label);
    assert.equal(api.GetLine(edited, id).Name.value, names[schema]);
    const before = records(original), after = records(edited);
    before.get(id).arguments[2].value = names[schema];
    assert.deepEqual(after, before);
    console.log(JSON.stringify({ schema, id, label: names[schema], records: before.size }));
    api.CloseModel(original);
    api.CloseModel(edited);
  }
} finally {
  api.Dispose();
}
