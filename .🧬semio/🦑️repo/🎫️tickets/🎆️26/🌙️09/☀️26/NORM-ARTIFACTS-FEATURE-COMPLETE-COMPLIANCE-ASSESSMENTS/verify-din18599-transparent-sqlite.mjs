import { DatabaseSync } from 'node:sqlite';
import { readFileSync, readdirSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { fileURLToPath } from 'node:url';
import { resolve, dirname } from 'node:path';
const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../../../../../../');
const schema = readFileSync(resolve(root, '✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql'), 'utf8');
const db = new DatabaseSync(':memory:');
db.exec(schema);
db.exec("PRAGMA foreign_keys=OFF");
const columns = db.prepare('PRAGMA table_info(din18599_element)').all();
const values = columns.map(({name,type,notnull}) => {
  if (name === 'kind') return 'Window';
  if (name === 'adjacency') return 'Outdoor';
  if (name.endsWith('_ieee754_class')) return notnull ? 'finite' : null;
  if (!notnull && name.startsWith('transparent_area_ratio')) return null;
  if (type === 'TEXT') return 'x';
  return 0;
});
values[0] = 1;
db.prepare(`INSERT INTO din18599_element VALUES (${columns.map(()=>'?').join(',')})`).run(...values);
const bits = n => {const b=Buffer.alloc(8);b.writeDoubleBE(n);return b.readBigInt64BE()};
const update=db.prepare('UPDATE din18599_element SET transparent_area_ratio=?,transparent_area_ratio_ieee754_bits=?,transparent_area_ratio_ieee754_class=? WHERE id=1');
const read=db.prepare('SELECT transparent_area_ratio AS value, transparent_area_ratio_ieee754_bits AS bits, transparent_area_ratio_ieee754_class AS class FROM din18599_element');
read.setReadBigInts(true);
for (const value of [0,0.7,1]) {
  update.run(value,bits(value),'finite'); const row=read.get();
  assert.equal(row.value,value); assert.equal(row.bits,bits(value)); assert.equal(row.class,'finite');
}
update.run(null,null,null); assert.deepEqual({...read.get()},{value:null,bits:null,class:null});
update.run(null,9221120237041090560n,'nan'); assert.equal(read.get().class,'nan');
assert.throws(()=>update.run(0.7,null,'finite'));
assert.throws(()=>update.run(null,0n,null));
assert.throws(()=>update.run(null,0n,'invalid'));
const assets = resolve(root, '✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets');
let count = 0;
for (const name of readdirSync(assets)) {
  const file = resolve(assets,name,'🗣️.dsl.semio');
  let text; try { text=readFileSync(file,'utf8'); } catch { continue; }
  const block=text.match(/elements \[([^\]]+)\] \{([\s\S]*?)\n\}/);
  assert.ok(block); assert.match(block[1],/fc:NUM transparent-area-ratio:NUM adjacency:ENUM/);
  for(const row of block[2].trim().split('\n')) assert.match(row,/ _ (?:outdoor|ground|unheated|heated|unheated-attic)$/);
  count++;
}
assert.equal(count,5);
console.log('Node SQLite: absent, zero, 0.7, one, NaN and malformed companions passed; 5 assets retain absent ratio');
db.close();
