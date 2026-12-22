/** 🕳️ Contract: the blind-put verdict agrees on every shared vector with an independent SQLite decision over the journal rows.
 * @see ../🧬️schema/🔣️.json `BlindPutCase` */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {blindPutVerdictV1,keptBurstV1,keptReapplyV1,appliedRunContinuousV1,putBaseVerdictV1,keptClashVerdictV1,keptEditVerdictV1,publishBaseVerdictV1,replayVerdictV1,STALE_BASE_POLICY_V1,KEPT_CLASH_POLICY_V1} from "../🟦️.ts";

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
   const oracle=db.query("SELECT CASE WHEN ?4='same' THEN 'unchanged' WHEN ?4='differs' AND ?5='ahead' THEN 'replay' WHEN ?4='differs' AND ?5='behind' AND ?6 THEN 'burst' WHEN ?4='differs' AND ?5='behind' THEN 'on-top' WHEN ?1='clean' THEN 'merge' WHEN ?4='none' AND ?2 AND ?3='head-stays' THEN 'head-stays' ELSE 'on-top' END AS verdict").get(row.merge,Number(row.older),row.olderPolicy,row.applied,row.known,Number(row.burst)) as {verdict:string};
   expect(oracle.verdict).toBe(row.verdict);
   expect(keptClashVerdictV1(row.merge as never,row.applied as never,row.known as never,row.burst,row.older,row.olderPolicy as never)).toBe(oracle.verdict as never);
  }
  for(const row of fixture.keptBursts){
   db.run("DROP TABLE IF EXISTS stamps");db.run("CREATE TABLE stamps(at INTEGER,stamp INTEGER,reapplied INTEGER)");
   row.stampsMs.forEach((stamp:number,at:number)=>db.run("INSERT INTO stamps VALUES(?1,?2,?3)",[at,stamp,row.reapplied[at]?1:0]));
   const files=KEPT_CLASH_POLICY_V1.burstFiles,window=KEPT_CLASH_POLICY_V1.burstWindowSeconds*1000;
   const eligible="EXISTS(SELECT 1 FROM stamps a WHERE a.stamp<=s.stamp AND s.stamp<=a.stamp+?1 AND (SELECT COUNT(*) FROM stamps b WHERE b.stamp>=a.stamp AND b.stamp<=a.stamp+?1)>=?2)";
   db.run("DROP TABLE IF EXISTS eligible");
   db.run(`CREATE TABLE eligible AS SELECT s.at AS at, s.stamp AS stamp, s.reapplied AS reapplied FROM stamps s WHERE ${eligible.replaceAll("?1",String(window)).replaceAll("?2",String(files))}`);
   const held=row.stampsMs.map((_:number,at:number)=>{
    const mine=db.query("SELECT stamp FROM eligible WHERE at=?1").get(at) as {stamp:number}|null;
    if(mine===null)return false;
    const chainRows=db.query("WITH RECURSIVE reach(at,stamp) AS (SELECT at,stamp FROM eligible WHERE at=?1 UNION SELECT e.at,e.stamp FROM eligible e JOIN reach r ON ABS(e.stamp-r.stamp)<=?2 AND e.at<>r.at) SELECT DISTINCT at,stamp FROM reach").all(at,window) as {at:number;stamp:number}[];
    const bad=db.query("SELECT COUNT(*) AS n FROM eligible WHERE at IN ("+chainRows.map(item=>item.at).join(",")+") AND reapplied=0").get() as {n:number};
    return bad.n>0;
   });
   const own=((row as {own?:boolean[]}).own??[]) as boolean[],heldForeign=held.map((flag:boolean,at:number)=>flag&&!own[at]);
   expect(heldForeign).toEqual(row.members);
   expect(keptBurstV1(row.stampsMs,row.reapplied,files,KEPT_CLASH_POLICY_V1.burstWindowSeconds,own)).toEqual(heldForeign);
  }
  for(const row of fixture.putBases){
   const oracle=db.query("SELECT CASE WHEN ?1='none' OR ?2 OR ?3 THEN 'keep' WHEN ?1='put' AND (?5 OR ?4) THEN 'head' WHEN ?1='put' THEN 'hold' WHEN ?6 THEN 'deleted' ELSE 'hold' END AS verdict").get(row.head,Number(row.baseGiven),Number(row.sameContent),Number(row.headOwn),Number(row.keptRow),Number(row.sawDelete)) as {verdict:string};
   expect(oracle.verdict).toBe(row.verdict);
   expect(putBaseVerdictV1(row.head,row.baseGiven,row.sameContent,row.headOwn,row.keptRow,row.sawDelete)).toBe(oracle.verdict as never);
  }
  for(const row of fixture.runContinuities){
   const oracle=db.query("SELECT CASE WHEN ?1 IS NOT NULL AND ?1>=?2 AND (?3 IS NULL OR ?1>=?3) THEN 1 ELSE 0 END AS answer").get(row.seenMs,row.watchingSinceMs,row.jumpMs) as {answer:number};
   expect(oracle.answer===1).toBe(row.continuous);
   expect(appliedRunContinuousV1(row.seenMs,row.watchingSinceMs,row.jumpMs)).toBe(row.continuous);
  }
  for(const row of fixture.keptReapplies){
   db.run("DROP TABLE IF EXISTS journal2");db.run("CREATE TABLE journal2(hlc TEXT,sha TEXT)");
   for(const item of row.journal)db.run("INSERT INTO journal2 VALUES(?1,?2)",[item.hlc,item.sha256]);
   const oracle=db.query("SELECT CASE WHEN (SELECT sha FROM journal2 WHERE sha IS NOT NULL AND SUBSTR(hlc,22)=?1 ORDER BY hlc DESC LIMIT 1)=?2 THEN 1 WHEN ?3='own-or-previous' AND (SELECT sha FROM journal2 WHERE sha IS NOT NULL AND sha<>(SELECT sha FROM journal2 WHERE sha IS NOT NULL ORDER BY hlc DESC LIMIT 1) ORDER BY hlc DESC LIMIT 1)=?2 THEN 1 ELSE 0 END AS answer").get(row.origin,row.sha256,row.mode) as {answer:number};
   expect(oracle.answer===1).toBe(row.reapplied);
   expect(keptReapplyV1(row.journal,row.origin,row.sha256,row.mode)).toBe(row.reapplied);
  }
  for(const row of fixture.keptEdits){
   const oracle=db.query("SELECT CASE WHEN ?1 THEN 'adopt' WHEN ?2=?3 THEN 'publish' WHEN ?4>=?5 AND ?4+?6*1000<MIN(?7,COALESCE(?8,?7)) THEN 'hold' ELSE 'publish' END AS verdict").get(Number(row.sameContent),row.headOrigin,row.origin,row.mtimeMs,STALE_BASE_POLICY_V1.floorMilliseconds,STALE_BASE_POLICY_V1.slackSeconds,row.headMs,row.firstSeenMs) as {verdict:string};
   expect(oracle.verdict).toBe(row.verdict);
   expect(keptEditVerdictV1(row.headOrigin,row.origin,row.headMs,row.firstSeenMs,row.mtimeMs,row.sameContent,STALE_BASE_POLICY_V1.slackSeconds,STALE_BASE_POLICY_V1.floorMilliseconds)).toBe(oracle.verdict as never);
  }
 }finally{db.close();}
});
