/** 🔁️ SQLite verifies each inverse owner keeps one entered action across interruption. */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";

test("literal inverse resumes the original pending action exactly once",()=>{
 const law=JSON.parse(readFileSync(new URL("../../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🟢️node/🌱create-node/🎮️prepare/↩️inverse-recovery/🔣️.json",import.meta.url),"utf8"));
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE action(name TEXT, state TEXT, completions INTEGER)");
  for(const row of law.cases){
   db.exec("DELETE FROM action");
   db.query("INSERT INTO action VALUES(?, ?, 0)").run(row.action,"receive");
   for(const stage of row.sequence.slice(1)){
    const before=db.query("SELECT state,completions FROM action WHERE name=?").get(row.action) as {state:string,completions:number};
    if(stage==="pending")expect(before).toEqual({state:"receive",completions:0});
    if(stage==="recover")expect(before).toEqual({state:"pending",completions:0});
    db.query("UPDATE action SET state=?,completions=completions+? WHERE name=?").run(stage,stage==="complete"?1:0,row.action);
   }
   expect(db.query("SELECT state,completions FROM action WHERE name=?").get(row.action)).toEqual({state:"complete",completions:row.outputs});
  }
 }finally{db.close()}
});
