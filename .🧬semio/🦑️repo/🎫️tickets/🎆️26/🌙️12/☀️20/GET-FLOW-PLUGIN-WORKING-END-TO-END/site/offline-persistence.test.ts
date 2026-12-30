import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./offline-persistence.schema.json" with {type:"json"};
import fixture from "./offline-persistence.json" with {type:"json"};
import {offlineNavigationFailureV1,offlinePersistenceVerdictV1,runOfflinePersistenceCaseV1} from "./offline-persistence-verdict";

test("offline persistence outcomes match the neutral cases and independent SQLite classification",()=>{
 expect(new Ajv({strict:false}).compile(schema)(fixture)).toBe(true);
 const db=new Database(":memory:");try{
  db.run("CREATE TABLE observations(language TEXT, edit TEXT, cold TEXT, online TEXT)");
  const query=db.query("SELECT CASE WHEN ?1=0 OR COUNT(*)<>2 OR COUNT(DISTINCT language)<>2 OR SUM(language IN ('en','de'))<>2 OR SUM(edit<>'passed' OR online<>'passed' OR cold NOT IN ('passed','unavailable'))>0 THEN 'failed' WHEN SUM(cold='unavailable')>0 THEN 'partial' ELSE 'passed' END AS verdict FROM observations");
  for(const row of fixture.navigation){const oracle=db.query("SELECT CASE WHEN instr(?1, 'net::ERR_INTERNET_DISCONNECTED') > 0 THEN 'unavailable' ELSE 'failed' END AS state").get(row.message) as {state:string};expect(oracle.state).toBe(row.expected);expect(offlineNavigationFailureV1(row.message)).toBe(oracle.state);}
  for(const row of fixture.examples){db.run("DELETE FROM observations");for(const item of row.cases)db.run("INSERT INTO observations VALUES (?,?,?,?)",[item.language,item.offlineEdit,item.coldOffline,item.onlineReload]);const oracle=query.get(Number(row.receiptUnchanged)) as {verdict:string};expect(oracle.verdict,row.name).toBe(row.verdict);expect(offlinePersistenceVerdictV1(row.cases as never,row.receiptUnchanged),row.name).toBe(oracle.verdict);}
 }finally{db.close();}
});


test("a cold-page failure never suppresses the independent reconnect check",async()=>{
 for(const row of fixture.sequences){
  const visited:string[]=[];
  const outcome=await runOfflinePersistenceCaseV1("en",{
   offlineEdit:async()=>{visited.push("offlineEdit");if(row.edit==="failed")throw Error("edit failed");},
   coldOffline:async()=>{visited.push("coldOffline");if(row.cold==="failed")throw Error("cold load failed");return row.cold==="unavailable"?"unavailable":"passed";},
   onlineReload:async()=>{visited.push("onlineReload");if(row.online==="failed")throw Error("online reload failed");},
  });
  expect(visited,row.name).toEqual(row.visited);expect(outcome.offlineEdit,row.name).toBe(row.edit);expect(outcome.coldOffline,row.name).toBe(row.cold);expect(outcome.onlineReload,row.name).toBe(row.online);
 }
});
