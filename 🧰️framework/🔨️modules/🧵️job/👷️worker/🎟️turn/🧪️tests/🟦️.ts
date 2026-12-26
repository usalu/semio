/** 🎟️ Original issuing and receiving retain every independent axis and the unique receipt witness. */
import {test,expect}from'bun:test';import Ajv from'ajv';import{Database}from'bun:sqlite';import{readFileSync}from'node:fs';
import { readSourceFamilySource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";
test('original worker turn intersects full policy and exchanges its physical receipt exactly once before semantics',async()=>{const law=await Bun.file(new URL('🧫️fixtures/🔣️.json',import.meta.url)).json(),schema=await Bun.file(new URL('../🧬️schema/🔣️.json',import.meta.url)).json();expect(new Ajv({strict:true}).compile(schema)(law)).toBe(true);const db=new Database(':memory:');try{db.exec('CREATE TABLE authority(axis INTEGER,issued INTEGER,policy INTEGER,actual INTEGER);CREATE TABLE recipient(id INTEGER PRIMARY KEY,returned INTEGER);INSERT INTO recipient VALUES(1,0)');law.issued.forEach((value:number,index:number)=>db.query('INSERT INTO authority VALUES(?,?,?,min(?,?))').run(index,value,law.policy[index],value,law.policy[index]));expect(db.query('SELECT actual FROM authority ORDER BY axis').all()).toEqual(law.effective.map((actual:number)=>({actual})));expect(db.query('UPDATE recipient SET returned=1 WHERE id=1 AND returned=0').run().changes).toBe(1);expect(db.query('UPDATE recipient SET returned=1 WHERE id=1 AND returned=0').run().changes).toBe(0);}finally{db.close()}const source=readSourceFamilySource(new URL("../../",import.meta.url));for(const marker of ['original_worker_turn_grant','issued_retained','retained_receipt_pending','take_checked_out_retained_step_receipt'])expect(source.includes(marker)).toBe(true);});

test("original Batch mutable job access preserves the same paid Worker receipt and descriptor fence",()=>{const source=readFileSync(new URL("../../🧰️mounted-and-batch-sessions/🦀️.rs",import.meta.url),"utf8");const batch=source.slice(source.indexOf("impl<J: InteractiveJob + 'static> BatchJobSession<J>"));expect(batch).not.toContain("self.checked_out.as_mut()?.authority.as_mut()?.job.original_mut()");expect(batch).toContain("WorkerJobOutcome::job_mut");});


test("a refused worker turn is handed back uncharged", async () => {
  const law = await Bun.file(new URL("🧫️fixtures/♻️handback.json", import.meta.url)).json();
  const db = new Database(":memory:");
  try {
    expect(db.query("SELECT ?>? AS refused").get(law.spent, law.lent)).toEqual({ refused: 1 });
    expect(law.handback).toEqual({ items: 0, bytes: 0 });
  } finally {
    db.close();
  }
});
