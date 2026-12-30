import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const directory = resolve(import.meta.dirname, "🗑️generated");
const pkg = resolve(directory, "web-ifc-proof");
const { IfcAPI } = createRequire(resolve(pkg, "package.json"))(resolve(pkg, "web-ifc-api-node.js"));
const api = new IfcAPI();
await api.Init();
const rows = [
  ["IFC4", "ifc4-mixed-frames.ifc", "ifc-epoch-browser-ifc4.ifc", 3061, "Grasshopper Project", "Epoch IFC4 review O'Brien"],
  ["IFC2X3", "ifc2x3-model-and-plan.ifc", "ifc-epoch-browser-ifc2x3.ifc", 13, "ifc silly sample scene - project", "Epoch IFC2X3 review O'Brien"],
] as const;
try {
  for (const [edition, source, edited, id, oldName, newName] of rows) {
    const before = api.OpenModel(await readFile(resolve(directory, "ifc-context-measurement-inputs", source)));
    const after = api.OpenModel(await readFile(resolve(directory, edited)));
    try {
      assert.equal(api.GetModelSchema(before), edition);
      assert.equal(api.GetModelSchema(after), edition);
      assert.equal(api.GetLine(before, id).Name.value, oldName);
      assert.equal(api.GetLine(after, id).Name.value, newName);
      const oldLines = api.GetAllLines(before);
      const newLines = api.GetAllLines(after);
      const ids = (lines: typeof oldLines) => Array.from({ length: lines.size() }, (_, offset) => lines.get(offset));
      assert.deepEqual(ids(oldLines), ids(newLines));
      for (const step of ids(oldLines)) {
        const original = api.GetRawLineData(before, step);
        if (step === id) original.arguments[2].value = newName;
        assert.deepEqual(api.GetRawLineData(after, step), original);
      }
      console.log(JSON.stringify({ edition, records: oldLines.size(), id, name: newName }));
    } finally {
      api.CloseModel(before);
      api.CloseModel(after);
    }
  }
} finally {
  api.Dispose();
}
