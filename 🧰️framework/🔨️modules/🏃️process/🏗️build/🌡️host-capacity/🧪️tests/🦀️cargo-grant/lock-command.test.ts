import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🧫️fixtures/lock-command.json";
import {CARGO_GRANT_POLICY_V1,cargoLockCommandV1,cargoOfflineLockCommandV1} from "../../🦀️cargo-grant/🟦️.ts";

test("offline lock-only classification matches independent SQLite token selection",()=>{
 const db=new Database(":memory:");
 try {
  const query=db.query<{locked:number;frozen:number},[string,string]>("WITH tokens AS (SELECT CAST(key AS INTEGER) i,value v FROM json_each(?1)), flags AS (SELECT value v FROM json_each(?2)), visible AS (SELECT * FROM tokens WHERE i<coalesce((SELECT min(i) FROM tokens WHERE v=\"--\"),2147483647)), eligible AS (SELECT * FROM visible t WHERE NOT EXISTS (SELECT 1 FROM visible p JOIN flags f ON p.v=f.v WHERE p.i=t.i-1)), command AS (SELECT v FROM eligible WHERE substr(v,1,1) NOT IN (\"-\",\"+\") ORDER BY i LIMIT 1) SELECT EXISTS(SELECT 1 FROM command WHERE v IN (\"update\",\"generate-lockfile\")) locked, EXISTS(SELECT 1 FROM command WHERE v IN (\"update\",\"generate-lockfile\")) AND EXISTS(SELECT 1 FROM eligible WHERE v IN (\"--offline\",\"--frozen\")) frozen");
  for(const row of cases){
   const oracle=query.get(JSON.stringify(row.args),JSON.stringify(CARGO_GRANT_POLICY_V1.globalValueFlags))!;
   expect(cargoLockCommandV1(row.args)).toBe(row.lock);
   expect(cargoOfflineLockCommandV1(row.args)).toBe(row.frozen);
   expect(Boolean(oracle.locked)).toBe(row.lock);
   expect(Boolean(oracle.frozen)).toBe(row.frozen);
  }
 } finally { db.close(); }
});
