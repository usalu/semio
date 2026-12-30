import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";

const {names,cases,picker}=JSON.parse(await readFile(process.argv[2],"utf8"));
const db=new DatabaseSync(":memory:");
const query=db.prepare(`
  WITH matched AS (
    SELECT key, value AS name FROM json_each(?)
    WHERE instr(lower(value),lower(trim(?)))>0
  )
  SELECT name FROM matched ORDER BY key LIMIT 5
    OFFSET 5*min(?,max(0,(SELECT (count(*)-1)/5 FROM matched)))
`);
const count=db.prepare("SELECT count(*) AS total FROM json_each(?) WHERE instr(lower(value),lower(trim(?)))>0");
for(const row of cases) {
  const {total}=count.get(JSON.stringify(names),row.filter);
  const pages=Math.max(1,Math.ceil(total/5));
  assert.equal(pages,row.pages);
  assert.equal(Math.min(row.page,pages-1),row.effective);
  assert.deepEqual(query.all(JSON.stringify(names),row.filter,row.page).map(item=>item.name),row.names);
}
console.log(`SQLite verified ${cases.length} block library cases`);

const ordinary=Array.from({length:picker.ordinaryCount},(_,index)=>picker.ordinaryPrefix+" "+index);
const library=[picker.selected,...ordinary,picker.matching];
const choices=query.all(JSON.stringify(library),picker.filter,0).map(item=>item.name);
if (!choices.includes(picker.selected)) choices.push(picker.selected);
assert.deepEqual(choices,picker.expected);
console.log("SQLite verified Insert choices beyond the first 32 blocks");
