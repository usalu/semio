import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import {Construction} from "./boolean-construction.ts";
const fixture=JSON.parse(readFileSync(new URL("./boolean-construction.json",import.meta.url),"utf8"));
const owner=new Construction(fixture.source,fixture.index,fixture.birthWork,fixture.birthCapacity,fixture.closeWork);
const db=new Database(":memory:");
try {
 db.run("CREATE TABLE state(source TEXT,idx TEXT,phase TEXT,pending TEXT,claims INTEGER)");
 db.query("INSERT INTO state VALUES (?,?,'empty',NULL,0)").run(fixture.source,fixture.index);
 const birth=db.query("UPDATE state SET phase='live',pending=?,claims=claims+1 WHERE source=? AND idx=? AND phase='empty' AND pending IS NULL AND ?>=? AND ?>=?");
 const recover=db.query("UPDATE state SET pending=NULL WHERE source=? AND idx=? AND phase='live' AND pending=?");
 const close=db.query("UPDATE state SET phase='closed' WHERE source=? AND idx=? AND phase='live' AND pending IS NULL AND ?>=?");
 for(const step of fixture.steps){
  const accepted=owner.step(step);
  const result=step.op==="birth"?birth.run(step.route,step.source,step.index,step.work,fixture.birthWork,step.capacity,fixture.birthCapacity):step.op==="recover"?recover.run(step.source,step.index,step.route):close.run(step.source,step.index,step.work,fixture.closeWork);
  const state=db.query("SELECT phase,pending,claims FROM state").values()[0];
  assert.equal(accepted,step.accepted);
  assert.equal(result.changes,Number(step.accepted));
  assert.deepEqual(owner.view(),[step.phase,step.pending,step.claims]);
  assert.deepEqual(state,[step.phase,step.pending,step.claims]);
 }
 console.log("atomic source/index key and original reply custody law passed");
} finally {db.close()}
