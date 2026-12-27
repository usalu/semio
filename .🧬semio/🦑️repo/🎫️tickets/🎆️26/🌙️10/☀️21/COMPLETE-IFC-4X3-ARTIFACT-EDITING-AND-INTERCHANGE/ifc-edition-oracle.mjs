import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Decimal from "decimal.js";

const [standards, fixture, packageRoot] = process.argv.slice(2);
const { IfcAPI, FILE_NAME, REAL } = createRequire(resolve(packageRoot, "package.json"))("web-ifc");
const { decodeIfc4, encodeIfc4 } = await import(pathToFileURL(resolve(standards, "4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts")));
const { decodeIfc2x3, encodeIfc2x3 } = await import(pathToFileURL(resolve(standards, "🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts")));
const { otherEditions } = JSON.parse(await readFile(fixture, "utf8"));

const api = new IfcAPI();
await api.Init();

function normalizeValue(value) {
  if (Array.isArray(value)) return value.map(normalizeValue);
  if (value === null || typeof value !== "object") return value;
  if (value.type === REAL && typeof value.value === "string") {
    return { ...value, value: new Decimal(value.value).valueOf() };
  }
  return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, normalizeValue(item)]));
}

function readModel(bytes, schema, filename, productId) {
  const id = api.OpenModel(Buffer.from(bytes));
  assert.ok(id >= 0);
  try {
    assert.equal(api.GetModelSchema(id), schema);
    assert.equal(api.GetHeaderLine(id, FILE_NAME).arguments[0].value, filename);
    if (productId !== undefined) {
      const mesh = api.GetFlatMesh(id, productId);
      assert.equal(mesh.geometries.size(), 1);
      const geometry = api.GetGeometry(id, mesh.geometries.get(0).geometryExpressID);
      try {
        assert.equal(geometry.GetIndexDataSize(), 36);
      } finally {
        geometry.delete();
      }
    }
    const lines = api.GetAllLines(id);
    return Array.from({ length: lines.size() }, (_, offset) => normalizeValue(api.GetRawLineData(id, lines.get(offset))));
  } finally {
    api.CloseModel(id);
  }
}

function rename(header, name) {
  const [first, ...rest] = header.fileName;
  assert.equal(typeof first.value, "string");
  return { ...header, fileName: [{ ...first, value: name }, ...rest] };
}

try {
  const blankFile = resolve(standards, "🔖️2x3/🪆️subsets/🧱️base/✏️editor/blank.ifc");
  const blank = decodeIfc2x3(await readFile(blankFile));
  assert.equal(blank.document.instances.length, 0);
  assert.deepEqual(readModel(encodeIfc2x3(blank), "IFC2X3", "model.ifc"), []);

  for (const edition of otherEditions) {
    const source = await readFile(edition.sample);
    const instances = readModel(source, edition.schema, edition.originalName, edition.productId);
    assert.ok(instances.length > 0);
    let baseline, output;
    if (edition.schema === "IFC4") {
      const snapshot = decodeIfc4(source);
      baseline = encodeIfc4(snapshot);
      output = encodeIfc4({ ...snapshot, header: rename(snapshot.header, edition.editedName) });
    } else {
      assert.equal(edition.schema, "IFC2X3");
      const snapshot = decodeIfc2x3(source);
      baseline = encodeIfc2x3(snapshot);
      output = encodeIfc2x3({
        ...snapshot,
        document: { ...snapshot.document, header: rename(snapshot.document.header, edition.editedName) },
      });
    }
    const originalHeader = `FILE_NAME('${edition.originalName}'`;
    const editedHeader = `FILE_NAME('${edition.editedName}'`;
    const baselineSource = Buffer.from(baseline).toString("utf8");
    assert.ok(baselineSource.includes(originalHeader));
    assert.equal(Buffer.from(output).toString("utf8"), baselineSource.replace(originalHeader, editedHeader));
    assert.deepEqual(readModel(output, edition.schema, edition.editedName, edition.productId), instances);
    console.log(`WebIFC validated ${edition.schema} header edits, all ${instances.length} instances and 12 rendered triangles`);
  }
} finally {
  api.Dispose();
}
