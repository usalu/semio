import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { DatabaseSync } from 'node:sqlite';
import assert from 'node:assert/strict';
const dir = new URL('./🗑️generated/', import.meta.url);
const fragment = readFileSync(new URL('bim-outline-config-read-guard.json', dir));
assert.equal(createHash('sha256').update(fragment).digest('hex'), 'bc49dc5c9c5e58914cbc78e0ab93fbe5a0097b5ce2f9b2247809c30b9987c853');
const rows = JSON.parse(fragment).changes;
const source = part => { const row = rows.find(row => row.path.includes(part)); assert.ok(row); const bytes = readFileSync(new URL('sheet-objects/' + row.after, dir)); assert.equal(createHash('sha256').update(bytes).digest('hex'), row.after); return bytes.toString(); };
for (const part of ['🎛️artifact-app-trait', '✏️artifact-editor-trait', '👁️artifact-viewer-trait']) assert.ok(source(part).includes('fn command_reads_window_config(_verb: &str) -> bool { false }'));
for (const [part, owner] of [['🖊️editor-app', 'E'], ['📖️viewer-app', 'V']]) assert.ok(source(part).includes(`fn command_reads_window_config(verb: &str) -> bool { ${owner}::command_reads_window_config(verb) }`));
assert.ok(source('🖥️play-app').includes('fn command_reads_window_config(verb: &str) -> bool { verb == "bimOutlinePage" }'));
const publication = source('📬️typed-operation-unit');
assert.ok(publication.includes('let stale_window_config = window_config_read_stale(window_config_selected, requires_window_config, matched_window_config);'));
assert.ok(publication.includes('(selected || required) && matches.map_or(required, |current| !current)'));
const db = new DatabaseSync(':memory:');
const oracle = db.prepare('SELECT (?1 OR ?2) AND CASE WHEN ?3 IS NULL THEN ?2 ELSE NOT ?3 END AS stale');
let count = 0;
for (const selected of [false, true]) for (const required of [false, true]) for (const match of [null, false, true]) {
  const actual = (selected || required) && (match === null ? required : !match);
  assert.equal(actual, Boolean(oracle.get(+selected, +required, match === null ? null : +match).stale));
  count++;
}
db.close();
console.log(`Verified staged source and ${count} guard cases against SQLite`);
