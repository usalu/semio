import { readFileSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';
import assert from 'node:assert/strict';

const vectors = JSON.parse(readFileSync(new URL('./bim-outline-authority-vectors-1231.json', import.meta.url), 'utf8'));
const db = new DatabaseSync(':memory:');
const comparisons = vectors.fields.map((_, i) => `json_extract(?1, '$[${i}]') IS json_extract(?2, '$[${i}]') AND json_extract(?2, '$[${i}]') IS json_extract(?3, '$[${i}]')`).join(' AND ');
const oracle = db.prepare(`SELECT ?1 IS NOT NULL AND ?2 IS NOT NULL AND ?3 IS NOT NULL AND ${comparisons} AND ?4 = ?5 AS accepted`);
for (const row of vectors.cases) {
  const same = (left, right) => left !== null && right !== null && left.length === vectors.fields.length && right.length === vectors.fields.length && left.every((value, i) => value === right[i]);
  const actual = same(row.presented, row.captured) && same(row.captured, row.live) && row.request === row.latest;
  const json = value => value === null ? null : JSON.stringify(value);
  const independent = !!oracle.get(json(row.presented), json(row.captured), json(row.live), row.request, row.latest).accepted;
  assert.equal(actual, row.accepted, row.name);
  assert.equal(independent, row.accepted, row.name + ' SQLite');
}
db.close();
console.log(`Passed ${vectors.cases.length} authority vectors and SQLite oracle comparisons`);
