/** 🧮 Validates composite example counts against their authored source scenes. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import Ajv2020 from "ajv/dist/2020";

const root = resolve("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples");
const directories: Record<string, string> = { tree: "🌳️tree", house: "🏠️house", car: "🚗️car", character: "🤖️character", crate: "📦️crate", "forest-pavilion": "🌲️forest-pavilion", "market-square": "🏘️market-square" };
const rows = JSON.parse(readFileSync(join(root, "🧱️gallery/🧪️tests/🔬️unit/🧫️capacity.json"), "utf8"));
const valid = new Ajv2020().compile({ type: "array", minItems: 4, items: { type: "object", additionalProperties: false, required: ["examples", "objects"], properties: { examples: { type: "array", minItems: 1, items: { type: "string" } }, objects: { type: "integer", minimum: 1, maximum: 128 } } } });
assert(valid(rows), JSON.stringify(valid.errors));
const count = (id: string, stack: string[] = []): number => {
  assert(!stack.includes(id), `cycle: ${id}`);
  if (id === "hexagonal-cut-concrete-forest-left") return 1;
  assert(directories[id], `unknown ${id}`);
  const scene = JSON.parse(readFileSync(join(root, directories[id]!, "🖼️assets/🎬️scene.json"), "utf8"));
  return (scene.objects?.length ?? 0) + (scene.components ?? []).reduce((total: number, entry: { example: string }) => total + count(entry.example, [...stack, id]), 0);
};
for (const row of rows) assert.equal(row.examples.reduce((sum: number, id: string) => sum + count(id), 0), row.objects, row.examples.join(" + "));
assert.deepEqual(rows.map((row: { objects: number }) => row.objects), [81, 76, 86, 106]);
console.log("4 composition counts validated against authored examples");
