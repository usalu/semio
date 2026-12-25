import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "../🧬️schema/folder-custody.json" with {type:"json"};
import fixture from "./🧫️fixtures/folder-custody.json" with {type:"json"};
import portSchema from "../🧬️schema/natural-file-ports.json" with {type:"json"};
import portFixture from "./🧫️fixtures/natural-file-ports.json" with {type:"json"};
import "../📨️plugin-artifact-channel/🔁️native-poll/🧪️tests/scheduling.test.ts";

test("folder custody vectors match independent SQLite guarded append and ownership",()=>{
 const validate=new Ajv({strict:true}).compile(schema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:");try{db.exec("create table events(seq integer primary key,pack text,spr text);create table owners(schema text,plugin text,app text,kind text)");
 for(const row of fixture.commits){
 const expected=row.expected;
 const result=db.query("insert into events(pack,spr) select ?,? where (? is null and not exists(select 1 from events)) or (? is not null and exists(select 1 from (select pack,spr from events order by seq desc limit 1) where pack=? and spr=?))").run(row.pack,row.spr,expected===null?null:1,expected===null?null:1,expected?.[0]??null,expected?.[1]??null);
 expect(result.changes===1,row.id).toBe(row.accepted);const latest=db.query<{pack:string;spr:string},[]>("select pack,spr from events order by seq desc limit 1").get()!;expect([latest.pack,latest.spr],row.id).toEqual(row.current);
 }
 for(const row of fixture.owners){db.exec("delete from owners");for(const declaration of row.declarations)db.query("insert into owners values(?,?,?,?)").run(...declaration as [string,string,string,string]);
 const result=db.query<{n:number;kind:string|null},[string]>("select count(*) n, case when count(*)=1 then min(kind) end kind from (select distinct plugin,app,kind from owners where schema=?)").get(row.schema)!;
 expect(result.n===1,row.id).toBe(row.accepted);expect(result.kind,row.id).toBe(row.artifactKind);}
 for(const row of fixture.schemaReads){
 const result=db.query("select coalesce(?1,?2) schema, case when ?1 is null and ?2 is null then case when ?3 is null then 'NOT_FOUND' else 'PLUGIN_UNAVAILABLE' end end error, case when ?1 is null and ?2 is null then ?3 is not null end retryable").get(row.live,row.ownerSchema,row.storedAlias);
 expect(result,row.id).toEqual({schema:row.schema,error:row.error,retryable:row.retryable===undefined?null:Number(row.retryable)});}
 }finally{db.close();}
});

test("folder reopen vectors match an independent SQLite binding transition", () => {
 const db = new Database(":memory:");
 try {
  db.exec("create table binding(id integer primary key check(id=1), snapshot text not null, archive integer not null)");
  const classify = db.query<{outcome:string}, [string,string,number]>(`select case
   when ?1 <> ?2 then 'conflict'
   when not exists(select 1 from binding) then 'bind'
   when exists(select 1 from binding where snapshot=?2 and archive=?3) then 'reuse'
   else 'replace' end outcome`);
  const publish = db.query("insert into binding values(1, ?, ?) on conflict(id) do update set snapshot=excluded.snapshot, archive=excluded.archive");
  for (const row of fixture.reopens) {
   const archive = Number(row.archive);
   const {outcome} = classify.get(row.observed, row.durable, archive)!;
   expect(outcome, row.id).toBe(row.expected);
   if (outcome === "bind" || outcome === "replace") publish.run(row.durable, archive);
  }
 } finally {
  db.close();
 }
});

test("unloaded read vectors match an independent SQLite source decision",()=>{
 const db=new Database(":memory:");
 try{
  const decide=db.query<{source:string},[number,string,number]>("select case when ?1 and json_array_length(?2)=1 and json_extract(?2,'$[0]')='ReadArtifact' and not ?3 then 'stored' else 'guest' end source");
  for(const row of fixture.unloadedReads)expect(decide.get(Number(row.folder),JSON.stringify(row.commands),Number(row.holds))!.source,row.id).toBe(row.source);
 }finally{db.close();}
});

import {readFileSync} from "node:fs";
import durabilitySchema from "../../../🏪️store/🔄️sync/🖥️native/🧪️tests/💾️durability/schema.json" with {type:"json"};

test("folder durability and latest-format vectors match independent SQLite transactions",()=>{
 const read=(name:string)=>{const [header,...lines]=readFileSync(new URL("../../../🏪️store/🔄️sync/🖥️native/🧪️tests/💾️durability/"+name+".csv",import.meta.url),"utf8").trimEnd().split("\n");return lines.map(line=>Object.fromEntries(header!.split(",").map((key,index)=>[key,line.split(",")[index]!])));};
 const fixture={flush:read("flush"),archive:read("archive"),members:read("members"),saves:read("saves")},validate=new Ajv({strict:true}).compile(durabilitySchema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:");try{db.exec("create table snapshots(seq integer primary key,root text,format text);create table failures(phase text)");
 for(const row of fixture.flush){db.exec("delete from snapshots;delete from failures;insert into snapshots(root,format) values('old','pair');begin;insert into snapshots(root,format) values('new','pair');rollback");db.query("insert into failures values(?)").run("original");if(row.persistent==="1")db.query("insert into failures values(?)").run("rollback");
 const current=db.query<{root:string},[]>("select root from snapshots order by seq desc limit 1").get()!,uncertain=db.query<{uncertain:number},[]>("select exists(select 1 from failures where phase='rollback') uncertain").get()!;expect(current.root,row.id).toBe(row.current);expect(String(uncertain.uncertain),row.id).toBe(row.uncertain);}
 db.exec("delete from snapshots");for(const row of fixture.archive){db.query("insert into snapshots(root,format) values(?,?)").run(row.root,row.format);const current=db.query<{root:string;recursive:number},[]>("select root,case format when 'archive' then 1 else 0 end recursive from snapshots order by seq desc limit 1").get()!;expect(current.root,row.id).toBe(row.current);expect(String(current.recursive),row.id).toBe(row.recursive);}
 }finally{db.close();}
});

test("folder member saves match an independent SQLite ownership closure",()=>{
 const read=(name:string)=>{const [header,...lines]=readFileSync(new URL("../../../🏪️store/🔄️sync/🖥️native/🧪️tests/💾️durability/"+name+".csv",import.meta.url),"utf8").trimEnd().split("\n");return lines.map(line=>Object.fromEntries(header!.split(",").map((key,index)=>[key,line.split(",")[index]!])));};
 const db=new Database(":memory:");try{
 db.exec("create table m(member text,owner text,stored text,regenerated text,live text)");
 const insert=db.query("insert into m values(?,?,?,?,?)"),members=read("members"),saves=read("saves");
 const decide=db.query<{loads:number;kept:string;write:string},[number,string,number,string]>(`with recursive
  supplied(member) as (select member from m where stored<>'' and (?1 or instr(stored,'+') or stored<>regenerated) union select m.owner from supplied join m using(member) join m parent on parent.member=m.owner and parent.stored<>''),
  kept(member) as (select member from m where live<>'' and (live<>regenerated or member in supplied) union select m.owner from kept join m using(member) where m.owner<>''),
  facts as (select exists(select 1 from kept) any_kept,exists(select 1 from m where (case when member in kept then live else '' end)<>(case when member in supplied then stored else '' end)) changed,exists(select 1 from m where stored<>'' and not instr(stored,'+') and stored<>regenerated) mismatched)
  select 1+(?1 or mismatched) loads,(select coalesce(group_concat(member),'') from (select member from kept order by member)) kept,
   case when ?2='same' and not changed then 'none' when ?4='stale' then 'conflict' when ?3 or any_kept then 'archive' else 'pair' end write from facts`);
 expect(new Set(members.map(row=>row.case))).toEqual(new Set(saves.map(row=>row.case)));
 for(const save of saves){db.exec("delete from m");const rows=members.filter(row=>row.case===save.case);for(const row of rows)insert.run(row.member!,row.owner!,row.stored!,row.regenerated!,row.live!);
 const kept=rows.filter(row=>row.kept==="1").map(row=>row.member!).sort().join(",");
 expect(decide.get(Number(save.refused),save.parent!,Number(save.archive),save.writer!),save.case).toEqual({loads:Number(save.loads),kept,write:save.write!});}
 }finally{db.close();}
});

test("natural file port rows match an independent SQLite ordering",()=>{
 const validate=new Ajv({strict:true}).compile(portSchema);expect(validate(portFixture),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:");try{db.exec("create table p(pos integer,id text)");const insert=db.query("insert into p values(?,?)");
 for(const row of portFixture.rows){db.exec("delete from p");row.declared.forEach((id,pos)=>insert.run(pos,id));
 if(row.commands.includes("saveArtifactFile"))insert.run(row.declared.length,"artifact:native");insert.run(row.declared.length+1,"artifact:out");
 const ports=db.query<{id:string},[]>("select id from p group by id order by min(pos)").all().map(entry=>entry.id);expect(ports,row.id).toEqual(row.ports);}
 }finally{db.close();}
});
