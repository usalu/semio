import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
const root=process.cwd(),base="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🎚️panel";
const fixture=JSON.parse(readFileSync(`${root}/${base}/🧪️tests/🧫️fixtures/🔣️.json`,"utf8"));
const db=new Database(":memory:");
try {
 db.run("CREATE TABLE layer(id TEXT PRIMARY KEY, parent TEXT, pos INTEGER, visible INTEGER, locked INTEGER)");
 function add(nodes:any[],parent:string|null){nodes.forEach((node,index)=>{db.query("INSERT INTO layer VALUES(?,?,?,?,?)").run(node.id,parent,index,1,0);if(node.children)add(node.children,node.id)});}
 for(const row of fixture.steppedBlocked){
  db.run("DELETE FROM layer");add(fixture[row.tree??"nodes"],null);
  if(row.locked)db.query("UPDATE layer SET locked=1 WHERE id=?").run(row.locked);
  if(row.hidden)db.query("UPDATE layer SET visible=0 WHERE id=?").run(row.hidden);
  const blocked=db.query("WITH RECURSIVE ancestry(id,parent,visible,locked) AS (SELECT id,parent,visible,locked FROM layer WHERE id=? UNION ALL SELECT l.id,l.parent,l.visible,l.locked FROM layer l JOIN ancestry a ON l.id=a.parent) SELECT count(*) FROM ancestry WHERE id<>? AND (visible=0 OR locked=1)").values(row.ids[0],row.ids[0])[0]![0];
  assert.ok(blocked,row.name);
  const rootIds=db.query(`SELECT id FROM layer WHERE parent IS NULL AND visible=1 AND locked=0 ORDER BY pos ${row.backwards?"ASC":"DESC"} LIMIT 1`).values();
  assert.equal(rootIds[0]?.[0],row.id,row.name);
  const old=db.query("SELECT id FROM layer WHERE parent=(SELECT parent FROM layer WHERE id=?) AND id<>? AND visible=1 AND locked=0 LIMIT 1").values(row.ids[0],row.ids[0]);
  assert.notEqual(old[0]?.[0],row.id,row.name);
 }
 console.log(`SQLite reproduced inaccessible sibling selection and verified ${fixture.steppedBlocked.length} root fallbacks`);
}finally{db.close()}
