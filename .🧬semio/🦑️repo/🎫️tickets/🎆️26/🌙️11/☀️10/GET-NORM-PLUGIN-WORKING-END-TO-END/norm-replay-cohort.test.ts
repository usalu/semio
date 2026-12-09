import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "./norm-replay-cohort.schema.json" with {type:"json"};
import cases from "./norm-replay-cohort.fixture.json" with {type:"json"};
import {selectNormReplayCohortV1,requireNormReplayContentsV1} from "./norm-replay-cohort.ts";

test("scoped replay refuses every route outside its authenticated cohort",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const db=new Database(":memory:");db.run("CREATE TABLE allowed(scope TEXT,id TEXT)");
 for(const id of ["din4108","din16798","din18599",...Array.from({length:10},(_,i)=>`en199${i}`),"iso16757","vdi3805"])db.run("INSERT INTO allowed VALUES ('full',?)",[id]);
 const scopes={root:["din4108","din16798","iso16757","vdi3805"],energy:["din18599"],eurocode:["en1990","en1991","en1997","en1998"],materials:["en1995","en1996","en1999"],structural:["en1992","en1993","en1994"]};
 for(const [scope,ids] of Object.entries(scopes))for(const id of ids)db.run("INSERT INTO allowed VALUES (?,?)",[scope,id]);
 const allowed=db.query("SELECT count(*) AS n FROM allowed WHERE scope=? AND id=?");
 for(const row of cases){const scope=row.scope??"full",accepted=row.ids.length>0&&new Set(row.ids).size===row.ids.length&&row.ids.every(id=>(allowed.get(scope,id) as {n:number}).n===1);expect(accepted).toBe(row.accepted);if(accepted)expect(selectNormReplayCohortV1(row.scope??undefined,row.ids)).toEqual(row.components);else expect(()=>selectNormReplayCohortV1(row.scope??undefined,row.ids)).toThrow();}
 db.close();
});

test("private module roots refuse an unselected component",()=>{
 const allowed=["structural","vendor","shard"],db=new Database(":memory:");db.run("CREATE TABLE allowed(name TEXT)");for(const item of allowed)db.run("INSERT INTO allowed VALUES (?)",[item]);
 for(const entries of [["structural","vendor","shard"],["structural"],["structural","vendor","old"],["vendor","shard"]]){
  const unexpected=entries.filter(item=>(db.query("SELECT count(*) AS n FROM allowed WHERE name=?").get(item) as {n:number}).n===0),valid=unexpected.length===0&&entries.includes("structural");
  if(valid)expect(()=>requireNormReplayContentsV1(entries,["structural"],["vendor","shard"])).not.toThrow();else expect(()=>requireNormReplayContentsV1(entries,["structural"],["vendor","shard"])).toThrow();
 }
 db.close();
});
