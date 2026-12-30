import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./plan-cas-crash.schema.json";
import cases from "./plan-cas-crash.json";

test("crash-boundary contract refuses unprotected seals and preserves live roots",()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const db=new Database(":memory:");
 try{
  db.exec("create table cuts(id text,phase text,root integer,objects integer,identity integer,footprint integer,expired integer,reader integer,readable integer)");
  const insert=db.query("insert into cuts values(?,?,?,?,?,?,?,?,?)");
  for(const row of cases)insert.run(row.id,row.phase,+row.durableRoot,+row.objectsVerified,+row.identityMatches,+row.footprintHolds,+row.expired,+row.readerPinned,+row.indexReadable);
  const rows=db.query("select id,case when readable=1 and phase='committed' and root=1 and objects=1 and identity=1 and footprint=1 and expired=0 then 1 else 0 end serve,case when readable=1 and root=0 and reader=0 then 1 else 0 end gcMayDelete from cuts order by id").all() as {id:string;serve:number;gcMayDelete:number}[];
  expect(rows).toEqual(cases.map(row=>({id:row.id,serve:+row.expected.serve,gcMayDelete:+row.expected.gcMayDelete})).sort((a,b)=>a.id.localeCompare(b.id)));
 }finally{db.close();}
});
