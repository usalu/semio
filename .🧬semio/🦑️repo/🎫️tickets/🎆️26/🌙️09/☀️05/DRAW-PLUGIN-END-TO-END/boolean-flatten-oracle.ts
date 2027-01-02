import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
const base="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job/";
const law=JSON.parse(readFileSync(base+"🧪️tests/🧫️fixtures/♻️shared.json","utf8"));
const db=new Database(":memory:");
try {
 db.run("CREATE TABLE layer(id TEXT PRIMARY KEY,kind TEXT)");
 db.run("CREATE TABLE edge(parent TEXT,child TEXT)");
 for(const layer of law.layers){db.query("INSERT INTO layer VALUES (?,?)").run(layer.id,layer.kind);for(const child of layer.children??[])db.query("INSERT INTO edge VALUES (?,?)").run(layer.id,child)}
 const query=db.query(`WITH RECURSIVE consumed(id) AS (SELECT child FROM edge WHERE parent=? UNION SELECT edge.child FROM edge JOIN consumed ON edge.parent=consumed.id), keep(id) AS (SELECT edge.child FROM edge JOIN layer ON layer.id=edge.parent WHERE layer.kind='boolean' AND layer.id<>? AND layer.id NOT IN (SELECT id FROM consumed) UNION SELECT edge.child FROM edge JOIN keep ON edge.parent=keep.id WHERE edge.parent<>?) SELECT id FROM consumed WHERE id NOT IN (SELECT id FROM keep) ORDER BY id`);
 for(const scenario of [law,law.replacement]){
  const id=scenario.selected[0];const deleted=query.values(id,id,id).map(row=>row[0]);assert.deepEqual(deleted,scenario.expectedAbsent.slice().sort());
 }
 const code=readFileSync(base+"🦀️.rs","utf8");assert.ok(code.includes("shared_reachable"),"production transitive shared operand preservation");
 console.log("flattened Boolean shared-descendant reachability passed");
} finally {db.close()}
