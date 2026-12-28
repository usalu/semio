import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Decimal from "decimal.js";

const vector = JSON.parse(await readFile(new URL("./ifc-scalar-property-edit.json", import.meta.url), "utf8"));
const web = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const api = new web.IfcAPI();
await api.Init();

function normalize(value) {
  if (Array.isArray(value)) return value.map(normalize);
  if (!value || typeof value !== "object") return value;
  if (value.type === web.REAL && typeof value.value === "string") return { ...value, value: new Decimal(value.value).valueOf() };
  return Object.fromEntries(Object.entries(value).map(([key, member]) => [key, normalize(member)]));
}

function rows(model) {
  const ids = api.GetAllLines(model);
  return new Map(Array.from({ length: ids.size() }, (_, offset) => {
    const id = ids.get(offset);
    return [id, normalize(api.GetRawLineData(model, id))];
  }));
}

function rawScalar(property, value) {
  if (property.type === "IFCBOOLEAN") return value === "T";
  if (property.type === "IFCINTEGER") return Number(value);
  return new Decimal(value).valueOf();
}

try {
  const read = suffix => readFile(new URL("./🗑️generated/prototype-scalar-property-" + suffix + ".ifc", import.meta.url));
  const original = api.OpenModel(await read("original"));
  const edited = api.OpenModel(await read("edited"));
  for (const model of [original, edited]) {
    assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
    const relation = api.GetLine(model, vector.relation);
    assert.deepEqual(relation.RelatedObjects.map(handle => handle.value), [vector.product]);
    assert.equal(relation.RelatingPropertyDefinition.value, vector.set);
    assert.deepEqual(api.GetLine(model, vector.set).HasProperties.map(handle => handle.value), vector.properties.map(property => property.id));
    const unit = api.GetLine(model, api.GetLine(model, 17).Unit.value);
    assert.equal(unit.Name.value, "METRE");
    for (const property of vector.properties) {
      assert.equal(api.GetLine(model, property.id).NominalValue.name, property.type);
    }
  }
  const expected = rows(original);
  for (const property of vector.properties) {
    const nominal = expected.get(property.id).arguments[2];
    assert.equal(nominal.typecode, web[property.type]);
    assert.equal(nominal.value, rawScalar(property, property.source));
    nominal.value = rawScalar(property, property.updated);
  }
  assert.deepEqual(rows(edited), expected);
  console.log(JSON.stringify({ records: expected.size, edited: vector.properties.map(property => property.id), metreUnit: 22 }));
  api.CloseModel(original);
  api.CloseModel(edited);
} finally {
  api.Dispose();
}
