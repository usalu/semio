import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Decimal from "decimal.js";

const vector = JSON.parse(await readFile(new URL("./ifc-original-export.json", import.meta.url), "utf8"));
const { IfcAPI, REAL, IFCWALL } = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();

function normalize(value) {
  if (Array.isArray(value)) return value.map(normalize);
  if (!value || typeof value !== "object") return value;
  if (value.type === REAL && typeof value.value === "string") return { ...value, value: new Decimal(value.value).valueOf() };
  return Object.fromEntries(Object.entries(value).map(([name, member]) => [name, normalize(member)]));
}

function records(model) {
  const ids = api.GetAllLines(model);
  return new Map(Array.from({ length: ids.size() }, (_, offset) => {
    const id = ids.get(offset);
    return [id, normalize(api.GetRawLineData(model, id))];
  }));
}

try {
  const read = suffix => readFile(new URL("./🗑️generated/prototype-preserved-" + suffix + ".ifc", import.meta.url));
  const originalBytes = await read("original");
  assert.ok(originalBytes.includes(vector.comment));
  assert.ok(originalBytes.includes("\r\n"));
  const original = api.OpenModel(originalBytes);
  const edited = api.OpenModel(await read("edited"));
  const id = Number(vector.product);
  for (const [model, name] of [[original, vector.before], [edited, vector.after]]) {
    assert.equal(api.GetModelSchema(model), vector.schema);
    const wall = api.GetLine(model, id);
    assert.equal(wall.type, IFCWALL);
    assert.equal(wall.Name.value, name);
  }
  const expected = records(original);
  expected.get(id).arguments[2].value = vector.after;
  assert.deepEqual(records(edited), expected);
  console.log(JSON.stringify({ records: expected.size, edited: id, commentsInOriginal: true }));
  api.CloseModel(original);
  api.CloseModel(edited);
} finally {
  api.Dispose();
}
