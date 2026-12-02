import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {effectiveGrants} from "./host-grant-handoff.mjs";

const corpus=JSON.parse(readFileSync(new URL("./host-grant-handoff-cases.json",import.meta.url),"utf8"));
const cases=corpus.cases;
const db=new Database(":memory:");
db.run("CREATE TABLE grant_row(id TEXT PRIMARY KEY, operation TEXT NOT NULL, pid INTEGER NOT NULL, start_ms INTEGER, boot_ms INTEGER NOT NULL, reserved INTEGER NOT NULL)");
const insert=db.prepare("INSERT INTO grant_row VALUES(?,?,?,?,?,?)");
const oracle=db.prepare(`SELECT s.id FROM grant_row s WHERE s.operation <> 'unadmitted-run' OR NOT EXISTS (
 SELECT 1 FROM grant_row e WHERE e.operation <> 'unadmitted-run' AND e.pid=s.pid AND e.start_ms=s.start_ms AND e.boot_ms=s.boot_ms
 AND s.pid=?1 AND s.start_ms=?2 AND s.boot_ms=?3 AND s.start_ms > 0) ORDER BY s.id`);

test("corpus rows satisfy the actual host grant schema",async()=>{
 const path=resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts");
 const {isHostCapacityV1}=await import(pathToFileURL(path).href);
 for(const row of cases)for(const grant of row.rows)expect(isHostCapacityV1("Grant",{jobs:1,cpu:1,admittedAtMs:2000,observedMegabytes:null,...grant}),row.name+":"+grant.id).toBe(true);
});

test("effective same-process grants equal the SQLite transaction oracle",()=>{
 for(const row of cases){
  db.transaction(()=>{db.run("DELETE FROM grant_row");for(const g of row.rows)insert.run(g.id,g.operation,g.pid,g.startMs??null,g.bootAtMs,g.reservedMegabytes);})();
  const o=row.observed,expected=oracle.all(o?.pid??null,o?.startMs??null,o?.bootAtMs??null).map((r:any)=>r.id);
  expect(expected,row.name).toEqual(row.expected);
  expect(effectiveGrants(row.rows,o).map((g:any)=>g.id).sort(),row.name).toEqual(expected);
 }
});

test("inputs are not changed by projection",()=>{
 const row=cases[1],before=JSON.stringify(row);
 effectiveGrants(row.rows,row.observed);
 expect(JSON.stringify(row)).toBe(before);
});

test("locked admission, pending, heartbeat and exit interleavings retain coverage",()=>{
 for(const scenario of corpus.sequences){
  db.run("DELETE FROM grant_row");const rows=new Map<string,any>(),o=scenario.observed;
  for(const step of scenario.steps){
   db.transaction(()=>{
    if(step.put){const g=step.put;rows.set(g.id,g);db.run("DELETE FROM grant_row WHERE id=?",[g.id]);insert.run(g.id,g.operation,g.pid,g.startMs??null,g.bootAtMs,g.reservedMegabytes);}
    if(step.remove){rows.delete(step.remove);db.run("DELETE FROM grant_row WHERE id=?",[step.remove]);}
    const expected=oracle.all(o.pid,o.startMs,o.bootAtMs).map((r:any)=>r.id);
    expect(expected,scenario.name).toEqual(step.expected);
    expect(effectiveGrants([...rows.values()],o).map((g:any)=>g.id).sort(),scenario.name).toEqual(expected);
   })();
  }
 }
});
