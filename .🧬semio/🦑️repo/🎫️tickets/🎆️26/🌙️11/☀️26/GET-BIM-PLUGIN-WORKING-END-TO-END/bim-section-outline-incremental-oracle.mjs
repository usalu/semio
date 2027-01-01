import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
const review=JSON.parse(readFileSync(new URL('./bim-section-outline-incremental-review.json',import.meta.url)));
const vector=JSON.parse(readFileSync(new URL('./🗑️generated/section-outline-objects/'+review.changes[3].after,import.meta.url)));
const db=new DatabaseSync(':memory:');
db.exec('CREATE TABLE steps (n INTEGER PRIMARY KEY, id TEXT, included INTEGER, budget INTEGER)');
const insert=db.prepare('INSERT INTO steps VALUES (?, ?, ?, ?)');
vector.steps.forEach((s,i)=>insert.run(i+1,s.id,Number(s.include),s.budget));
const result=db.prepare(`WITH RECURSIVE turns(n, last, outcome, bytes) AS (
 SELECT 0, NULL, '', 0 UNION ALL
 SELECT s.n, CASE WHEN (turns.last IS NOT NULL AND s.id <= turns.last) OR s.budget < 2 * length(CAST(s.id AS BLOB)) + coalesce(length(CAST(turns.last AS BLOB)),0) THEN turns.last ELSE s.id END,
 CASE WHEN turns.last IS NOT NULL AND s.id <= turns.last THEN 'order' WHEN s.budget < 2 * length(CAST(s.id AS BLOB)) + coalesce(length(CAST(turns.last AS BLOB)),0) THEN 'needs' ELSE 'accepted' END,
 CASE WHEN turns.last IS NOT NULL AND s.id <= turns.last THEN 0 ELSE 2 * length(CAST(s.id AS BLOB)) + coalesce(length(CAST(turns.last AS BLOB)),0) END
 FROM turns JOIN steps s ON s.n=turns.n+1) SELECT turns.n, turns.outcome, turns.bytes, steps.id, steps.included FROM turns JOIN steps ON steps.n=turns.n ORDER BY turns.n`).all();
for(const [i,row] of result.entries()) {assert.equal(row.outcome,vector.steps[i].outcome);assert.equal(row.bytes,vector.steps[i].bytes)}
assert.equal(JSON.stringify(result.filter(x=>x.outcome==='accepted'&&x.included).map(x=>x.id)),JSON.stringify(vector.expected));
db.close();
console.log('Incremental Section outline: SQLite oracle passed '+result.length+' turns');
