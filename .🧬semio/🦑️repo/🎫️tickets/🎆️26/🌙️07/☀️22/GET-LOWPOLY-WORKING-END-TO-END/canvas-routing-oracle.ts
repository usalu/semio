/** 🧭 Checks the language-neutral canvas precedence cases with AJV and a truth table. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv2020 from "ajv/dist/2020";

const path = resolve("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🧪️tests/🧫️fixtures/canvas-routing.json");
const rows = JSON.parse(readFileSync(path, "utf8"));
const validate = new Ajv2020().compile({ type: "array", minItems: 10, items: { type: "object", additionalProperties: false, required: ["action", "tool", "utility", "uv", "fill"], properties: { action: { enum: ["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "paintAt", "paintStroke"] }, tool: { enum: [null, "fill", "eraser"] }, utility: { enum: [null, "uvSelect", "uvLasso", "uvMove"] }, uv: { type: "boolean" }, fill: { type: "boolean" } } } });
assert(validate(rows), JSON.stringify(validate.errors));
for (const row of rows) {
  const isCanvas = row.action.startsWith("canvasPointer");
  const uv = isCanvas && row.tool === null && row.utility !== null;
  const opening = ["canvasPointerDown", "paintAt", "paintStroke"].includes(row.action);
  const fill = !uv && opening && (row.tool === null || row.tool === "fill");
  assert.deepEqual([row.uv, row.fill], [uv, fill], JSON.stringify(row));
}
console.log(`${rows.length} canvas routing cases validated`);
