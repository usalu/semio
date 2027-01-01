import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
const review = JSON.parse(readFileSync(new URL('./bim-section-retained-pick-review.json', import.meta.url)));
const root = new URL('./🗑️generated/section-outline-objects/', import.meta.url);
const fixture = JSON.parse(readFileSync(new URL(review.changes[3].after, root)));
const db = new DatabaseSync(':memory:');
db.exec('CREATE TABLE keyset (name TEXT PRIMARY KEY, model INTEGER, drawing INTEGER, view TEXT, visibility TEXT)');
const insert = db.prepare('INSERT INTO keyset VALUES (?, ?, ?, ?, ?)');
for (const [name, k] of Object.entries(fixture.keys)) insert.run(name, k.model, k.drawing, k.view, k.visibility);
const match = db.prepare('SELECT (a.model = b.model AND a.drawing = b.drawing AND a.view = b.view AND a.visibility = b.visibility) AS hit FROM keyset a, keyset b WHERE a.name = ? AND b.name = ?');
for (const row of fixture.cases) assert.equal(Boolean(match.get('a', row.key).hit), row.expected, row.key);
db.close();
console.log('Section retained identity: SQLite oracle passed ' + fixture.cases.length + ' cases');

const visibility = JSON.parse(readFileSync(new URL(review.changes[4].after, root)));
const vdb = new DatabaseSync(':memory:');
vdb.exec('CREATE TABLE entry (id TEXT, kind TEXT, name TEXT, value TEXT, ordinal INTEGER)');
const put = vdb.prepare('INSERT INTO entry VALUES (?, ?, ?, ?, ?)');
for (const row of visibility.cases) {
 for (const kind of ['hidden', 'isolated']) row[kind].forEach((value, i) => put.run(row.id, kind, value, '', i));
 for (const kind of ['options', 'worksets']) row[kind].forEach(([name, value], i) => put.run(row.id, kind, name, String(value), i));
 put.run(row.id, 'admission', '', JSON.stringify(row.admission), 0);
}
const canonical = vdb.prepare(`SELECT kind, name, value FROM entry e WHERE id = ? AND (kind NOT IN ('options', 'worksets') OR ordinal = (SELECT min(ordinal) FROM entry f WHERE f.id = e.id AND f.kind = e.kind AND f.name = e.name)) GROUP BY kind, name, value ORDER BY kind, name, value`);
const baseline = JSON.stringify(canonical.all('a'));
for (const row of visibility.cases) assert.equal(JSON.stringify(canonical.all(row.id)) === baseline, visibility.matches.includes(row.id), row.id);
vdb.close();
console.log('Section canonical visibility: SQLite oracle passed ' + visibility.cases.length + ' cases');
