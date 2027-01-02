import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { Database } from "bun:sqlite";
import { canvas2dLayerRecords, parseTextOverlay, rememberCanvas2dLayerChunks } from "@semio-tech/framework";

const host = resolve(process.argv[2]);
const { parseCanvas2dTextOverlay } = await import(pathToFileURL(resolve(host, "🔤️text-overlay/🟦️.tsx")));
const { pictures } = JSON.parse(readFileSync(resolve(host, "🧪️tests/🧫️fixtures/📝️text/overlay-admission.json"), "utf8"));
const corpus = "🧰️framework/🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay/🧪️tests/🧫️fixtures/🔣️.json";
const { overlay } = JSON.parse(readFileSync(corpus, "utf8"));
const byId = {
  draft: { ...overlay, id: "draft" },
  edited: { ...overlay, id: "edited", revision: 1 },
  invalid: { ...overlay, id: "invalid", transform: [] },
};
const chunks = {
  utility: JSON.stringify([{ role: "meta", utility: "select" }]),
  selection: JSON.stringify([{ role: "meta", selection: ["shape"] }]),
};
const reads = {};
const readsPerValidation = {};
for (const [id, value] of Object.entries(byId)) {
  const chunk = JSON.stringify([{ role: "meta", textEdit: value }]);
  chunks[id] = chunk;
  const picture = "canvas2d:picture:instrument-" + id;
  rememberCanvas2dLayerChunks(picture, [chunk]);
  const record = canvas2dLayerRecords(picture)[0].textEdit;
  const actions = record.actions;
  const input = actions.input;
  Object.defineProperty(actions, "input", { enumerable: true, get() {
    reads[id] = (reads[id] ?? 0) + 1;
    return input;
  }});
  parseTextOverlay(record);
  readsPerValidation[id] = reads[id];
  assert(readsPerValidation[id] > 0);
  delete reads[id];
}
const db = new Database(":memory:");
const firstEdit = db.query(`select json_extract(value, '$.textEdit.id') as id
  from json_each(?1) where json_type(value, '$.textEdit') is not null order by key limit 1`);
const seen = new Set();
for (const { picture, chunks: ordered, expected, validations: calls } of pictures) {
  const name = "canvas2d:picture:admission-" + picture;
  if (!seen.has(name)) {
    rememberCanvas2dLayerChunks(name, ordered.map(id => chunks[id]));
    seen.add(name);
  }
  const records = ordered.flatMap(id => JSON.parse(chunks[id]));
  const first = firstEdit.get(JSON.stringify(records))?.id;
  assert.equal(first === "invalid" ? null : first ?? null, expected);
  const admitted = parseCanvas2dTextOverlay(name);
  assert.equal(admitted?.id ?? null, expected, picture);
  assert.deepEqual(reads, Object.fromEntries(Object.entries(calls).map(
    ([id, count]) => [id, count * readsPerValidation[id]],
  )), picture + " validation count");
}
db.close();
console.log("Shared overlay admissions verified by exact chunk identity and SQLite precedence");
