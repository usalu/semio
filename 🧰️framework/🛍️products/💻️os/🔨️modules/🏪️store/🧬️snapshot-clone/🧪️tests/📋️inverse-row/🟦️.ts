/** 📋️ SQLite checks original single-row movement and ownership frontiers. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";

test("one paged inverse moves once into its canonical vector",()=>{
 const root=new URL("../../",import.meta.url),read=(p:string)=>JSON.parse(readFileSync(new URL(p,root),"utf8"));
 const law=read("🧪️tests/🧫️fixtures/📋️inverse-row/🔣️.json"),schema=read("🧬️schema/📋️inverse-row/🔣️.json");
 expect(new Ajv({strict:true}).validate(schema,law)).toBe(true);
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE paged(value INTEGER);CREATE TABLE resident(value INTEGER);CREATE TABLE vector(value INTEGER)");
  for(const row of law.cases){
   db.exec("DELETE FROM paged;DELETE FROM resident;DELETE FROM vector");
   db.query("INSERT INTO paged VALUES(?)").run(row.value);
   expect(db.query("SELECT COUNT(*) AS n FROM paged").get()).toEqual({n:1});
   db.query("INSERT INTO resident SELECT value FROM paged").run();db.exec("DELETE FROM paged");
   expect(db.query("SELECT value FROM resident").get()).toEqual({value:row.value});
   db.query("INSERT INTO vector SELECT value FROM resident").run();db.exec("DELETE FROM resident");
   expect(db.query("SELECT value FROM vector").all()).toEqual([{value:row.value}]);
   expect(db.query("SELECT (SELECT COUNT(*) FROM paged)+(SELECT COUNT(*) FROM resident)+(SELECT COUNT(*) FROM vector) AS owners").get()).toEqual({owners:1});
  }
  expect(law.steps).toEqual(["pop","vector","release","complete"]);
 }finally{db.close()}
});
