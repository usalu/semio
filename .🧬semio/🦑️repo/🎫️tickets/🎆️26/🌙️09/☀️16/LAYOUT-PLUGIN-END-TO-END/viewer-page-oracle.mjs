import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
const law=JSON.parse(readFileSync(new URL("./viewer-page-fixture.json",import.meta.url),"utf8"));
const schema={type:"object",required:["pages","windows","cases","fallback","labels","action"],properties:{pages:{type:"array"},windows:{type:"array"},cases:{type:"array"},fallback:{type:"string"},labels:{type:"object"},action:{const:"setActivePage"}},additionalProperties:false};
if(!new Ajv({strict:true}).validate(schema,law))throw Error("viewer page fixture");
for(const row of law.cases){const db=new Database(":memory:");db.run("create table windows(id text primary key,active text)");db.run("create table pages(id text primary key)");for(const page of law.pages)db.run("insert into pages values (?)",[page.id]);for(const window of law.windows)db.run("insert into windows values (?,?)",[window.id,window.active]);db.run("update windows set active=? where id=? and exists(select 1 from pages where id=?)",[row.selection,row.target,row.selection]);const actual=Object.fromEntries(db.query("select id,active from windows order by id").all().map(row=>[row.id,row.active]));if(JSON.stringify(actual)!==JSON.stringify(row.after))throw Error("viewer page isolation");db.close();}
console.log("viewer page selection: 3 SQLite cases passed");
