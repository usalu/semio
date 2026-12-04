/** 🧪️ Validates the tutorial recording browser scenario and its JavaScript expressions. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { runInNewContext } from "node:vm";

const steps = JSON.parse(await readFile(new URL("./process-actions-tutorial-recording.json", import.meta.url), "utf8"));
const schema = { type: "array", minItems: 5, maxItems: 5, items: { type: "object", required: ["name", "js"], properties: { name: { type: "string", minLength: 1 }, js: { type: "string", minLength: 1 }, timeoutMs: { type: "integer", minimum: 1 }, settleMs: { type: "integer", minimum: 0 } }, additionalProperties: false } };
const validate = new Ajv().compile(schema);
assert.ok(validate(steps), JSON.stringify(validate.errors));
assert.equal(new Set(steps.map((step) => step.name)).size, steps.length);
for (const step of steps) assert.doesNotThrow(() => new Function("return " + step.js));
assert.match(steps[1].js, /Record Tutorial/);
assert.match(steps[2].js, /Workshop/);
assert.match(steps[3].js, /Record Tutorial/);
assert.match(steps[4].js, /panelTab/);
assert.match(steps[4].js, /document.length===0/);
const tutorial = { id: "recorded-process-1", title: { en: "Recording" }, durationMs: 1200, chapters: [], base: { ui: {}, cameras: [] }, tracks: { ui: [], document: [] }, recordedAt: "2026-01-01T00:00:00.000Z" };
const evaluate = (changes) => {
  const value = { ...tutorial, tracks: { ...tutorial.tracks, ui: [{ at: 1, sample: { kind: "delta", changes } }] } };
  const bytes = new TextEncoder().encode(JSON.stringify(value));
  const window = { __dl: [{ name: "tutorial-process-1.ops", type: "text/plain", bytes }], __h: { ok(condition, message) { if (!condition) throw new Error(message); }, json: JSON.stringify } };
  return runInNewContext(steps[4].js, { window, TextDecoder });
};
await assert.doesNotReject(evaluate([{ kind: "panelTab", group: "top-left", tabId: "workshop" }]));
await assert.rejects(evaluate([{ kind: "panelTab", group: "top-left", tabId: "catalogue" }]), /Workshop panel change captured/);
await assert.rejects(evaluate([{ kind: "panelTab", group: "bottom-middle", tabId: "workshop" }]), /Workshop panel change captured/);
console.log("Tutorial recording scenario fixture valid (Ajv, syntax, Workshop positive and negative cases)");
