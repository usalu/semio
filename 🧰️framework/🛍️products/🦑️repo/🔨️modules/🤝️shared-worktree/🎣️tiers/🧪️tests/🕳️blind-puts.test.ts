/** 🕳️ Contract: the blind-put verdict agrees on every shared vector with an independent SQLite decision over the journal rows.
 * @see ../🧬️schema/🔣️.json `BlindPutCase` */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {blindPutVerdictV1,keptClashVerdictV1,keptEditVerdictV1,publishBaseVerdictV1,replayVerdictV1,STALE_BASE_POLICY_V1} from "../🟦️.ts";

test("blind put vectors agree with independent SQLite decisions",()=>{
 const db=new Database(":memory:");
 try{
  db.run("CREATE TABLE journal(hlc TEXT,sha TEXT,exe INTEGER)");
  expect(fixture.blindPuts.length).toBeGreaterThan(10);
  for(const row of fixture.blindPuts){
   db.run("DELETE FROM journal");
   for(const event of row.journal)db.run("INSERT INTO journal VALUES(?,?,?)",[event.hlc,event.sha256,"executable" in event?Number(event.executable):null]);
   const oracle=db.query("WITH newest AS (SELECT * FROM journal ORDER BY hlc DESC LIMIT 1) SELECT CASE WHEN NOT EXISTS(SELECT 1 FROM newest WHERE sha IS NOT NULL) THEN 'publish' WHEN (SELECT sha FROM newest)=?1 THEN CASE WHEN ?3 IS NULL OR (SELECT exe FROM newest) IS NULL OR (SELECT exe FROM newest)=?3 THEN 'adopt' ELSE 'publish' END WHEN ?2 IS NULL AND EXISTS(SELECT 1 FROM journal WHERE sha=?1 AND hlc<(SELECT hlc FROM newest)) THEN 'stale' ELSE 'publish' END AS verdict").get(row.sha256,row.base,row.executable===null?null:Number(row.executable)) as {verdict:string};
   expect(oracle.verdict).toBe(row.verdict);
   expect(blindPutVerdictV1(row.journal,row.sha256,row.base,row.executable)).toBe(oracle.verdict as never);
  }
 }finally{db.close();}
});

test("publish base vectors agree with independent SQLite decisions",()=>{
 const db=new Database(":memory:");
 try{
  expect(fixture.publishBases.length).toBeGreaterThan(10);
  for(const row of fixture.publishBases){
   const oracle=db.query("SELECT CASE WHEN ?1 IS NULL OR ?3=?1 THEN 'publish' WHEN EXISTS(SELECT 1 FROM json_each(?4) WHERE value=?3) AND (?2 IS NOT ?1 OR NOT ?5 OR ?6) THEN 'old-file' WHEN ?2 IS ?1 AND ?5 THEN 'publish' WHEN ?2 IS NOT NULL AND ?7='clean' THEN 'merge' ELSE 'hold' END AS verdict").get(row.head,row.base,row.sha256,JSON.stringify(row.earlier),Number(row.headApplied),Number(row.fileBeforeHead),row.merge) as {verdict:string};
   expect(oracle.verdict).toBe(row.verdict);
   expect(publishBaseVerdictV1(row.head,row.base,row.sha256,row.earlier,row.headApplied,row.fileBeforeHead,row.merge as never)).toBe(oracle.verdict as never);
  }
 }finally{db.close();}
});

test("replay and kept edit vectors agree with independent SQLite decisions",()=>{
 const db=new Database(":memory:");
 try{
  expect(fixture.replays.length).toBeGreaterThan(8);expect(fixture.keptEdits.length).toBeGreaterThan(8);
  for(const row of fixture.replays){
   const oracle=db.query("SELECT CASE WHEN ?1 IS NOT NULL THEN 'publish' WHEN ?3='unchecked' THEN 'retry' WHEN ?2='other' THEN 'publish' WHEN ?2='unreadable' THEN CASE WHEN ?3 IN ('unknown','no-git') THEN 'publish' ELSE 'retry' END WHEN ?3='known' THEN 'replay' WHEN ?3='error' THEN 'retry' ELSE 'publish' END AS verdict").get(row.base,row.head,row.git) as {verdict:string};
   expect(oracle.verdict).toBe(row.verdict);
   expect(replayVerdictV1(row.base,row.head as never,row.git as never)).toBe(oracle.verdict as never);
  }
  for(const row of fixture.keptClashes){
   const oracle=db.query("SELECT CASE WHEN ?1='clean' THEN 'merge' WHEN ?2 AND ?3='head-stays' THEN 'head-stays' ELSE 'on-top' END AS verdict").get(row.merge,Number(row.older),row.olderPolicy) as {verdict:string};
   expect(oracle.verdict).toBe(row.verdict);
   expect(keptClashVerdictV1(row.merge as never,row.older,row.olderPolicy as never)).toBe(oracle.verdict as never);
  }
  for(const row of fixture.keptEdits){
   const oracle=db.query("SELECT CASE WHEN ?1 THEN 'adopt' WHEN ?2=?3 THEN 'publish' WHEN ?4>=?5 AND ?4+?6*1000<MIN(?7,COALESCE(?8,?7)) THEN 'hold' ELSE 'publish' END AS verdict").get(Number(row.sameContent),row.headOrigin,row.origin,row.mtimeMs,STALE_BASE_POLICY_V1.floorMilliseconds,STALE_BASE_POLICY_V1.slackSeconds,row.headMs,row.firstSeenMs) as {verdict:string};
   expect(oracle.verdict).toBe(row.verdict);
   expect(keptEditVerdictV1(row.headOrigin,row.origin,row.headMs,row.firstSeenMs,row.mtimeMs,row.sameContent,STALE_BASE_POLICY_V1.slackSeconds,STALE_BASE_POLICY_V1.floorMilliseconds)).toBe(oracle.verdict as never);
  }
 }finally{db.close();}
});
