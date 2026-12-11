import { readFile } from 'node:fs/promises';
import { DatabaseSync } from 'node:sqlite';
import assert from 'node:assert/strict';

export async function checkPayloadOwnerFixture(path) {
  const fixture = JSON.parse(await readFile(path, 'utf8'));
  const results = [];
  for (const test of fixture.cases) {
    const db = new DatabaseSync(':memory:');
    db.exec('CREATE TABLE generations (id INTEGER PRIMARY KEY AUTOINCREMENT); CREATE TABLE owners (slot INTEGER PRIMARY KEY, hash TEXT UNIQUE, generation INTEGER NOT NULL); CREATE TABLE reads (slot INTEGER, hash TEXT, generation INTEGER, copied INTEGER NOT NULL DEFAULT 0);');
    const put = hash => {
      const existing = db.prepare('SELECT slot, generation FROM owners WHERE hash = ?').get(hash);
      if (existing) return existing;
      const generation = Number(db.prepare('INSERT INTO generations DEFAULT VALUES').run().lastInsertRowid);
      const slot = db.prepare('SELECT CASE WHEN EXISTS (SELECT 1 FROM owners WHERE slot = 0) THEN 1 ELSE 0 END AS slot').get().slot;
      db.prepare('INSERT INTO owners VALUES (?, ?, ?)').run(slot, hash, generation);
      return { slot, generation };
    };
    const original = put('original');
    db.prepare('INSERT INTO reads (slot, hash, generation) VALUES (?, ?, ?)').run(original.slot, 'original', original.generation);
    for (let i = 0; i < test.steps; i++) {
      assert.equal(db.prepare('SELECT COUNT(*) AS n FROM reads r JOIN owners o ON o.slot = r.slot AND o.hash = r.hash AND o.generation = r.generation').get().n, 1);
      if (i < 2) db.exec('UPDATE reads SET copied = copied + 1');
    }
    if (['recreate', 'replace', 'delete'].includes(test.mutation)) db.prepare('DELETE FROM owners WHERE hash = ?').run('original');
    if (test.mutation === 'recreate' || test.mutation === 'replace') {
      const replacement = put(test.mutation === 'recreate' ? 'original' : 'different');
      assert.equal(replacement.slot, original.slot);
      assert.notEqual(replacement.generation, original.generation);
    }
    if (test.mutation === 'duplicate') { const duplicate = put('original'); assert.equal(duplicate.slot, original.slot); assert.equal(duplicate.generation, original.generation); }
    if (test.mutation === 'cancel') db.exec('DELETE FROM reads');
    const read = db.prepare('SELECT * FROM reads').get();
    const outcome = !read ? 'cancelled' : db.prepare('SELECT COUNT(*) AS n FROM owners WHERE slot = ? AND hash = ? AND generation = ?').get(read.slot, read.hash, read.generation).n ? 'success' : 'stale';
    assert.equal(outcome, test.result, test.name);
    results.push({ name: test.name, result: outcome });
    db.close();
  }
  return results;
}
