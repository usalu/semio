import {test,expect} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import forwardedWork from "./🧫️forwarded-work.json";
import forwardedWorkSchema from "../🧬️schema/🧵️forwarded-work/🔣️.json";

test("original encoder issuer fixture is accepted by independent schema validation",()=>{
 const read=(path:string)=>JSON.parse(readFileSync(new URL(path,import.meta.url),"utf8"));
 const fixture=read("../../🧪️tests/🧫️fixtures/🎟️issuer.json"),schema=read("../🧬️schema/🎟️issuer/🔣️.json");
 expect(new Ajv2020({strict:true}).compile(schema)(fixture)).toBe(true);
 expect(fixture.allowance).toBe(1);
});

test("original post recovery fixture preserves each callback boundary",()=>{
 const read=(path:string)=>JSON.parse(readFileSync(new URL(path,import.meta.url),"utf8"));
 const fixture=read("🧫️settlement.json"),schema=read("../🧬️schema/🧾️settlement/🔣️.json");
 expect(new Ajv2020({strict:true}).compile(schema)(fixture)).toBe(true);
 expect(fixture.postRefusals.work).not.toBe(fixture.postRefusals.physical);
 expect(new Set(fixture.admissionCases)).toEqual(new Set(["quote","work"]));
 for(const row of fixture.cases){expect(row.workCalls).toBe(1);expect(row.physicalCalls).toBe(1);expect(row.workBefore).toBe(row.panic==="work"?"started":"completed");expect(row.physicalBefore).toBe(row.panic==="physical"?"started":"waiting");}
});

test("forwarded encoder Work uses the original turn's remaining allowance",()=>{
 const validate=new Ajv2020({strict:true}).compile(forwardedWorkSchema);
 expect(validate(forwardedWork)).toBe(true);
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE work (spent INTEGER NOT NULL, allowance INTEGER NOT NULL, CHECK (spent <= allowance))");
  db.query("INSERT INTO work VALUES (?, ?)").run(forwardedWork.priorWork,forwardedWork.allowance);
  const charge=db.query<{spent:number},[number,number]>("UPDATE work SET spent = spent + ? WHERE spent + ? <= allowance RETURNING spent");
  const balance=db.query<{spent:number},[]>("SELECT spent FROM work");
  const actual=forwardedWork.turns.map(({quote,committed})=>{
   const next=charge.get(committed,quote);
   return {quote,committed:next===null?0:committed,accepted:next!==null,total:balance.get()!.spent};
  });
  expect(actual).toEqual(forwardedWork.turns);
 }finally{db.close();}
});
