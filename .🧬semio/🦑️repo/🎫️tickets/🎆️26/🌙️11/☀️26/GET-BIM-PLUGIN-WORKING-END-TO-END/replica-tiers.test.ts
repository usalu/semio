import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {deletedPathPutVerdictV1,droppedLinesV1,openSetRecordV1,openSetHeldV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json" with {type:"json"};
import sets from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧪️tests/🧫️fixtures/🧳️open-sets.json" with {type:"json"};
import fixture from "./replica-tiers.json" with {type:"json"};

test("deleted put and dropped-line verdicts agree with SQLite",()=>{
 const db=new Database(":memory:");try{
  for(const row of fixture.deleted){const got=db.query("select case ?1 when 'known' then 'stale' when 'error' then 'hold' else 'publish' end as result").get(row.git) as {result:string};expect(got.result).toBe(row.expected);expect(deletedPathPutVerdictV1(row.git as never)).toBe(got.result)}
  const {base,head,incoming,expected}=fixture.lines;db.run("create table lines(source text,line text)");for(const [source,text] of Object.entries({base,head,incoming}))for(const line of text.split("\n").map(x=>x.trim()).filter(x=>x.length>3))db.run("insert into lines values (?,?)",[source,line]);
  const got=db.query("select count(distinct line) as n from lines h where source='head' and not exists(select 1 from lines x where x.line=h.line and x.source in ('base','incoming'))").get() as {n:number};expect(got.n).toBe(expected);expect(droppedLinesV1(base,head,incoming)).toBe(got.n);
 }finally{db.close()}
});

test("authored open-set vectors match records and schema",()=>{
 const validate=new Ajv({strict:false}).compile((schema.definitions as Record<string,unknown>).OpenSetRecord);
 for(const row of sets.records){const got=openSetRecordV1(row.open??undefined,row.events as [string,string][],row.waiting,row.held,path=>row.differing.includes(path));expect(got??null,row.name).toEqual(row.expected as never);if(got)expect(validate(got),row.name).toBe(true)}
 for(const row of sets.holds)expect(openSetHeldV1(row.record as never,row.released,row.queued as [string,string][]),row.name).toEqual(row.expected);
});
