/** 🧪 Execute the authored Viewer tutorial assertion with independent recording evidence. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import Ajv from "ajv";

const read = (file) => JSON.parse(readFileSync(new URL(file, import.meta.url), "utf8"));
const { base, cases } = read("./viewer-tutorial-recording-vectors.json");
const scenario = read("./process-actions-tutorial-recording.json");
const step = scenario.find(({ name }) => name.startsWith("VT4 "));
assert.ok(step?.js);
const change = { type: "object", required: ["kind", "tabId"], properties: {
  kind: { const: "panelTab" }, tabId: { const: "framework.panel.history" },
} };
const sample = { type: "object", required: ["kind", "changes"], properties: {
  kind: { const: "delta" }, changes: { type: "array", contains: change },
} };
const validate = new Ajv().compile({ type: "object", required: ["id", "durationMs", "tracks"], properties: {
  id: { type: "string", pattern: "^recorded-" }, durationMs: { type: "number", minimum: 1000 },
  tracks: { type: "object", required: ["document", "ui"], properties: {
    document: { type: "array", maxItems: 0 },
    ui: { type: "array", contains: { type: "object", required: ["sample"], properties: { sample } } },
  } },
} });
const download = (value) => ({ name: `${value.id}.ops`, type: "text/plain", bytes: new TextEncoder().encode(JSON.stringify(value)) });
for (const fixture of cases) {
  const view = structuredClone(base);
  if (fixture.path) {
    const target = fixture.path.slice(0, -1).reduce((parent, key) => parent[key], view);
    target[fixture.path.at(-1)] = fixture.value;
  }
  assert.equal(fixture.fresh === 1 && validate(view), fixture.accepted, fixture.name);
  const old = download({ ...base, id: "recorded-editor-witness" });
  const window = {
    __viewerDownloadOffset: 1, __dl: [old], __h: {
      reveal: async () => {}, find: () => ({ click: () => {} }),
      until: async (probe) => { const result = probe(); assert.ok(result, "no fresh Viewer recording"); return result; },
      ok: assert.ok, json: JSON.stringify,
    },
  };
  window.__dl.push(...Array.from({ length: fixture.fresh }, () => download(view)));
  const result = runInNewContext(step.js, { window, TextDecoder });
  if (fixture.accepted) assert.equal(JSON.parse(await result).id, view.id, fixture.name);
  else await assert.rejects(result, undefined, fixture.name);
}
console.log(`${cases.length} Viewer tutorial receipts matched the independent contract`);
