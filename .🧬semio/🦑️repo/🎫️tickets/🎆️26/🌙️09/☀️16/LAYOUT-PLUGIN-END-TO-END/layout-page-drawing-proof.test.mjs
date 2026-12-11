/** 🧪️ Neutral cases for current-source and required-roster acceptance. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import { verifyExactCurrentSources } from "./layout-exact-current-gate.mjs";
import { PAGE_DRAWING_COMPONENT_SOURCES, PAGE_DRAWING_RENDERER_SOURCES, drawingAcceptanceRequested } from "./layout-page-drawing-sources.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const fixture = JSON.parse(readFileSync(join(ticket, "layout-page-drawing-proof.json"), "utf8"));
const valid = new Ajv().compile({ type: "object", required: ["policies", "sources"], properties: {
  policies: { type: "array", minItems: 5, items: { type: "object", required: ["plan", "scope", "publishedOnly", "drawing", "accept"], properties: { plan: { type: "string" }, scope: { type: "string" }, publishedOnly: { type: "string" }, drawing: { type: "boolean" }, accept: { type: "boolean" } }, additionalProperties: false } },
  sources: { type: "array", minItems: 6, items: { type: "object", required: ["name", "rows", "required", "accept"], properties: { name: { type: "string" }, rows: { type: "array", items: { type: "array", minItems: 2, maxItems: 2, items: [{ enum: ["a", "b", "missing"] }, { enum: ["actual", "different", "absent"] }], additionalItems: false } }, required: { type: "array", items: { enum: ["a", "b", "missing"] } }, accept: { type: "boolean" } }, additionalProperties: false } },
}, additionalProperties: false });
assert.ok(valid(fixture), JSON.stringify(valid.errors));
for (const roster of [PAGE_DRAWING_COMPONENT_SOURCES, PAGE_DRAWING_RENDERER_SOURCES]) {
  assert.ok(roster.length > 0);
  assert.equal(new Set(roster).size, roster.length, "source roster must not contain duplicates");
  for (const path of roster) assert.ok(readFileSync(join(root, path)).length > 0, `required source exists: ${path}`);
}
assert.ok(PAGE_DRAWING_COMPONENT_SOURCES.some(path => path.endsWith("🖍️page-drawing-preview.rs")));
assert.ok(PAGE_DRAWING_COMPONENT_SOURCES.some(path => path.endsWith("🖍️drawing-gesture-dispatch/🦀️.rs")));
assert.ok(PAGE_DRAWING_RENDERER_SOURCES.some(path => path.endsWith("👆️pointer-lane/🟦️.ts")));
for (const row of fixture.policies) {
  const run = () => drawingAcceptanceRequested(row.plan, row.scope, row.publishedOnly);
  if (row.accept) assert.equal(run(), row.drawing, row.plan); else assert.throws(run, undefined, row.plan);
}
const paths = {
  a: relative(root, join(ticket, "layout-exact-current-gate.mjs")),
  b: relative(root, join(ticket, "layout-page-drawing-sources.mjs")),
  missing: relative(root, join(ticket, "missing-page-drawing-proof-source")),
};
for (const row of fixture.sources) {
  const rows = row.rows.map(([key, mode]) => [paths[key], mode === "actual" ? createHash("sha256").update(readFileSync(join(root, paths[key]))).digest("hex") : mode === "different" ? "0".repeat(64) : null]);
  const run = () => verifyExactCurrentSources(rows, root, row.required.map(key => paths[key]));
  if (row.accept) assert.equal(run(), rows.length, row.name); else assert.throws(run, undefined, row.name);
}
console.log("Page Drawing current-source, roster, renderer, and pinned-mode cases passed.");
