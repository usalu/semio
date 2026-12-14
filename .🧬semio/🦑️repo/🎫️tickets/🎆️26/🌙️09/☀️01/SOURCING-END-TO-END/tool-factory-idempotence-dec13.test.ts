import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import cases from "./tool-factory-idempotence-dec13.json" with {type:"json"};
test("idempotence preserves the complete contract before any key is inserted",()=>{
 const source=readFileSync("🧰️framework/🔨️modules/🎯️action-bus/🦀️.rs","utf8");
 const body=source.slice(source.indexOf("pub fn register_once<F: ToolJobFactory>"),source.indexOf("    pub fn contains(",source.indexOf("pub fn register_once<F: ToolJobFactory>")));
 expect(body).toContain("inner.contract_by_key.get(key) != Some(&contract)");
 expect(body.indexOf("inner.contract_by_key.get(key) != Some(&contract)")).toBeLessThan(body.indexOf("for key in missing"));
 for(const row of cases){
  const db=new Database(":memory:");
  try{db.run("create table keys(name text primary key, maximum integer not null)");db.query("insert into keys values (?,?)").run("one",row.stored);
   const mismatch=db.query("select count(*) as n from keys where name = ? and maximum <> ?");
   const denied=row.keys.some(key=>(mismatch.get(key,row.requested) as {n:number}).n>0);
   if(!denied)for(const key of row.keys)db.query("insert or ignore into keys values (?,?)").run(key,row.requested);
   const total=db.query("select count(*) as n, min(maximum) as minimum, max(maximum) as maximum from keys").get() as {n:number;minimum:number;maximum:number};
   expect(denied?"duplicate":"accepted",row.name).toBe(row.result);expect(total.n,row.name).toBe(row.count);expect(total.minimum,row.name).toBe(row.stored);expect(total.maximum,row.name).toBe(row.stored);
  }finally{db.close();}
 }
});
