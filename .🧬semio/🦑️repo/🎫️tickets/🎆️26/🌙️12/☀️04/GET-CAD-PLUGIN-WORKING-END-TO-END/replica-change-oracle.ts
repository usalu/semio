import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
const rows=JSON.parse(readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🧪️tests/📈️changes.json","utf8"));
const db=new Database(":memory:");
const query=db.query("WITH samples AS (SELECT CAST(key AS INTEGER) i, json_extract(value,'$.wall') wall, json_extract(value,'$.events') events FROM json_each(?1)) SELECT max(1, current.wall - COALESCE((SELECT wall FROM samples earlier WHERE earlier.i < current.i AND earlier.wall <= current.wall - 60000 ORDER BY earlier.i DESC LIMIT 1), (SELECT wall FROM samples earlier WHERE earlier.i <= current.i ORDER BY earlier.i LIMIT 1))) span FROM samples current WHERE i=?2");
for(let i=0;i<rows.length;i++){const span=(query.get(JSON.stringify(rows),i) as {span:number}).span;assert.equal(span,rows[i].span);const first=rows.find((r:{wall:number})=>r.wall===rows[i].wall-span)??rows[0];assert.equal((rows[i].events-first.events)*60000/span,rows[i].rate);}
db.close();
