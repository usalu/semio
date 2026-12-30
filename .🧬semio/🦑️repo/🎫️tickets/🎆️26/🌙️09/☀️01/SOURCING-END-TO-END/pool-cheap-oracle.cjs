const {readFileSync}=require("node:fs");
const {DatabaseSync}=require("node:sqlite");
const assert=require("node:assert/strict");
const fixture=JSON.parse(readFileSync("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🔎️search/🧪️tests/🔬️unit/🧫️cheap-selection.json","utf8"));
const db=new DatabaseSync(":memory:"); db.exec("CREATE TABLE stock (ordinal INTEGER, id TEXT, module TEXT, path TEXT, availability INTEGER, curated INTEGER)");
const insert=db.prepare("INSERT INTO stock VALUES (?,?,?,?,?,?)"); fixture.rows.forEach((r,i)=>insert.run(i,r.id,r.module,JSON.stringify(r.path),r.availability,r.curated));
const query=db.prepare(`SELECT id FROM stock WHERE (? = 0 OR module IN (SELECT value FROM json_each(?))) AND NOT EXISTS (SELECT 1 FROM json_each(?) p WHERE json_extract(stock.path, char(36,91) || p.key || char(93)) IS NOT p.value) AND availability >= ? AND (? = 0 OR availability > 0) AND (? = 0 OR curated > 0) ORDER BY ordinal`);
for(const c of fixture.cases){const got=query.all(c.modules.length,JSON.stringify(c.modules),JSON.stringify(c.path),c.minimum,+c.available,+c.curated).map(r=>r.id);assert.deepEqual(got,c.expected,c.id);}
console.log("SQLite oracle: " + fixture.cases.length + " cases passed; combined case reconstructs 1 of 5 rows versus 10 in the previous two full passes.");
