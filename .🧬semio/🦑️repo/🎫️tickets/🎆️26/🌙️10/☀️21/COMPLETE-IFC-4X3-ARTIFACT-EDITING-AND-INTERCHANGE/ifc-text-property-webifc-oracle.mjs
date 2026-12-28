import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Decimal from "decimal.js";

const vector = JSON.parse(await readFile(new URL("./ifc-text-property-edit.json", import.meta.url), "utf8"));
const { IfcAPI, REAL, IFCIDENTIFIER, IFCPROPERTYSET, IFCPROPERTYSINGLEVALUE, IFCRELDEFINESBYPROPERTIES } =
  createRequire(resolve(process.argv[4], "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();

function normalize(value) {
  if (Array.isArray(value)) return value.map(normalize);
  if (!value || typeof value !== "object") return value;
  if (value.type === REAL && typeof value.value === "string") return { ...value, value: new Decimal(value.value).valueOf() };
  return Object.fromEntries(Object.entries(value).map(([key, member]) => [key, normalize(member)]));
}

function records(model) {
  const ids = api.GetAllLines(model);
  const rows = new Map();
  for (let offset = 0; offset < ids.size(); offset++) {
    const id = ids.get(offset);
    rows.set(id, normalize(api.GetRawLineData(model, id)));
  }
  return rows;
}

try {
  const original = api.OpenModel(await readFile(process.argv[2]));
  const edited = api.OpenModel(await readFile(process.argv[3]));
  for (const [model, nominal] of [[original, vector.original], [edited, vector.edited]]) {
    assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
    const property = api.GetLine(model, vector.property);
    const set = api.GetLine(model, vector.set);
    const relation = api.GetLine(model, vector.relation);
    assert.equal(property.type, IFCPROPERTYSINGLEVALUE);
    assert.equal(property.Name.value, vector.name);
    assert.equal(property.NominalValue.name, "IFCIDENTIFIER");
    assert.equal(property.NominalValue.value, nominal);
    assert.equal(set.type, IFCPROPERTYSET);
    assert.equal(set.Name.value, vector.setName);
    assert.deepEqual(set.HasProperties.map(handle => handle.value), [vector.property]);
    assert.equal(relation.type, IFCRELDEFINESBYPROPERTIES);
    assert.deepEqual(relation.RelatedObjects.map(handle => handle.value), [Number(vector.product)]);
    assert.equal(relation.RelatingPropertyDefinition.value, vector.set);
  }
  const expected = records(original);
  const nominal = expected.get(vector.property).arguments[2];
  assert.equal(nominal.typecode, IFCIDENTIFIER);
  nominal.value = vector.edited;
  assert.deepEqual(records(edited), expected);
  console.log(JSON.stringify({ records: expected.size, property: vector.property, value: vector.edited }));
  api.CloseModel(original);
  api.CloseModel(edited);
} finally {
  api.Dispose();
}
