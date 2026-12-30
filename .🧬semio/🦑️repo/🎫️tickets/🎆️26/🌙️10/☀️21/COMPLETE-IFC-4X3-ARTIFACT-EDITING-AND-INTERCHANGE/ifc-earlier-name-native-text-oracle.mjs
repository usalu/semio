import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const fromTicket = name => resolve(import.meta.dirname, name);
const input = JSON.parse(await readFile(fromTicket("ifc-earlier-name-native-text.cases.json")));
const fixture = JSON.parse(await readFile(fromTicket("ifc-earlier-description-cases.json")));
const webPackage = fromTicket("🗑️generated/web-ifc-proof");
const require = createRequire(resolve(webPackage, "package.json"));
const api = new (require(resolve(webPackage, "web-ifc-api-node.js")).IfcAPI)();
await api.Init();
try {
  for (const row of input) {
    const { edition, id, repeat, suffix, outcome } = row;
    const value = "a".repeat(repeat) + suffix;
    const payload = value.replaceAll("'", "''");
    const bytes = Buffer.byteLength(payload, "utf8");
    const valid = value.isWellFormed() && bytes <= 32767 && (edition === "IFC2X3" || [...value].length <= 255);
    assert.equal(valid, outcome === "accepted", edition + " " + id);
    if (!valid) continue;
    const sample = fixture.cases.find(entry => entry.edition === edition);
    const source = await readFile(sample.fixture, "utf8");
    const entity = Number(sample.entityId);
    const record = source.split("\n").find(line => line.startsWith("#" + entity + "="));
    const priorToken = edition === "IFC4" ? "'NOTDEFINED'" : "'Placed Wall'";
    assert.equal(record.split(priorToken).length, 2);
    const expected = Buffer.from(source.replace(record, record.replace(priorToken, "'" + payload + "'")));
    const model = api.OpenModel(expected);
    try {
      assert.equal(api.GetModelSchema(model), edition);
      assert.equal(api.GetLine(model, entity).Name.value, value);
      console.log(JSON.stringify({ edition, id, payloadBytes: bytes, records: api.GetAllLines(model).size() }));
    } finally { api.CloseModel(model); }
  }
} finally { api.Dispose(); }
