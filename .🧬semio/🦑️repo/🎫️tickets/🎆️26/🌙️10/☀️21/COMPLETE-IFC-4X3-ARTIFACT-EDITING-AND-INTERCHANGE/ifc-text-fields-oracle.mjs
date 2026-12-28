import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Decimal from "decimal.js";

const [original, download, webIfcPackage] = process.argv.slice(2);
const expected = JSON.parse(await readFile(new URL("./ifc-text-fields.json", import.meta.url), "utf8"));
const { IfcAPI, REAL } = createRequire(resolve(webIfcPackage, "package.json"))("web-ifc");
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
  const base = api.OpenModel(await readFile(original));
  const edited = api.OpenModel(await readFile(download));
  assert.equal(api.GetModelSchema(base), "IFC4X3_ADD2");
  assert.equal(api.GetModelSchema(edited), "IFC4X3_ADD2");
  const id = Number(expected.entity);
  const updated = api.GetLine(edited, id);
  for (const [name, field] of [["Name", "name"], ["Description", "description"], ["ObjectType", "objectType"], ["Tag", "tag"]]) {
    assert.equal(updated[name].value, expected.fields[field]);
  }
  const before = records(base), after = records(edited);
  for (const index of [3, 4, 7]) before.get(id).arguments[index] = after.get(id).arguments[index];
  assert.deepEqual(after, before);
  console.log(JSON.stringify({ records: after.size, id, fields: expected.fields }));
  api.CloseModel(base);
  api.CloseModel(edited);
} finally {
  api.Dispose();
}
