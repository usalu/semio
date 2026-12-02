import { Database } from "bun:sqlite";
import assert from "node:assert/strict";
import fixture from "./en1992-coverage-pruning-cases.json";

const database = new Database(":memory:");
const input = "SELECT json_extract(value,'$.template') template, json_extract(value,'$.path') path, json_extract(value,'$.perturbed') perturbed, json_extract(value,'$.changed') changed FROM json_each(?1)";
const templates = database.query(`WITH input AS (${input}) SELECT DISTINCT template FROM input WHERE perturbed ORDER BY template`);
const coverage = database.query(`WITH input AS (${input}) SELECT DISTINCT template FROM input WHERE perturbed AND changed ORDER BY template`);
const tags = database.query(`WITH input AS (${input}) SELECT DISTINCT tags.value tag FROM input, json_each(?2) tags WHERE perturbed AND changed AND instr(input.path, tags.value) > 0 ORDER BY tag`);

try {
  let skipped = 0;
  for (let offset = 0; offset < fixture.rows.length; offset++) {
    for (const order of [fixture.rows, [...fixture.rows].reverse()]) {
      const rows = [...order.slice(offset), ...order.slice(0, offset)];
      const considered = new Set<string>();
      const covered = new Set<string>();
      const special = new Set<string>();
      for (const row of rows) {
        const keys = fixture.tags.filter(tag => row.path.includes(tag));
        if (covered.has(row.template) && keys.every(tag => special.has(tag))) {
          skipped++;
          continue;
        }
        if (!row.perturbed) continue;
        considered.add(row.template);
        if (!row.changed) continue;
        covered.add(row.template);
        for (const tag of keys) special.add(tag);
      }
      const json = JSON.stringify(rows);
      assert.deepEqual([...considered].sort(), templates.all(json).map(row => (row as { template: string }).template));
      assert.deepEqual([...covered].sort(), coverage.all(json).map(row => (row as { template: string }).template));
      assert.deepEqual([...special].sort(), tags.all(json, JSON.stringify(fixture.tags)).map(row => (row as { tag: string }).tag));
    }
  }
  assert.ok(skipped > 0);
  console.log(`Matched SQLite in ${fixture.rows.length * 2} orders. Skipped ${skipped} redundant perturbations.`);
} finally {
  database.close();
}
