import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
const root="✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any";
const fixture=JSON.parse(readFileSync(`${root}/✏️editor/🧫️fixtures/rule-tile-picker.json`,"utf8"));
const schema=JSON.parse(readFileSync(`${root}/✏️editor/🧫️fixtures/rule-tile-picker.schema.json`,"utf8"));
assert.ok(new Ajv().validate(schema,fixture));
using db = new Database(":memory:");
db.run("create table tile (position integer, id text, label text)");
for(const [index,row] of fixture.tiles.entries()) db.run("insert into tile values (?,?,?)",[index,row.id,row.label]);
for(const row of fixture.cases){
 const actual=row.kinds.includes(fixture.kind) ? db.query("select id, coalesce(nullif(trim(label),''), id) as name from tile where position >= ? order by position").all(row.from) : [];
 assert.deepEqual(actual,row.expectedRows); assert.equal(row.expectedNext,null);
}
db.run("create table rules (id text, a text, b text, direction text, unique(a,b,direction))");
db.run("insert into rules values ('target','empty','straight','RIGHT'),('collision','empty','empty','RIGHT')");
assert.throws(()=>db.run("update rules set b='empty' where id='target'"));
db.run("update rules set a='straight', b='empty' where id='target'");
assert.deepEqual(db.query("select a,b,direction from rules where id='target'").get(),{a:'straight',b:'empty',direction:'RIGHT'});
db.run("update rules set a='empty', b='straight' where id='target'");
assert.deepEqual(db.query("select a,b from rules where id='target'").get(),{a:'empty',b:'straight'});
console.log(`SQLite oracle passed ${fixture.cases.length} picker rows and atomic swap/inverse`);
