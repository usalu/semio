import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { isDependencyRecoveryV1, runDependencyRecoveryV1 } from "../🟦️.ts";
const cases=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8")).cases;
const db=new DatabaseSync(":memory:");
try {
 db.exec("CREATE TABLE cases(id TEXT PRIMARY KEY, selected INTEGER)");
 for(const row of cases) db.prepare("INSERT INTO cases VALUES(?,?)").run(row.id,+row.selected);
 for(const row of cases) assert.equal(isDependencyRecoveryV1(row.args,row.missing),db.prepare("SELECT selected FROM cases WHERE id=?").get(row.id).selected===1,row.id);
 for(const blocked of [false,true]) {
  const events=[];
  const result=await runDependencyRecoveryV1("door","dependencies",{
   async stage(entry){events.push("stage:"+entry);if(entry==="unrelated")throw Error("unrelated kernel unavailable");return {status:blocked&&entry==="dependencies"?"blocked":"staged",pointer:entry};},
   pin(door,kernel){events.push("pin:"+door+":"+kernel);return "pin";},
   async run(door,pin){events.push("run:"+door+":"+pin);return 0;},
   release(pin){events.push("release:"+pin);return true;},
   discard(entry){events.push("discard:"+entry);}
  });
  assert.equal(result,blocked?1:0);
  assert.deepEqual(events,blocked?["stage:door","stage:dependencies","discard:door"]:["stage:door","stage:dependencies","pin:door:dependencies","run:door:pin","release:pin","discard:dependencies","discard:door"]);
 }
 console.log("SQLite and owned candidate recovery laws passed");
} finally { db.close(); }
