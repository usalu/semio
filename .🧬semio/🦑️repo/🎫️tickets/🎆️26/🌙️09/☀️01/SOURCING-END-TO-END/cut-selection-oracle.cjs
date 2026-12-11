const { readFileSync } = require('node:fs');
const { DatabaseSync } = require('node:sqlite');
const root = process.cwd();
const path = root + '/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/🧪️tests/🔬️unit/cut-selection.json';
const cases = JSON.parse(readFileSync(path, 'utf8'));
const db = new DatabaseSync(':memory:');
db.exec('CREATE TABLE stock(id TEXT); CREATE TABLE curated(id TEXT, seq INT); CREATE TABLE selected(id TEXT)');
for (const id of ['beam-kvh-c24', 'beam-steel-hea160', 'beam-steel-ipe200']) db.prepare('INSERT INTO stock VALUES (?)').run(id);
['beam-kvh-c24', 'beam-steel-hea160', 'unstocked-curated'].forEach((id, i) => db.prepare('INSERT INTO curated VALUES (?, ?)').run(id, i));
for (const row of cases) {
  db.exec('DELETE FROM selected');
  for (const id of row.selected) db.prepare('INSERT INTO selected VALUES (?)').run(id);
  const actual = db.prepare('SELECT id FROM curated WHERE EXISTS (SELECT 1 FROM stock WHERE stock.id=curated.id) AND EXISTS (SELECT 1 FROM selected WHERE selected.id=curated.id) ORDER BY seq').all().map(row => row.id);
  if (JSON.stringify(actual) !== JSON.stringify(row.expected)) throw new Error(JSON.stringify({ row, actual }));
}
const limits = JSON.parse(readFileSync(path.replace('cut-selection.json', 'clipboard-limits.json'), 'utf8'));
for (const row of limits) {
  const id = row.character.repeat(row.repeat);
  const bytes = db.prepare('SELECT length(CAST(? AS BLOB)) AS bytes').get(id).bytes;
  if ((bytes > 0 && bytes <= 256) !== row.accepted) throw new Error(JSON.stringify(row));
}
db.exec('CREATE TABLE packet_ids(id TEXT)');
const insert = db.prepare('INSERT INTO packet_ids VALUES (?)');
for (let i = 0; i < 4096; i++) insert.run(String(i).padStart(4, '0') + 'x'.repeat(252));
const bytes = db.prepare("SELECT length(CAST(json_object('schema','sourcing.clipboard.v1','items',json_group_array(json_object('objectId',id,'count',1))) AS BLOB)) AS bytes FROM packet_ids").get().bytes;
if (bytes <= 1048576) throw new Error('expected oversized packet');
console.log('SQLite agrees with selection, UTF-8 limits and oversized packet');
