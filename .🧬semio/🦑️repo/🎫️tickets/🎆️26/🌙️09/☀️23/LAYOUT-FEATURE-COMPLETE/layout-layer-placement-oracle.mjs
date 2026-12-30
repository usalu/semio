/** 🧪️ Compares Canvas placement policy with SQLite's first eligible row. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const canvas = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖼️canvas";
const vectors = JSON.parse(readFileSync(join(canvas, "🧪️tests/🔬️unit/placement-layers.json"), "utf8"));
const owner = readFileSync(join(canvas, "🦀️.rs"), "utf8");
const checksVisible = owner.includes(".find(|layer| layer.visible && !layer.locked)");
assert.notEqual(checksVisible, owner.includes(".find(|layer| !layer.locked)"));
const db = new Database(":memory:");
try {
  const oracle = db.query(`SELECT value ->> '$.id' AS id FROM json_each(?)
      WHERE value ->> '$.visible' AND NOT value ->> '$.locked'
      ORDER BY key LIMIT 1`);
  const mismatches = [];
  for (const row of vectors) {
    const expected = row.layers.length ? oracle.get(JSON.stringify(row.layers))?.id ?? null : "layer-1";
    assert.equal(expected, row.target, row.name);
    const plan = row.layers.length ? row.layers.find(layer => !layer.locked && (!checksVisible || layer.visible))?.id ?? null : "layer-1";
    if (plan !== expected) mismatches.push(row.name);
  }
  if (process.argv.includes("--prove-existing-defect")) {
    assert.equal(checksVisible, false);
    assert.deepEqual(mismatches, [vectors[0].name, vectors[2].name]);
    console.log("Reproduced invisible placement in two layer stacks");
  } else {
    assert.equal(checksVisible, true);
    assert.deepEqual(mismatches, []);
    console.log(`Matched SQLite eligibility for ${vectors.length} layer stacks`);
  }
} finally {
  db.close();
}
