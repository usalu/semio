import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import Ajv from "ajv/dist/2020";
import cases from "./ifc-earlier-description-cases.json";
import schema from "./ifc-earlier-description.schema.json";

assert.equal(new Ajv({ strict: true }).compile(schema)(cases), true);
assert.deepEqual(cases.cases.map(row => row.edition).sort(), ["IFC2X3", "IFC4"]);
const pkg = resolve(import.meta.dirname, "🗑️generated/web-ifc-proof");
const web = createRequire(resolve(pkg, "package.json"))(resolve(pkg, "web-ifc-api-node.js"));
const api = new web.IfcAPI();
await api.Init();
function rows(model: number): Map<number, unknown> {
  const ids = api.GetAllLines(model), out = new Map<number, unknown>();
  for (let i = 0; i < ids.size(); i++) { const id = ids.get(i); out.set(id, api.GetRawLineData(model, id)); }
  return out;
}
try {
  for (const row of cases.cases) {
    const source = await readFile(row.fixture);
    const text = source.toString("utf8");
    assert.equal(text.split(row.beforeLine).length, 2);
    const expected = Buffer.from(text.replace(row.beforeLine, row.afterLine));
    const path = process.env.IFC_EARLIER_DESCRIPTION_CAPTURE_DIR;
    const edited = path ? await readFile(resolve(path, `ifc-description-${row.edition}.ifc`)) : expected;
    assert.deepEqual(edited, expected);
    const before = api.OpenModel(source), after = api.OpenModel(edited);
    try {
      assert.equal(api.GetModelSchema(before), row.edition);
      assert.equal(api.GetModelSchema(after), row.edition);
      const id = Number(row.entityId);
      assert.equal(api.GetLine(before, id).Description, null);
      assert.equal(api.GetLine(after, id).Description.value, row.after);
      const old = rows(before), next = rows(after);
      assert.equal(old.size, next.size);
      for (const [entity, value] of old) {
        const want = structuredClone(value) as { arguments: unknown[] };
        if (entity === id) want.arguments[row.argumentIndex] = (next.get(entity) as { arguments: unknown[] }).arguments[row.argumentIndex];
        assert.deepEqual(next.get(entity), want);
      }
      console.log(JSON.stringify({ edition: row.edition, entity: id, records: old.size, source: path ? "candidate export" : "synthetic vector", status: "pass" }));
    } finally { api.CloseModel(before); api.CloseModel(after); }
  }
} finally { api.Dispose(); }
