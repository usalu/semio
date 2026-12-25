/** 🔏️ Contract: the vectors of the seal look agree with an independent SQLite decision over the seals of the store.
 * @see ../../🔄️native/🧪️tests/🧫️fixtures/🔏️seal-look.json */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "../../🔄️native/🧪️tests/🧫️fixtures/🔏️seal-look.json" with {type:"json"};

for(const row of fixture.cases)test(row.name,()=>{
 const db=new Database(":memory:");
 try{
  db.run("CREATE TABLE seal(digest TEXT,state TEXT)");
  for(const [digest,state] of Object.entries(row.snapshots))db.run("INSERT INTO seal VALUES(?,?)",[digest,state]);
  const oracle=db.query("SELECT CASE WHEN sum(state='holds')>0 THEN 'sealed' WHEN sum(state='unreadable')>0 THEN 'unreadable' ELSE 'unsealed' END look FROM seal").get() as {look:string};
  expect(oracle.look).toBe(row.look);
 }finally{db.close();}
});
