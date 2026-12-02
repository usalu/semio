/** 🧪️ SQLite checks one resident inverse action and one output across recovery. */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";

test("inverse receiving retains its selected action and yields one original row",()=>{
 const law=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8"));
 expect(new Ajv({strict:true}).validate(JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json",import.meta.url),"utf8")),law)).toBe(true);
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE receiver(stage TEXT, active TEXT, outputs INTEGER)");
  for(const row of law.cases){
   db.exec("DELETE FROM receiver;INSERT INTO receiver VALUES('advance',NULL,0)");
   for(const event of row.events){
    const state=db.query("SELECT stage,active,outputs FROM receiver").get() as {stage:string,active:string|null,outputs:number};
    if(event==="advance"||event==="take"){expect(state.stage).toBe(event);expect(state.active).toBeNull();db.query("UPDATE receiver SET active=?").run(event)}
    else if(event==="pending"||event==="recover")expect(state.active).not.toBeNull();
    else {expect(state.active).toBe(state.stage);db.query("UPDATE receiver SET outputs=outputs+?,stage=?,active=NULL").run(state.stage==="take"?1:0,state.stage==="take"?"done":"take")}
   }
   expect(db.query("SELECT stage,active,outputs FROM receiver").get()).toEqual({stage:"done",active:null,outputs:row.outputs});
  }
 }finally{db.close()}
});


test("cancellation settles the entered action before closing",()=>{
 const law=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8"));
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE state(active TEXT, cancelled INTEGER, closed INTEGER)");
  for(const row of law.cancellation){
   db.exec("DELETE FROM state; INSERT INTO state VALUES(NULL,0,0)");
   for(const event of row.events){
    const state=db.query("SELECT active,cancelled,closed FROM state").get() as {active:string|null,cancelled:number,closed:number};
    if(event==="advance"||event==="birth"||event==="take"||event==="retire-output"||event==="close"){
     expect(state.active).toBeNull();
     if(event==="close"||event==="retire-output")expect(state.cancelled).toBe(1);
     db.query("UPDATE state SET active=?").run(event);
    }else if(event==="pending"||event==="recover")expect(state.active).not.toBeNull();
    else if(event==="cancel")db.exec("UPDATE state SET cancelled=1");
    else {expect(state.active).not.toBeNull();db.query("UPDATE state SET closed=closed+?, active=NULL").run(state.active==="close"?1:0)}
   }
   expect(db.query("SELECT active,cancelled,closed FROM state").get()).toEqual({active:null,cancelled:1,closed:1});
  }
 }finally{db.close()}
});


test("receiving refusal keeps every independent cause",()=>{
 const law=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8"));
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE failure(ordinal INTEGER PRIMARY KEY, cause TEXT NOT NULL)");
  law.failureCauses.forEach((cause:string,index:number)=>db.query("INSERT INTO failure VALUES(?,?)").run(index,cause));
  expect(db.query("SELECT cause FROM failure ORDER BY ordinal").all()).toEqual(law.failureCauses.map((cause:string)=>({cause})));
 }finally{db.close()}
});


test("inverse cancellation keeps the original source identity",()=>{
 const law=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8"));
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE original(identity TEXT NOT NULL)");
  for(const row of law.sourceCases){
   db.exec("DELETE FROM original");db.query("INSERT INTO original VALUES(?)").run(row.original);
   expect((db.query("SELECT COUNT(*) AS n FROM original WHERE identity=?").get(row.offered) as {n:number}).n===1).toBe(row.accepted);
  }
 }finally{db.close()}
});
