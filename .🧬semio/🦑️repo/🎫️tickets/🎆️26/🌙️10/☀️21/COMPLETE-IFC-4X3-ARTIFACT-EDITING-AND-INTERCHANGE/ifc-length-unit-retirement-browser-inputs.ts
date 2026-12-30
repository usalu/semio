import assert from "node:assert/strict";
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { createRequire } from "node:module";
import cases from "./ifc-earlier-measurement-cases.json";

const require = createRequire(import.meta.url);
const { IfcAPI } = require(join(import.meta.dirname, "🗑️generated", "web-ifc-proof", "web-ifc-api-node.js"));
const api = new IfcAPI();
await api.Init();
const out = resolve(import.meta.dirname, "🗑️generated", "ifc-r149-inputs");
mkdirSync(out, { recursive: false });
const additions = 8192;
for (const row of cases.filter(row => row.mutation === "valid")) {
  const name = `${row.edition.toLowerCase()}-8192.ifc`;
  const source = readFileSync(row.fixture, "utf8");
  const trailing = /ENDSEC;\s*END-ISO-10303-21;\s*$/u;
  assert.ok(trailing.test(source));
  const padding = Array.from({ length: additions }, (_, index) => `#${1_000_000 + index}=IFCCARTESIANPOINT((1.,2.,3.));`).join("\n");
  const padded = source.replace(trailing, (end) => padding + "\n" + end);
  const bytes = new TextEncoder().encode(padded);
  const sourceHandle = api.OpenModel(new TextEncoder().encode(source));
  const paddedHandle = api.OpenModel(bytes);
  try {
    const originalCount = api.GetAllLines(sourceHandle).size();
    const actualCount = api.GetAllLines(paddedHandle).size();
    assert.equal(actualCount, originalCount + additions);
    assert.equal(api.GetLine(paddedHandle, 1_000_000).Coordinates.length, 3);
    writeFileSync(join(out, name), bytes, { flag: "wx" });
    console.log(JSON.stringify({ file: name, standard: api.GetModelSchema(paddedHandle), originalCount, actualCount, bytes: bytes.length }));
  } finally {
    api.CloseModel(sourceHandle);
    api.CloseModel(paddedHandle);
  }
}
