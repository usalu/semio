import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {ringVerdictV1,jumpPublishVerdictV1,staleContentVerdictV1,staleBaseVerdictV1,publishGateVerdictV1} from "../🟦️.ts";

test("recovered tier cases agree with independent SQLite decisions",()=>{
 const db=new Database(":memory:");
 try{
  for(const r of fixture.ringVerdicts){const oracle=db.query("SELECT CASE WHEN ?1<>?2 AND EXISTS(SELECT 1 FROM json_each(?4) WHERE value=?1 AND key<COALESCE((SELECT key FROM json_each(?4) WHERE value=?2),json_array_length(?4))) AND (?3 IS NULL OR (CASE WHEN ?3=?2 THEN 0 ELSE EXISTS(SELECT 1 FROM json_each(?4) WHERE value=?3 AND key<COALESCE((SELECT key FROM json_each(?4) WHERE value=?2),json_array_length(?4))) END)) THEN 'hold' ELSE 'apply' END AS verdict").get(r.sha256,r.head,r.base,JSON.stringify(r.ring)) as {verdict:string};expect(oracle.verdict).toBe(r.verdict);expect(ringVerdictV1(r.ring,r.head,r.sha256,r.base)).toBe((oracle.verdict) as never);}
  for(const r of fixture.jumpVerdicts){const oracle=db.query("SELECT CASE WHEN ?1 IS NOT NULL AND ?2<?1 THEN 'leftover' ELSE 'publish' END AS verdict").get(r.jumpMs,r.mtimeMs) as {verdict:string};expect(oracle.verdict).toBe(r.verdict);expect(jumpPublishVerdictV1(r.jumpMs,r.mtimeMs)).toBe((oracle.verdict) as never);}
  for(const r of fixture.staleContents){const oracle=db.query("SELECT CASE WHEN ?1<>?2 AND (CASE WHEN ?5=?1 THEN -1 ELSE (SELECT MIN(key) FROM json_each(?4) WHERE value=?1) END)<COALESCE((CASE WHEN ?5=?2 THEN -1 ELSE (SELECT MIN(key) FROM json_each(?4) WHERE value=?2) END),json_array_length(?4)) AND (?3=?2 OR (CASE WHEN ?5=?3 THEN -1 ELSE (SELECT MIN(key) FROM json_each(?4) WHERE value=?3) END)<COALESCE((CASE WHEN ?5=?2 THEN -1 ELSE (SELECT MIN(key) FROM json_each(?4) WHERE value=?2) END),json_array_length(?4))) THEN 'stale' ELSE 'keep' END AS verdict").get(r.sha256,r.predecessor,r.base,JSON.stringify(r.earlier),r.headSha256) as {verdict:string};expect(oracle.verdict).toBe(r.verdict);expect(staleContentVerdictV1(r.earlier,r.predecessor,r.sha256,r.headSha256,r.base)).toBe((oracle.verdict) as never);}
  for(const r of fixture.staleBases){const oracle=db.query("SELECT CASE WHEN ?1 IS NOT NULL AND ?2+?3*1000<?1 AND ?2>=?4 THEN 'stale' ELSE 'publish' END AS verdict").get(r.baseHlcMs,r.mtimeMs,r.slackSeconds,r.floorMilliseconds) as {verdict:string};expect(oracle.verdict).toBe(r.verdict);expect(staleBaseVerdictV1(r.baseHlcMs,r.mtimeMs,r.slackSeconds,r.floorMilliseconds)).toBe((oracle.verdict) as never);}
  for(const r of fixture.publishGates){if(r.observation.state==="attested"){const oracle=db.query("SELECT COALESCE(?1,0)>=?2 AS admit").get(r.observation.level??null,r.floor) as {admit:number};expect(Boolean(oracle.admit)).toBe(r.admit);}expect(publishGateVerdictV1(r.observation as never,r.floor,r.wasHeld??false,r.fallback??false)).toEqual({admit:r.admit,reason:r.reason as never});}
 }finally{db.close();}
});
