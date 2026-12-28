import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🤝️peer-edits/🧪️tests/🔣️.json";

test("peer-edit vectors match independent ordered SQLite custody",()=>{
 const keys=["before","during","local","stored","pending","settled","unsaved"] as const;const strings={type:"array",items:{type:"string",minLength:1}};
 const schema={type:"object",additionalProperties:false,required:[...keys,"acknowledgements"],properties:{...Object.fromEntries(keys.map(key=>[key,strings])),acknowledgements:{type:"array",items:{anyOf:[{type:"null"},{type:"array",items:{anyOf:[{type:"string"},{type:"number"}]}}]}}}};
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{
  db.run("create table ids (seq integer primary key,id text unique, captured integer)");const put=db.query("insert or ignore into ids (id,captured) values (?1,?2)");
  for(const id of fixture.local)put.run(id,1);for(const id of fixture.before)put.run(id,1);for(const id of fixture.during)put.run(id,0);
  const stored=db.query("select id from ids where captured=1 order by seq").all() as {id:string}[];const pending=db.query("select id from ids where captured=0 order by seq").all() as {id:string}[];
  expect(stored.map(x=>x.id)).toEqual(fixture.stored);expect(pending.map(x=>x.id)).toEqual(fixture.pending);
  const ack=fixture.acknowledgements.find(row=>Array.isArray(row)&&row.every(id=>typeof id==="string"))! as string[];
  db.run("create table acknowledged (id text primary key)");const add=db.query("insert or ignore into acknowledged values (?)");for(const id of ack)add.run(id);
  expect(fixture.local.filter(id=>db.query("select count(*) as n from acknowledged where id=?").get(id)!.n)).toEqual(fixture.settled);
  expect(fixture.unsaved.filter(id=>!db.query("select count(*) as n from acknowledged where id=?").get(id)!.n)).toEqual(fixture.unsaved);
 }finally{db.close();}
});
